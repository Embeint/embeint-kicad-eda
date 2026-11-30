// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use kicad_core::profile::TimePoint;
use kicad_core::throttle::SteadyClock;
use kicad_snap_shim::dispatch_with;
use std::io::{self, BufRead, Write};
use std::time::Instant;

/// The native host's monotonic clock: nanoseconds since the adapter started, saturating.
struct MonotonicClock(Instant);
impl SteadyClock for MonotonicClock {
    fn now(&mut self) -> TimePoint {
        TimePoint::try_from(self.0.elapsed().as_nanos()).unwrap_or(TimePoint::MAX)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut clock = MonotonicClock(Instant::now());
    let mut stdout = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        writeln!(stdout, "{}", dispatch_with(&line?, &mut clock))?;
        stdout.flush()?;
    }
    Ok(())
}
