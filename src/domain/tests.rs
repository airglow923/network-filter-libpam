use std::process::{Command, Output};

use anyhow::{Context, Result};

use super::*;
use crate::error;

fn get_ips_from_domain_with_dig(domain: &str) -> Result<Vec<Ipv4Addr>> {
    let Output {
        status,
        stdout,
        stderr,
    } = Command::new("dig")
        .args(["-4", "+short", domain, "@1.1.1.1"])
        .output()?;

    let stdout_parsed = String::from_utf8(stdout)?;
    let stderr_parsed = String::from_utf8(stderr)?;

    if !status.success() {
        bail!(
            "dig failed with stdout: {}, stderr: {}",
            stdout_parsed,
            stderr_parsed
        );
    }

    let lines: Vec<&str> = stdout_parsed.trim().split("\n").collect();
    let mut queries = Vec::new();

    for line in lines {
        let ip = line
            .parse::<Ipv4Addr>()
            .with_context(|| format!("failed to parse IP: '{}'", line))?;

        queries.push(ip);
    }

    queries.sort();

    Ok(queries)
}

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
    assert!(
        ret.to_string() == eai_get_err_msg(libc::EAI_NONAME)
            || ret.to_string() == eai_get_err_msg(libc::EAI_AGAIN)
    );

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

// getaddrinfo doesn't allow callers to specify DNS resolvers and even if it
// does, the results vary in different locations and caching.
#[test]
#[ignore = "too many factors affecting test"]
fn test_get_ips_from_domain_tp_ipv4_real_google_com() -> Result<()> {
    let mut queries = get_ips_from_domain("google.com", &AiFamily::AF_INET)?;
    let queries_from_dig = get_ips_from_domain_with_dig("google.com")?;

    assert_eq!(queries.len(), queries_from_dig.len());

    queries.sort();

    for i in 0..queries.len() {
        let lhs = queries.get(i).expect("must exist");
        let rhs = queries_from_dig.get(i).expect("must exist");

        println!("comparing '{}' and '{}'", lhs, rhs);

        assert_eq!(lhs, rhs);
    }

    Ok(())
}

#[test]
fn test_get_ips_from_domain_tp_ipv4_real_akisame_xyz() -> Result<()> {
    let mut queries = get_ips_from_domain("akisame.xyz", &AiFamily::AF_INET)?;
    let queries_from_dig = get_ips_from_domain_with_dig("akisame.xyz")?;

    assert_eq!(queries.len(), queries_from_dig.len());

    queries.sort();

    for (i, q) in queries.iter().enumerate() {
        println!("get_ips_from_domain[{}]: {}", i, q);
    }

    for (i, q) in queries_from_dig.iter().enumerate() {
        println!("get_ips_from_domain_with_dig[{}]: {}", i, q);
    }

    for i in 0..queries.len() {
        let lhs = queries.get(i).expect("must exist");
        let rhs = queries_from_dig.get(i).expect("must exist");

        println!("comparing '{}' and '{}'", lhs, rhs);

        assert_eq!(lhs, rhs);
    }

    Ok(())
}
