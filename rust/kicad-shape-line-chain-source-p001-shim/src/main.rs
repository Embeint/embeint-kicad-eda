// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use kicad_shape_line_chain_source_p001_shim::{dispatch_with, kimath_log::LogHost};
use std::io::{self, BufRead, Write};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The util.cpp logging host: recording (default, as the reference process) or deferred.
    let mut host = LogHost::default();
    for arg in std::env::args().skip(1) {
        host = LogHost::from_arg(&arg).ok_or_else(|| format!("unknown argument {arg}"))?;
    }
    let mut stdout = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        writeln!(stdout, "{}", dispatch_with(&line?, host))?;
        stdout.flush()?;
    }
    Ok(())
}
