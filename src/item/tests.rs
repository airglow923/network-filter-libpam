use std::os::raw::c_void;
use std::ptr::null_mut;

use anyhow::Result;

use super::*;
use crate::config::PAM_MODULE_NAME;
use crate::ffi::pam::{
    self, PAM_SUCCESS, pam_conv, pam_end, pam_handle_t, pam_set_item, pam_start,
};

#[test]
fn test_get_pam_connection_tp_no_remote() {
    let conv: pam_conv = pam_conv::default();
    let mut pamh: *mut pam_handle_t = null_mut();

    assert!(pamh.is_null());

    let ret = unsafe { pam_start(PAM_MODULE_NAME.as_ptr(), c"doe".as_ptr(), &conv, &mut pamh) };

    assert_eq!(ret, PAM_SUCCESS);
    assert!(!pamh.is_null());

    let ret = unsafe { get_pam_connection(pamh) };
    assert!(ret.is_ok());

    let connection = ret.unwrap();

    assert_eq!(
        connection.service,
        PAM_MODULE_NAME.to_string_lossy().into_owned()
    );
    assert_eq!(connection.user, "doe");
    assert_eq!(connection.ruser, "");
    assert_eq!(connection.rhost, "");

    let ret = unsafe { pam_end(pamh, PAM_SUCCESS) };

    assert_eq!(ret, PAM_SUCCESS);
}

#[test]
fn test_get_pam_connection_tp_remote() {
    let conv: pam_conv = pam_conv::default();
    let mut pamh: *mut pam_handle_t = null_mut();

    assert!(pamh.is_null());

    let ret = unsafe { pam_start(PAM_MODULE_NAME.as_ptr(), c"doe".as_ptr(), &conv, &mut pamh) };

    assert_eq!(ret, PAM_SUCCESS);
    assert_ne!(pamh, null_mut());

    let ret = unsafe { pam_set_item(pamh, pam::PAM_RUSER, c"hyundeok".as_ptr() as *const c_void) };
    assert_eq!(ret, PAM_SUCCESS);

    let ret = unsafe { pam_set_item(pamh, pam::PAM_RHOST, c"localhost".as_ptr() as *const c_void) };
    assert_eq!(ret, PAM_SUCCESS);

    let ret = unsafe { get_pam_connection(pamh) };
    assert!(ret.is_ok());

    let connection = ret.unwrap();

    assert_eq!(
        connection.service,
        PAM_MODULE_NAME.to_string_lossy().into_owned()
    );
    assert_eq!(connection.user, "doe");
    assert_eq!(connection.ruser, "hyundeok");
    assert_eq!(connection.rhost, "localhost");

    let ret = unsafe { pam_end(pamh, PAM_SUCCESS) };

    assert_eq!(ret, PAM_SUCCESS);
}

#[test]
fn test_get_pam_connection_tn_null() -> Result<()> {
    let pamh: *mut pam_handle_t = null_mut();
    let ret = unsafe { get_pam_connection(pamh) }.expect_err("must fail");

    assert_eq!(ret.to_string(), "null pamh passed");

    Ok(())
}
