use std::ffi::{c_char, c_int};
use std::ptr::null_mut;

use libc::{self, addrinfo, sockaddr, socklen_t};

pub struct AddrinfoBuilder {
    ai_flags: c_int,
    ai_family: c_int,
    ai_socktype: c_int,
    ai_protocol: c_int,
    ai_addrlen: socklen_t,
    ai_addr: *mut sockaddr,
    ai_canonname: *mut c_char,
    ai_next: *mut addrinfo,
}

impl AddrinfoBuilder {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            ai_flags: libc::AI_V4MAPPED | libc::AI_ADDRCONFIG,
            ai_family: libc::AF_UNSPEC,
            ai_socktype: 0,
            ai_protocol: 0,
            ai_addrlen: 0,
            ai_addr: null_mut(),
            ai_canonname: null_mut(),
            ai_next: null_mut(),
        }
    }

    #[allow(dead_code)]
    pub fn flags(mut self, flags: c_int) -> AddrinfoBuilder {
        self.ai_flags = flags;
        self
    }

    #[allow(dead_code)]
    pub fn family(mut self, family: c_int) -> AddrinfoBuilder {
        self.ai_family = family;
        self
    }

    #[allow(dead_code)]
    pub fn socktype(mut self, socktype: c_int) -> AddrinfoBuilder {
        self.ai_socktype = socktype;
        self
    }

    #[allow(dead_code)]
    pub fn protocol(mut self, protocol: c_int) -> AddrinfoBuilder {
        self.ai_protocol = protocol;
        self
    }

    #[must_use]
    pub fn build(self) -> addrinfo {
        addrinfo {
            ai_flags: self.ai_flags,
            ai_family: self.ai_family,
            ai_socktype: self.ai_socktype,
            ai_protocol: self.ai_protocol,
            ai_addrlen: self.ai_addrlen,
            ai_addr: self.ai_addr,
            ai_canonname: self.ai_canonname,
            ai_next: self.ai_next,
        }
    }
}
