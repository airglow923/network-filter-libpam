use std::ffi::{c_char, c_int};

use anyhow::{Result, bail};
use clap::{Parser, error::ErrorKind};

use crate::c_utils;
use crate::config;

#[derive(Parser, Debug)]
#[command(version, about, arg_required_else_help(true))]
pub struct Cli {
    #[clap(long, value_delimiter(','))]
    pub ip_allow: Vec<String>,

    #[clap(long, value_delimiter(','))]
    pub mac_allow: Vec<String>,

    #[clap(long, value_delimiter(','))]
    pub port_allow: Vec<String>,

    #[clap(long, value_delimiter(','))]
    pub user_allow: Vec<String>,

    #[clap(long, value_delimiter(','))]
    pub domain_allow: Vec<String>,
}

fn parse_c_args(argc: c_int, argv: *const *const c_char) -> Vec<String> {
    let len = argc as usize;
    let mut ptr = argv;
    let end = ptr.wrapping_add(len);
    // extra one space for module name
    let mut vec = Vec::with_capacity(len + 1);

    vec.push(config::PAM_MODULE_LIB.to_string());

    while ptr != end {
        unsafe {
            vec.push(c_utils::parse_c_string(*ptr));
        }
        ptr = ptr.wrapping_add(1);
    }

    vec
}

pub fn process_pam_args(argc: c_int, argv: *const *const c_char) -> Result<Cli> {
    if argc == 0 {
        bail!(clap::Error::raw(
            ErrorKind::MissingRequiredArgument,
            "no arguments provided"
        ));
    }

    let args = parse_c_args(argc, argv);
    let cli = Cli::try_parse_from(args)?;

    Ok(cli)
}

#[cfg(test)]
mod tests;
