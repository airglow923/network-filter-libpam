use super::*;

use std::net::AddrParseError;

use anyhow::{Ok, Result};

use crate::error;

#[test]
fn test_find_ip_match_tp_ipv4range() -> Result<()> {
    let ret = find_ip_match("127.0.0.1-127.0.0.1");

    assert_eq!(ret?, Pattern::Ipv4Range);

    Ok(())
}

#[test]
fn test_find_ip_match_tn_ipv4range_preceded_by_invalid() -> Result<()> {
    let ret = find_ip_match("1127.0.0.1-127.0.0.1").expect_err("must fail");

    assert!(error::is_underlying::<String>(&ret));
    assert!(ret.to_string().contains("no matching pattern"));

    Ok(())
}

#[test]
fn test_find_ip_match_tn_ipv4range_superceded_by_invalid() -> Result<()> {
    let ret = find_ip_match("127.0.0.1-127.0.0.1a").expect_err("must fail");

    assert!(error::is_underlying::<String>(&ret));
    assert!(ret.to_string().contains("no matching pattern"));

    Ok(())
}

#[test]
fn test_find_ip_match_tp_ipv4net() -> Result<()> {
    let ret = find_ip_match("127.0.0.1/32");

    assert_eq!(ret?, Pattern::Ipv4Net);

    Ok(())
}

#[test]
fn test_find_ip_match_tp_ipv4net_subnet_0to32() -> Result<()> {
    for i in 0..=32 {
        let ret = find_ip_match(format!("127.0.0.1/{}", i.to_string()).as_str());

        assert_eq!(ret?, Pattern::Ipv4Net);
    }

    Ok(())
}

#[test]
fn test_find_ip_match_tn_ipv4net_invalid_subnet() -> Result<()> {
    let ret = find_ip_match("127.0.0.1/33").expect_err("must fail");

    assert!(error::is_underlying::<String>(&ret));
    assert!(ret.to_string().contains("no matching pattern"));

    Ok(())
}

#[test]
fn test_find_ip_match_tn_ipv4net_invalid_subnet_3digits() -> Result<()> {
    let ret = find_ip_match("127.0.0.1/100").expect_err("must fail");

    assert!(error::is_underlying::<String>(&ret));
    assert!(ret.to_string().contains("no matching pattern"));

    Ok(())
}

#[test]
fn test_find_ip_match_tp_ipv4addr() -> Result<()> {
    let ret = find_ip_match("127.0.0.1");

    assert_eq!(ret?, Pattern::Ipv4Addr);

    Ok(())
}

#[test]
fn test_find_ip_match_tn_ipv4addr_preceded_by_invalid() -> Result<()> {
    let ret = find_ip_match("1127.0.0.1").expect_err("must fail");

    assert!(error::is_underlying::<String>(&ret));
    assert!(ret.to_string().contains("no matching pattern"));

    Ok(())
}

#[test]
fn test_find_ip_match_tn_ipv4addr_superceded_by_invalid() -> Result<()> {
    let ret = find_ip_match("127.0.0.1111").expect_err("must fail");

    assert!(error::is_underlying::<String>(&ret));
    assert!(ret.to_string().contains("no matching pattern"));

    Ok(())
}

// currently regex pattern does not check whether an IP octet is in 0-255
// however, this is handled when parsed as Ipv4Addr
// doing such check twice is unnecessary, so this behavior is expected
#[test]
fn test_find_ip_match_fp_ipv4addr_out_of_range() -> Result<()> {
    let ret = find_ip_match("127.0.0.256");

    assert_eq!(ret?, Pattern::Ipv4Addr);

    Ok(())
}

#[test]
fn test_create_list_ipv4_tp_ipv4addr_single() -> Result<()> {
    let ret = create_list_ipv4(&vec!["127.0.0.255".to_owned()]);

    let list = ret?;
    assert_eq!(list.ips.len(), 1);
    assert_eq!(list.subnets.len(), 0);
    assert_eq!(list.ranges.len(), 0);
    assert!(list.ips.contains(Ipv4Addr::new(127, 0, 0, 255).to_bits()));

    Ok(())
}

