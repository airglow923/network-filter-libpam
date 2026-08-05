use std::ffi::{c_char, c_int};

use libc;

use crate::ffi::pam::{self, pam_handle_t};

pub fn syslog(priority: c_int, msg: &str) {
    unsafe {
        libc::syslog(priority, format!("{}\0", msg).as_ptr() as *const c_char);
    }
}

/// # Safety
///
/// * `libpam`'s [`pam_syslog`] already checks whether `pamh` is valid. So it
///   is redundant to repeat it in this code.
///
/// [`pam_syslog`]: https://github.com/linux-pam/linux-pam/blob/07f1d987466b33780c7147d9d55e1a52425b5005/libpam/pam_syslog.c#L78
pub unsafe fn pam_syslog(pamh: *const pam_handle_t, priority: c_int, msg: &str) {
    unsafe {
        pam::pam_syslog(
            pamh,
            priority,
            format!("{}\0", msg).as_ptr() as *const c_char,
        );
    }
}

/// # Safety
///
/// * `libpam`'s [`pam_syslog`] already checks whether `pamh` is valid. So it
///   is redundant to repeat it in this code.
///
/// [`pam_syslog`]: https://github.com/linux-pam/linux-pam/blob/07f1d987466b33780c7147d9d55e1a52425b5005/libpam/pam_syslog.c#L78
pub unsafe fn log_unimplemented_pam_function(pamh: *mut pam_handle_t, name: &str) {
    unsafe {
        pam_syslog(
            pamh,
            libc::LOG_INFO,
            format!("feature '{}' not implemented", name).as_str(),
        )
    };
}
