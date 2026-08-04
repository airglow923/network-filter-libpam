
use super::*;
use anyhow::Result;

use crate::error;

#[test]
fn test_get_domain_from_ip_tp_ipv4_localhost() -> Result<()> {
    let ret = get_domain_from_ip(IpAddr::V4("127.0.0.1".parse::<Ipv4Addr>()?));

    assert_eq!(ret?, "localhost");

    Ok(())
}

#[test]
fn test_get_domain_from_ip_tn_ipv4_0000() -> Result<()> {
    let ret =
        get_domain_from_ip(IpAddr::V4("0.0.0.0".parse::<Ipv4Addr>()?)).expect_err("must fail");

    assert!(error::is_underlying::<String>(&ret));
    assert!(ret.to_string().contains("EAI_NONAME"));

    Ok(())
}

#[test]
fn test_get_domain_from_ip_tp_ipv6_localhost() -> Result<()> {
    let ret = get_domain_from_ip(IpAddr::V6("::1".parse::<Ipv6Addr>()?));

    assert!(ret?.contains("localhost"));

    Ok(())
}

#[test]
fn test_get_domain_from_ip_tn_ipv6_any() -> Result<()> {
    let ret = get_domain_from_ip(IpAddr::V6("::".parse::<Ipv6Addr>()?)).expect_err("must fail");

    assert!(error::is_underlying::<String>(&ret));
    assert!(ret.to_string().contains("EAI_NONAME"));

    Ok(())
}
