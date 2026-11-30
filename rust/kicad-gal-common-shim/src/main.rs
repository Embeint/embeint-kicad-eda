// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use kicad_gal_common_shim::{dispatch_with, kimath_log::LogHost, AssertHost, Options};
use std::io::{self, BufRead, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut options = Options::default();
    for arg in std::env::args().skip(1) {
        if let Some(log) = LogHost::from_arg(&arg) {
            options.log = log;
            continue;
        }
        match arg.as_str() {
            // The production wxOnAssert defers; the default returns, as the reference does.
            "--assert-host=deferred" => options.assert_host = AssertHost::Deferred,
            "--assert-host=returning" => options.assert_host = AssertHost::Returning,
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    let mut stdout = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        writeln!(stdout, "{}", dispatch_with(&line?, options))?;
        stdout.flush()?;
    }
    Ok(())
}
