use std::ffi::c_int;

use crate::ffi::pam::{PAM_IGNORE, PAM_SUCCESS, pam_handle_t, pam_module};
use crate::ffi::types::argv_t;
use crate::log::log_unimplemented_pam_function;

#[macro_use]
mod debug;

#[macro_use]
pub mod macros;

pub mod auth;
pub mod c_utils;
pub mod config;
pub mod domain;
pub mod error;
pub mod ffi;
pub mod filter;
pub mod item;
pub mod log;
pub mod network;
pub mod parser;
pub mod pattern;

/// # Safety
///
/// * `pamh` must be a valid handle from `pam_start`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pam_sm_authenticate(
    pamh: *mut pam_handle_t,
    flags: c_int,
    argc: c_int,
    argv: argv_t,
) -> c_int {
    unsafe { auth::authenticate(pamh, flags, argc, argv) }
}

/// # Safety
///
/// * `pamh` must be a valid handle from `pam_start`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pam_sm_setcred(
    _pamh: *mut pam_handle_t,
    _flags: c_int,
    _argc: c_int,
    _argv: argv_t,
) -> c_int {
    PAM_SUCCESS
}

/// # Safety
///
/// * `pamh` must be a valid handle from `pam_start`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pam_sm_acct_mgmt(
    pamh: *mut pam_handle_t,
    _flags: c_int,
    _argc: c_int,
    _argv: argv_t,
) -> c_int {
    unsafe { log_unimplemented_pam_function(pamh, "pam_sm_acct_mgmt") };
    PAM_IGNORE
}

/// # Safety
///
/// * `pamh` must be a valid handle from `pam_start`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pam_sm_open_session(
    pamh: *mut pam_handle_t,
    _flags: c_int,
    _argc: c_int,
    _argv: argv_t,
) -> c_int {
    unsafe { log_unimplemented_pam_function(pamh, "pam_sm_open_session") };
    PAM_IGNORE
}

/// # Safety
///
/// * `pamh` must be a valid handle from `pam_start`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pam_sm_close_session(
    pamh: *mut pam_handle_t,
    _flags: c_int,
    _argc: c_int,
    _argv: argv_t,
) -> c_int {
    unsafe { log_unimplemented_pam_function(pamh, "pam_sm_close_session") };
    PAM_IGNORE
}

/// # Safety
///
/// * `pamh` must be a valid handle from `pam_start`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pam_sm_chauthtok(
    pamh: *mut pam_handle_t,
    _flags: c_int,
    _argc: c_int,
    _argv: argv_t,
) -> c_int {
    unsafe { log_unimplemented_pam_function(pamh, "pam_sm_chauthtok") };
    PAM_IGNORE
}

// PAM no longer supports static libraries
// https://github.com/linux-pam/linux-pam/commit/a684595c0bbd88df71285f43fb27630e3829121e
#[allow(non_upper_case_globals)]
#[unsafe(no_mangle)]
pub static mut _pam_listfile_modstruct: pam_module = pam_module {
    name: config::PAM_MODULE_NAME.as_ptr(),
    pam_sm_authenticate: Some(pam_sm_authenticate),
    pam_sm_setcred: Some(pam_sm_setcred),
    pam_sm_acct_mgmt: Some(pam_sm_acct_mgmt),
    pam_sm_open_session: Some(pam_sm_open_session),
    pam_sm_close_session: Some(pam_sm_close_session),
    pam_sm_chauthtok: Some(pam_sm_chauthtok),
};
