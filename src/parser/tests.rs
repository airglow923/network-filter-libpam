use super::*;

use crate::error;

#[test]
fn test_process_pam_args_tn_invalid() -> Result<()> {
    let argv = [
        c"asdf".as_ptr(),
        c"qwer".as_ptr(),
        c"the".as_ptr(),
        c"qerqwe".as_ptr(),
    ];

    let ret = process_pam_args(argv.len() as c_int, argv.as_ptr()).expect_err("must fail");

    assert!(error::is_underlying::<clap::Error>(&ret));
    assert_eq!(
        error::downcast_ref::<clap::Error>(&ret)?.kind(),
        ErrorKind::UnknownArgument
    );

    Ok(())
}

#[test]
fn test_process_pam_args_tn_empty() -> Result<()> {
    let argv = [];

    let ret = process_pam_args(argv.len() as c_int, argv.as_ptr()).expect_err("must fail");

    assert!(error::is_underlying::<clap::Error>(&ret));
    assert_eq!(
        error::downcast_ref::<clap::Error>(&ret)?.kind(),
        ErrorKind::MissingRequiredArgument
    );

    Ok(())
}

#[test]
fn test_process_pam_args_tn_flag_without_hyphens() -> Result<()> {
    let argv = [c"ip-allow".as_ptr()];

    let ret = process_pam_args(argv.len() as c_int, argv.as_ptr()).expect_err("must fail");

    assert!(error::is_underlying::<clap::Error>(&ret));
    assert_eq!(
        error::downcast_ref::<clap::Error>(&ret)?.kind(),
        ErrorKind::UnknownArgument
    );

    Ok(())
}

#[test]
fn test_process_pam_args_tn_ip_allow_value_empty() -> Result<()> {
    let argv = [c"--ip-allow".as_ptr()];

    let ret = process_pam_args(argv.len() as c_int, argv.as_ptr()).expect_err("must fail");

    assert!(error::is_underlying::<clap::Error>(&ret));
    assert_eq!(
        error::downcast_ref::<clap::Error>(&ret)?.kind(),
        ErrorKind::InvalidValue
    );

    Ok(())
}

#[test]
fn test_process_pam_args_tp_ip_allow_value_string() -> Result<()> {
    let argv = [c"--ip-allow".as_ptr(), c"asdf".as_ptr()];

    let ret = process_pam_args(argv.len() as c_int, argv.as_ptr());
    let cli = ret?;

    assert_eq!(cli.ip_allow.len(), 1);
    assert_eq!(cli.ip_allow[0].as_str(), "asdf");
    assert_eq!(cli.mac_allow.len(), 0);
    assert_eq!(cli.port_allow.len(), 0);
    assert_eq!(cli.user_allow.len(), 0);

    Ok(())
}

#[test]
fn test_process_pam_args_tp_ip_allow_value_string_with_equal() -> Result<()> {
    let argv = [c"--ip-allow=asdf".as_ptr()];

    let ret = process_pam_args(argv.len() as c_int, argv.as_ptr());
    let cli = ret?;

    assert_eq!(cli.ip_allow.len(), 1);
    assert_eq!(cli.ip_allow[0].as_str(), "asdf");
    assert_eq!(cli.mac_allow.len(), 0);
    assert_eq!(cli.port_allow.len(), 0);
    assert_eq!(cli.user_allow.len(), 0);

    Ok(())
}

#[test]
fn test_process_pam_args_tp_ip_allow_value_comma_separated_string() -> Result<()> {
    let argv = [c"--ip-allow".as_ptr(), c"asdf,qwer".as_ptr()];

    let ret = process_pam_args(argv.len() as c_int, argv.as_ptr());
    let cli = ret?;
    let ip_allow = cli.ip_allow;

    assert_eq!(ip_allow.len(), 2);
    assert_eq!(ip_allow[0].as_str(), "asdf");
    assert_eq!(ip_allow[1].as_str(), "qwer");
    assert_eq!(cli.mac_allow.len(), 0);
    assert_eq!(cli.port_allow.len(), 0);
    assert_eq!(cli.user_allow.len(), 0);
    assert_eq!(ip_allow.len(), 2);

    Ok(())
}

#[test]
fn test_process_pam_args_tp_ip_allow_multiple_values() -> Result<()> {
    let argv = [
        c"--ip-allow".as_ptr(),
        c"asdf".as_ptr(),
        c"--ip-allow".as_ptr(),
        c"qwer".as_ptr(),
    ];

    let ret = process_pam_args(argv.len() as c_int, argv.as_ptr());
    let cli = ret?;
    let ip_allow = cli.ip_allow;

    assert_eq!(ip_allow.len(), 2);
    assert_eq!(ip_allow[0].as_str(), "asdf");
    assert_eq!(ip_allow[1].as_str(), "qwer");
    assert_eq!(cli.mac_allow.len(), 0);
    assert_eq!(cli.port_allow.len(), 0);
    assert_eq!(cli.user_allow.len(), 0);

    Ok(())
}

#[test]
fn test_process_pam_args_tp_ip_allow_multiple_values_mixed_comma_separated() -> Result<()> {
    let argv = [
        c"--ip-allow".as_ptr(),
        c"asdf,qwer".as_ptr(),
        c"--ip-allow".as_ptr(),
        c"qwer".as_ptr(),
    ];

    let ret = process_pam_args(argv.len() as c_int, argv.as_ptr());
    let cli = ret?;
    let ip_allow = cli.ip_allow;

    assert_eq!(ip_allow.len(), 3);
    assert_eq!(ip_allow[0].as_str(), "asdf");
    assert_eq!(ip_allow[1].as_str(), "qwer");
    assert_eq!(ip_allow[2].as_str(), "qwer");
    assert_eq!(cli.mac_allow.len(), 0);
    assert_eq!(cli.port_allow.len(), 0);
    assert_eq!(cli.user_allow.len(), 0);

    Ok(())
}
