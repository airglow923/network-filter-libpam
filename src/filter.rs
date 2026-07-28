use std::collections::HashSet;
use std::marker::Sized;
use std::net::{IpAddr, Ipv4Addr};

use anyhow::{Result, bail};

use crate::domain;
use crate::network;
use crate::pattern;

use domain::AiFamily;

pub trait Filter {
    type Value: ?Sized;

    fn contains(&self, value: &Self::Value) -> bool;
    fn is_empty(&self) -> bool;
}

#[derive(Debug)]
pub struct FilterIp {
    list_ipv4: network::Ipv4List,
}

#[derive(Debug, Default)]
pub struct FilterUser {
    users: HashSet<String>,
}

impl Filter for FilterIp {
    type Value = str;

    fn contains(&self, rhost: &str) -> bool {
        let ip = match rhost.parse::<Ipv4Addr>() {
            Ok(x) => x,
            Err(_) => return false,
        };

        if self.list_ipv4.ips.contains(ip.to_bits()) {
            return true;
        }

        for subnet in &self.list_ipv4.subnets {
            if subnet.contains(&ip) {
                return true;
            }
        }

        for range in &self.list_ipv4.ranges {
            let (lower, upper) = &range;

            if lower <= &ip && &ip <= upper {
                return true;
            }
        }

        false
    }

    fn is_empty(&self) -> bool {
        let network::Ipv4List {
            ips,
            subnets,
            ranges,
        } = &self.list_ipv4;

        ips.is_empty() && subnets.is_empty() && ranges.is_empty()
    }
}

impl Filter for FilterUser {
    type Value = str;

    fn contains(&self, user: &str) -> bool {
        self.users.contains(user)
    }

    fn is_empty(&self) -> bool {
        self.users.is_empty()
    }
}

pub fn filter_from_users(users: &Vec<String>) -> Result<FilterUser> {
    let mut filter = FilterUser::default();
    let pat_username = pattern::pat_username();

    for user in users {
        if pat_username.is_match(&user)? {
            filter.users.insert(user.to_string());
        } else {
            bail!("'{}' wrong username syntax", user);
        }
    }

    Ok(filter)
}

pub fn filter_from_hosts(ips: &Vec<String>, domains: &Vec<String>) -> Result<FilterIp> {
    let mut list_ipv4 = network::create_list_ipv4(&ips)?;
    let pat_fqdn = pattern::pat_fqdn();

    for domain in domains {
        if !pat_fqdn.is_match(&domain)? {
            bail!("'{}' wrong domain syntax", domain);
        }
    }

    let lookups = domain::get_ips_from_domains(&domains, &AiFamily::AF_INET)?;

    for (domain, lookup) in lookups {
        for ip in lookup {
            let IpAddr::V4(ipv4) = ip else {
                bail!("domain '{}' does not belong to IPv4", domain);
            };
            list_ipv4.ips.insert(ipv4.to_bits());
        }
    }

    Ok(FilterIp { list_ipv4 })
}
