// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use std::io::{self, BufRead, Write};
fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        writeln!(out, "{}", kicad_gerber_values_shim::dispatch(&line?))?;
        out.flush()?;
    }
    Ok(())
}
