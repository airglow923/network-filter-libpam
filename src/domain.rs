use std::collections::HashMap;
use std::ffi::{c_char, c_int};
use std::io::Error;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::ptr::{null, null_mut};

use anyhow::{Result, bail};
use libc;

use crate::c_utils::parse_c_string;
use crate::domain::addrinfo_builder::AddrinfoBuilder;
use crate::domain::addrinfo_smart_pointer::AddrinfoSmartPointer;

pub mod addrinfo_builder;
pub mod addrinfo_smart_pointer;

const NI_MAXHOST_USIZE: usize = libc::NI_MAXHOST as usize;

#[allow(non_camel_case_types)]
pub enum AiFamily {
    AF_INET,
    AF_INET6,
    AF_UNSPEC,
}

fn eai_get_err_msg(err: c_int) -> String {
    match err {
        libc::EAI_BADFLAGS => "EAI_BADFLAGS: addrinfo.ai_flags contains invalid flags".to_owned(),
        libc::EAI_NONAME => "EAI_NONAME: wrong host or service provided as arguments".to_owned(),
        libc::EAI_AGAIN => "EAI_AGAIN: temporary failure in name resolution".to_owned(),
        libc::EAI_FAIL => "EAI_FAIL: permanent failure in name resolution".to_owned(),
        libc::EAI_NODATA => "EAI_NODATA: host exists but no network address".to_owned(),
        libc::EAI_FAMILY => "EAI_FAMILY: invalid address family".to_owned(),
        libc::EAI_SOCKTYPE => {
            "EAI_SOCKTYPE: invalid socket type or incompatible with protocol".to_owned()
        }
        libc::EAI_SERVICE => {
            "EAI_SERVICE: requested service incompatible with socket type".to_owned()
        }
        libc::EAI_MEMORY => "EAI_MEMORY: out of memory".to_owned(),
        libc::EAI_SYSTEM => format!("EAI_SYSTEM: other system error: {}", Error::last_os_error()),
        libc::EAI_OVERFLOW => "EAI_OVERFLOW: provided buffer too small".to_owned(),
        _ => format!("unknown error: {}", err),
    }
}

pub fn get_domain_from_ip(ip: IpAddr) -> Result<String> {
    let ip_nullterminated = format!("{}\0", ip);
    let node = ip_nullterminated.as_ptr() as *const c_char;
    let hints = AddrinfoBuilder::new().flags(libc::AI_NUMERICHOST).build();
    let mut res = AddrinfoSmartPointer::new();

    let ret = unsafe { debug_time!(libc::getaddrinfo(node, null(), &hints, &mut res.addrinfo)) };

    if ret != 0 {
        bail!(eai_get_err_msg(ret));
    }

    let dret = unsafe { *res.addrinfo };
    let mut host: [c_char; NI_MAXHOST_USIZE] = [0; NI_MAXHOST_USIZE];

    let ret = unsafe {
        debug_time!(libc::getnameinfo(
            dret.ai_addr,
            dret.ai_addrlen,
            host.as_mut_ptr(),
            libc::NI_MAXHOST,
            null_mut(),
            0,
            libc::NI_NAMEREQD,
        ))
    };

    if ret != 0 {
        bail!(eai_get_err_msg(ret));
    }

    Ok(unsafe { parse_c_string(host.as_ptr()) })
}

pub fn get_ips_from_domain(domain: &str, ai_family: &AiFamily) -> Result<Vec<IpAddr>> {
    let domain_nullterminated = format!("{}\0", domain);
    let node = domain_nullterminated.as_ptr() as *const c_char;
    let hints = AddrinfoBuilder::new()
        .flags(libc::AI_CANONNAME)
        .family(match ai_family {
            AiFamily::AF_INET => libc::AF_INET,
            AiFamily::AF_INET6 => libc::AF_INET6,
            AiFamily::AF_UNSPEC => libc::AF_UNSPEC,
        })
        .socktype(libc::SOCK_DGRAM)
        .build();
    let mut res = AddrinfoSmartPointer::new();

    let ret = unsafe { debug_time!(libc::getaddrinfo(node, null(), &hints, &mut res.addrinfo)) };

    if ret != 0 {
        bail!(eai_get_err_msg(ret));
    }

    let mut p = res.addrinfo;
    let mut lookup = Vec::new();

    while !p.is_null() {
        let dp = unsafe { *p };
        let mut host: [c_char; NI_MAXHOST_USIZE] = [0; NI_MAXHOST_USIZE];

        let ret = unsafe {
            debug_time!(libc::getnameinfo(
                dp.ai_addr,
                dp.ai_addrlen,
                host.as_mut_ptr(),
                libc::NI_MAXHOST,
                null_mut(),
                0,
                libc::NI_NUMERICHOST,
            ))
        };

        if ret != 0 {
            bail!(eai_get_err_msg(ret));
        }

        let ip_str = unsafe { parse_c_string(host.as_ptr()) };
        let ip = match dp.ai_family {
            libc::AF_INET => IpAddr::V4(ip_str.parse::<Ipv4Addr>()?),
            libc::AF_INET6 => IpAddr::V6(ip_str.parse::<Ipv6Addr>()?),
            _ => bail!("Unsupported address family: {}", dp.ai_family),
        };

        lookup.push(ip);

        p = dp.ai_next;
    }

    Ok(lookup)
}

pub fn get_ips_from_domains(
    domains: &Vec<String>,
    ai_family: &AiFamily,
) -> Result<HashMap<String, Vec<IpAddr>>> {
    let mut lookups = HashMap::new();

    for domain in domains {
        match get_ips_from_domain(domain, ai_family) {
            Ok(ips) => {
                lookups.insert(domain.to_string(), ips);
            }
            Err(e) => {
                let context = format!("fail to process domain '{}'", domain);
                return Err(e.context(context));
            }
        }
    }

    Ok(lookups)
}

#[cfg(test)]
mod tests;
