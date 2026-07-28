use std::ffi::c_int;

use libc;

use crate::ffi::{pam, types};
use crate::filter;
use crate::item;
use crate::log;
use crate::parser;

use libc::{LOG_ERR, LOG_INFO};

use filter::{Filter, FilterIp, FilterUser};
use log::pam_syslog;
use pam::pamh_t;
use pam::{PAM_AUTH_ERR, PAM_AUTHINFO_UNAVAIL, PAM_SUCCESS};
use types::argv_t;

macro_rules! pam_syslog_on_err {
    ($e: expr, $pamh: expr $(,)?) => {
        match $e {
            Ok(x) => x,
            Err(e) => {
                pam_syslog($pamh, LOG_ERR, &e.to_string());
                return PAM_AUTHINFO_UNAVAIL;
            }
        }
    };
}

fn auth_user(allowed_users: &FilterUser, user: &str, pamh: pamh_t) -> c_int {
    // allow all users if rules not set
    if allowed_users.is_empty() || allowed_users.contains(user) {
        let msg = format!("user '{}' allowed", user);
        pam_syslog(pamh, LOG_INFO, &msg);
        return PAM_SUCCESS;
    }

    let msg = format!("user '{}' not allowed", user);
    pam_syslog(pamh, LOG_ERR, &msg);
    PAM_AUTH_ERR
}

fn auth_rhost(allowed_hosts: &FilterIp, rhost: &str, pamh: pamh_t) -> c_int {
    // allow all hosts if rules not set
    if allowed_hosts.is_empty() || allowed_hosts.contains(rhost) {
        let msg = format!("host '{}' allowed", rhost);
        pam_syslog(pamh, LOG_INFO, &msg);
        return PAM_SUCCESS;
    }

    let msg = format!("host '{}' not allowed", rhost);
    pam_syslog(pamh, LOG_ERR, &msg);
    PAM_AUTH_ERR
}

pub fn authenticate(pamh: pamh_t, _flags: c_int, argc: c_int, argv: argv_t) -> c_int {
    let parsed = pam_syslog_on_err!(parser::process_pam_args(argc, argv), pamh);
    let conn = pam_syslog_on_err!(item::get_pam_connection(pamh), pamh);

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
    pam_syslog(pamh, LOG_INFO, &msg);
    PAM_SUCCESS
}
