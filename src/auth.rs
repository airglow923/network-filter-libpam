use std::ffi::c_int;

use libc::{LOG_ERR, LOG_INFO};

use crate::ffi::pam::{PAM_AUTH_ERR, PAM_AUTHINFO_UNAVAIL, PAM_SUCCESS, pamh_t};
use crate::ffi::types::argv_t;
use crate::filter::{self, Filter, FilterIp, FilterUser};
use crate::log::pam_syslog;
use crate::{item, parser};

macro_rules! pam_syslog_on_err {
    ($e: expr, $pamh: expr $(,)?) => {
        match $e {
            Ok(x) => x,
            Err(e) => {
                unsafe { pam_syslog($pamh, LOG_ERR, &e.to_string()) };
                return PAM_AUTHINFO_UNAVAIL;
            }
        }
    };
}

fn auth_user(allowed_users: &FilterUser, user: &str, pamh: pamh_t) -> c_int {
    // allow all users if rules not set
    if allowed_users.is_empty() || allowed_users.contains(user) {
        let msg = format!("user '{}' allowed", user);
        unsafe { pam_syslog(pamh, LOG_INFO, &msg) };
        return PAM_SUCCESS;
    }

    let msg = format!("user '{}' not allowed", user);
    unsafe { pam_syslog(pamh, LOG_ERR, &msg) };
    PAM_AUTH_ERR
}

fn auth_rhost(allowed_hosts: &FilterIp, rhost: &str, pamh: pamh_t) -> c_int {
    // allow all hosts if rules not set
    if allowed_hosts.is_empty() || allowed_hosts.contains(rhost) {
        let msg = format!("host '{}' allowed", rhost);
        unsafe { pam_syslog(pamh, LOG_INFO, &msg) };
        return PAM_SUCCESS;
    }

    let msg = format!("host '{}' not allowed", rhost);
    unsafe { pam_syslog(pamh, LOG_ERR, &msg) };
    PAM_AUTH_ERR
}

/// # Safety
///
/// * `pamh` must be a valid handle from `pam_start`.
pub unsafe fn authenticate(pamh: pamh_t, _flags: c_int, argc: c_int, argv: argv_t) -> c_int {
    let parsed = pam_syslog_on_err!(parser::process_pam_args(argc, argv), pamh);
    let conn = pam_syslog_on_err!(unsafe { item::get_pam_connection(pamh) }, pamh);

    let allowed_users = pam_syslog_on_err!(filter::filter_from_users(&parsed.user_allow), pamh);
    let allowed_hosts = pam_syslog_on_err!(
        filter::filter_from_hosts(&parsed.ip_allow, &parsed.domain_allow),
        pamh
    );

    let item::Connection {
        user,
        service: _service,
        ruser: _ruser,
        rhost,
    } = &conn;

    if auth_user(&allowed_users, user, pamh) != PAM_SUCCESS {
        return PAM_AUTH_ERR;
    }

    if auth_rhost(&allowed_hosts, rhost, pamh) != PAM_SUCCESS {
        return PAM_AUTH_ERR;
    }

    let msg = format!("'{}@{}' authentication succeeded", user, rhost);
    unsafe { pam_syslog(pamh, LOG_INFO, &msg) };
    PAM_SUCCESS
}
