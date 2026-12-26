//! C functions for the Apple and Windows apps. See apple/Shared/Hopdrop.h
//! and windows/Hopdrop/Bridge.cs.

use std::ffi::{CStr, CString, c_char};

/// # Safety
/// `command` must be a valid C string. Free the result with `hopdrop_free`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hopdrop_call(command: *const c_char) -> *mut c_char {
    // SAFETY: promised by the caller.
    let command = unsafe { CStr::from_ptr(command) }.to_string_lossy();
    // JSON escapes zero bytes, so this cannot fail.
    CString::new(crate::call(&command)).unwrap_or_default().into_raw()
}

/// # Safety
/// `text` must come from `hopdrop_call` and not have been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hopdrop_free(text: *mut c_char) {
    // SAFETY: promised by the caller.
    drop(unsafe { CString::from_raw(text) });
}
