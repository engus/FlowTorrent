pub mod i18n;
pub mod models;
pub mod tray_status;
#[rustfmt::skip]
mod translations_generated;
pub mod components {
    slint::include_modules!();
}
mod about;
mod add_window;
mod controller;
mod repaint;
pub use controller::UiController;

pub mod view_state;
