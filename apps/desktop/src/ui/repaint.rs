use slint::winit_030::winit::event::WindowEvent;

#[derive(Default)]
pub(super) struct Restore {
    minimized: bool,
}

impl Restore {
    pub fn event(&mut self, window: &slint::Window, event: &WindowEvent) {
        match event {
            WindowEvent::Resized(size) if size.width == 0 || size.height == 0 => {
                self.minimized = true;
            }
            WindowEvent::Resized(_) if self.minimized => {
                self.minimized = false;
                refresh(window);
            }
            WindowEvent::Occluded(false) | WindowEvent::Focused(true) => refresh(window),
            // WM_PAINT can arrive after an idle period without a focus or size change.
            #[cfg(target_os = "windows")]
            WindowEvent::RedrawRequested if crate::platform::windows::has_update_region(window) => {
                mark_surface_dirty(window);
            }
            _ => {}
        }
    }
}

pub(super) fn refresh(window: &slint::Window) {
    mark_surface_dirty(window);
    window.request_redraw();
}

fn mark_surface_dirty(window: &slint::Window) {
    // Slint 1.18.1 can reuse the previous buffer after the OS discards the
    // visible pixels. A redraw alone still presents only changed rectangles.
    use slint::private_unstable_api::re_exports::{LogicalRect, WindowInner};
    let size = window.size().to_logical(window.scale_factor());
    let bounds = LogicalRect::from_size((size.width.ceil(), size.height.ceil()).into());
    WindowInner::from_pub(window)
        .window_adapter()
        .renderer()
        .mark_dirty_region(bounds.into());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::components::MainWindow;
    use slint::{
        ComponentHandle, Rgb8Pixel,
        platform::{
            Platform, PlatformError, WindowAdapter,
            software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
        },
        winit_030::winit::dpi::PhysicalSize,
    };
    use std::rc::Rc;

    struct Rendered(Rc<MinimalSoftwareWindow>);
    impl Platform for Rendered {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
            Ok(self.0.clone())
        }
    }

    #[test]
    fn restored_window_repaints_lost_pixels_once_even_with_no_model_update() {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
        slint::platform::set_platform(Box::new(Rendered(window.clone()))).unwrap();
        let app = MainWindow::new().unwrap();
        let mut restore = Restore::default();
        app.window().set_size(slint::PhysicalSize::new(800, 640));
        app.show().unwrap();
        let draw = |pixels: &mut [Rgb8Pixel]| {
            assert!(window.draw_if_needed(|renderer| {
                renderer.render(pixels, 800);
            }));
        };
        let mut expected = vec![Rgb8Pixel::default(); 800 * 640];
        draw(&mut expected);
        assert_ne!(expected[0], Rgb8Pixel::default());
        for event in [
            WindowEvent::Resized(PhysicalSize::new(800, 640)),
            WindowEvent::Occluded(false),
            WindowEvent::Focused(true),
            WindowEvent::RedrawRequested,
        ] {
            if matches!(event, WindowEvent::Resized(_)) {
                restore.event(app.window(), &WindowEvent::Resized(PhysicalSize::new(0, 0)));
            }
            let mut lost = vec![Rgb8Pixel::default(); 800 * 640];
            if matches!(event, WindowEvent::RedrawRequested) {
                // The OS has already queued this frame. No second frame is needed.
                app.window().request_redraw();
                mark_surface_dirty(app.window());
            } else {
                restore.event(app.window(), &event);
            }
            draw(&mut lost);
            let missing = lost.iter().zip(&expected).filter(|(a, b)| a != b).count();
            assert_eq!(missing, 0, "lost pixels after {event:?}");
            restore.event(app.window(), &WindowEvent::RedrawRequested);
            assert!(!window.draw_if_needed(|_| panic!("permanent redraw loop")));
            app.window().request_redraw();
            window.draw_if_needed(|renderer| {
                assert_eq!(renderer.render(&mut lost, 800).iter().count(), 0);
            });
        }
    }
}