#[test]
fn test_create_list_ipv4_tp_ipv4addr_multiple() -> Result<()> {
    let ret = create_list_ipv4(&vec!["127.0.0.255".to_owned(), "0.0.0.0".to_owned()]);

    let list = ret?;
    assert_eq!(list.ips.len(), 2);
    assert_eq!(list.subnets.len(), 0);
    assert_eq!(list.ranges.len(), 0);
    assert!(list.ips.contains(Ipv4Addr::new(127, 0, 0, 255).to_bits()));
    assert!(list.ips.contains(Ipv4Addr::new(0, 0, 0, 0).to_bits()));

    Ok(())
}

#[test]
fn test_create_list_ipv4_tn_ipv4addr_out_of_range() -> Result<()> {
    let ret = create_list_ipv4(&vec!["127.0.0.256".to_owned()]).expect_err("must fail");

    assert!(error::is_underlying::<AddrParseError>(&ret));
    assert!(ret.to_string().contains("IPv4 address"));

    Ok(())
}

#[test]
fn test_create_list_ipv4_tp_ipv4net_single() -> Result<()> {
    let ret = create_list_ipv4(&vec!["127.0.0.255/32".to_owned()]);

    let list = ret?;
    assert_eq!(list.ips.len(), 0);
    assert_eq!(list.subnets.len(), 1);
    assert_eq!(list.ranges.len(), 0);
    assert_eq!(list.subnets[0], "127.0.0.255/32".parse().unwrap());

    Ok(())
}

#[test]
fn test_create_list_ipv4_tp_ipv4net_multiple() -> Result<()> {
    let ret = create_list_ipv4(&vec!["127.0.0.255/32".to_owned(), "0.0.0.0/32".to_owned()]);

    let list = ret?;
    assert_eq!(list.ips.len(), 0);
    assert_eq!(list.subnets.len(), 2);
    assert_eq!(list.ranges.len(), 0);
    assert_eq!(list.subnets[0], "127.0.0.255/32".parse().unwrap());
    assert_eq!(list.subnets[1], "0.0.0.0/32".parse().unwrap());

    Ok(())
}

#[test]
fn test_create_list_ipv4_tn_ipv4net_invalid_subnet() -> Result<()> {
    let ret = create_list_ipv4(&vec!["127.0.0.255/33".to_owned()]).expect_err("must fail");

    assert!(error::is_underlying::<String>(&ret));
    assert!(ret.to_string().contains("no matching pattern"));

    Ok(())
}

#[test]
fn test_create_list_ipv4_tp_ipv4range_single() -> Result<()> {
    let ret = create_list_ipv4(&vec!["127.0.0.254-127.0.0.255".to_owned()]);

    let list = ret?;
    assert_eq!(list.ips.len(), 0);
    assert_eq!(list.subnets.len(), 0);
    assert_eq!(list.ranges.len(), 1);
    assert_eq!(list.ranges[0].0, Ipv4Addr::new(127, 0, 0, 254));
    assert_eq!(list.ranges[0].1, Ipv4Addr::new(127, 0, 0, 255));

    Ok(())
}

#[test]
fn test_create_list_ipv4_tn_ipv4range_equal() -> Result<()> {
    let ret = create_list_ipv4(&vec!["127.0.0.254-127.0.0.254".to_owned()]).expect_err("must fail");

    assert!(error::is_underlying::<String>(&ret));
    assert!(ret.to_string().contains("IP on left side"));

    Ok(())
}

#[test]
fn test_create_list_ipv4_tn_ipv4range_invalid() -> Result<()> {
    let ret = create_list_ipv4(&vec!["127.0.0.255-127.0.0.254".to_owned()]).expect_err("must fail");

    assert!(error::is_underlying::<String>(&ret));
    assert!(ret.to_string().contains("IP on left side"));

    Ok(())
}
