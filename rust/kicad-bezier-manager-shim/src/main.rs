// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use std::io::{self, BufRead, Write};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut output = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        writeln!(output, "{}", kicad_bezier_manager_shim::dispatch(&line?))?;
        output.flush()?;
    }
    Ok(())
}
