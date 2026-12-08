// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use std::io::{self, BufRead, Write};
fn main() -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        writeln!(stdout, "{}", kicad_string_utils_shim::dispatch(&line?))?;
        stdout.flush()?;
    }
    Ok(())
}
