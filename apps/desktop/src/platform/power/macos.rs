use objc2_foundation::NSString;
use std::ffi::c_void;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOPMAssertionCreateWithName(
        kind: *const c_void,
        level: u32,
        reason: *const c_void,
        id: *mut u32,
    ) -> i32;
    fn IOPMAssertionRelease(id: u32) -> i32;
}

pub(super) struct Request(u32);

impl Request {
    pub(super) fn acquire(reason: &str) -> anyhow::Result<Self> {
        const ASSERTION_LEVEL_ON: u32 = 255;
        let kind = NSString::from_str("PreventUserIdleSystemSleep");
        let reason = NSString::from_str(reason);
        let mut id = 0;
        // SAFETY: NSString is toll-free bridged to CFString. Both strings and
        // the writable assertion ID live across this synchronous IOKit call.
        let status = unsafe {
            IOPMAssertionCreateWithName(
                std::ptr::from_ref(&*kind).cast(),
                ASSERTION_LEVEL_ON,
                std::ptr::from_ref(&*reason).cast(),
                &mut id,
            )
        };
        anyhow::ensure!(status == 0, "IOPMAssertionCreateWithName: {status:#x}");
        Ok(Self(id))
    }
}

impl Drop for Request {
    fn drop(&mut self) {
        // SAFETY: Only a successful creation returns this unique assertion ID.
        let status = unsafe { IOPMAssertionRelease(self.0) };
        if status != 0 {
            tracing::warn!(status, "Failed to release idle sleep assertion");
        }
    }
}
