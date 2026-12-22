use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows_sys::Win32::{
    Foundation::INVALID_HANDLE_VALUE,
    System::{
        Power::{
            PowerClearRequest, PowerCreateRequest, PowerRequestSystemRequired, PowerSetRequest,
        },
        SystemServices::POWER_REQUEST_CONTEXT_VERSION,
        Threading::{POWER_REQUEST_CONTEXT_SIMPLE_STRING, REASON_CONTEXT, REASON_CONTEXT_0},
    },
};

pub(super) struct Request(OwnedHandle);

impl Request {
    pub(super) fn acquire(reason: &str) -> anyhow::Result<Self> {
        let mut message: Vec<_> = reason.encode_utf16().chain(Some(0)).collect();
        let context = REASON_CONTEXT {
            Version: POWER_REQUEST_CONTEXT_VERSION,
            Flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
            Reason: REASON_CONTEXT_0 {
                SimpleReasonString: message.as_mut_ptr(),
            },
        };
        // SAFETY: The context refers to a live NUL-terminated UTF-16 string.
        let raw = unsafe { PowerCreateRequest(&context) };
        if raw == INVALID_HANDLE_VALUE || raw.is_null() {
            return Err(std::io::Error::last_os_error().into());
        }
        // SAFETY: The newly created request is ours to close with CloseHandle.
        let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
        // SAFETY: The handle is live. This flag affects idle sleep only.
        if unsafe { PowerSetRequest(handle.as_raw_handle(), PowerRequestSystemRequired) } == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        Ok(Self(handle))
    }
}

impl Drop for Request {
    fn drop(&mut self) {
        // SAFETY: Balance the single successful request before closing its handle.
        if unsafe { PowerClearRequest(self.0.as_raw_handle(), PowerRequestSystemRequired) } == 0 {
            tracing::warn!(error = %std::io::Error::last_os_error(), "Failed to clear idle sleep request");
        }
    }
}
