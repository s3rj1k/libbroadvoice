//! gen_headers - write the C headers from the Rust library, on stdout
//!
//!   gen_headers umbrella HOST     broadvoice.h, for the target triple HOST
//!   gen_headers public            broadvoice/broadvoice.h, the public API
//!   gen_headers private           broadvoice/private/broadvoice.h
//!   gen_headers bounds            broadvoice/bounds.h
//!   gen_headers version DATE TIME broadvoice/version.h (UTC YYYYMMDD HHMMSS)
//!   gen_headers check             a C file of _Static_asserts: the headers'
//!                                 struct layouts and macros against Rust's
//!   gen_headers functions         the functions the public header declares
//!
//! See src/cheader/mod.rs.

use broadvoice::cheader;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = match args.as_slice() {
        ["umbrella", host] => cheader::umbrella(host),
        ["public"] => cheader::public(),
        ["private"] => cheader::private(),
        ["bounds"] => cheader::bounds(),
        ["version", date, time] => cheader::version(date, time),
        ["check"] => cheader::check(),
        ["functions"] => cheader::function_names()
            .iter()
            .map(|f| format!("{f}\n"))
            .collect(),
        _ => {
            eprintln!(
                "usage: gen_headers umbrella HOST | public | private | bounds | version DATE TIME | check | functions"
            );
            return ExitCode::from(2);
        }
    };
    print!("{out}");
    ExitCode::SUCCESS
}
