use std::net::Ipv4Addr;

use anyhow::{Result, bail};
use ipnet::Ipv4Net;
use roaring::RoaringBitmap;

use crate::pattern;

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Pattern {
    Ipv4Addr,
    #[allow(dead_code)]
    Ipv6Addr,
    Ipv4Net,
    #[allow(dead_code)]
    Ipv6Net,
    Ipv4Range,
    #[allow(dead_code)]
    Ipv6Range,
}

#[derive(Debug)]
pub enum IpList {
    V4(Ipv4List),
}

#[derive(Debug)]
pub struct Ipv4List {
    pub ips: RoaringBitmap,
    pub subnets: Vec<Ipv4Net>,
    pub ranges: Vec<(Ipv4Addr, Ipv4Addr)>,
}

fn find_ip_match(ip: &str) -> Result<Pattern> {
    let pat_ipv4_range = pattern::pat_ipv4_range();

    if pat_ipv4_range.is_match(ip)? {
        return Ok(Pattern::Ipv4Range);
    }

    let pat_ipv4_subnet = pattern::pat_ipv4_subnet();

    if pat_ipv4_subnet.is_match(ip)? {
        return Ok(Pattern::Ipv4Net);
    }

    let pat_ipv4 = pattern::pat_ipv4();

    if pat_ipv4.is_match(ip)? {
        return Ok(Pattern::Ipv4Addr);
    }

    bail!("'{}' no matching pattern", ip)
}

pub fn create_list_ipv4(ip_list: &Vec<String>) -> Result<Ipv4List> {
    let mut ips = RoaringBitmap::new();
    let mut subnets = Vec::new();
    let mut ranges = Vec::new();

    for ip in ip_list {
        let pat = find_ip_match(&ip)?;

        let ret: Result<(), String> = match pat {
            Pattern::Ipv4Addr => {
                ips.insert(ip.parse::<Ipv4Addr>()?.to_bits());
                Ok(())
            }
            Pattern::Ipv4Net => {
                subnets.push(ip.parse::<Ipv4Net>()?);
                Ok(())
            }
            Pattern::Ipv4Range => {
                let range: Vec<_> = ip.split('-').collect();

                if let [lower, upper] = &range[0..2] {
                    if lower >= upper {
                        bail!(
                            "'{}' IP on left side should be lower than the right one",
                            ip
                        );
                    }
                    ranges.push((lower.parse::<Ipv4Addr>()?, upper.parse::<Ipv4Addr>()?));
                } else {
                    bail!("'{}' wrong input for IPv4 range syntax", ip);
                }

                Ok(())
            }
            _ => Err("no matching pattern".to_owned()),
        };

        if let Err(e) = ret {
            bail!(e);
        }
    }

    Ok(Ipv4List {
        ips,
        subnets,
        ranges,
    })
}

#[cfg(test)]
mod tests;
