//! Slint owns the Windows notification-area icon and Winit owns native focus.
//! Cold launches and subsequent launches share the structured IPC path in main.
pub fn initialize() -> crate::error::AppResult<()> {
    let identity: Vec<_> = super::APP_ID.encode_utf16().chain(Some(0)).collect();
    // SAFETY: A valid NUL-terminated UTF-16 application ID, set before any UI.
    let result = unsafe {
        windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID(identity.as_ptr())
    };
    if result < 0 {
        return Err(
            anyhow::anyhow!("Cannot set the notification application ID: {result:#x}").into(),
        );
    }
    Ok(())
}

pub(crate) fn has_update_region(window: &slint::Window) -> bool {
    use slint::winit_030::{
        WinitWindowAccessor,
        winit::raw_window_handle::{HasWindowHandle, RawWindowHandle},
    };
    use windows_sys::Win32::{Foundation::HWND, Graphics::Gdi::GetUpdateRect};

    window
        .with_winit_window(|native| {
            let Ok(handle) = native.window_handle() else {
                return false;
            };
            let RawWindowHandle::Win32(raw) = handle.as_raw() else {
                return false;
            };
            // SAFETY: Winit owns the live HWND for this callback. A null rect queries
            // damage without validating the region or erasing the background.
            unsafe { GetUpdateRect(raw.hwnd.get() as HWND, std::ptr::null_mut(), 0) != 0 }
        })
        .unwrap_or(false)
}
