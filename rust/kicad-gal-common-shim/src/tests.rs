// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const CASES: &str = include_str!("../../../port/cases/common.gal.application.ui.p001.jsonl");
const CONTROLS: &str = include_str!("../../../port/oracle/fixtures/common-gal-p001-controls.jsonl");
const CASE_COUNT: usize = 6576;
const CONTROL_COUNT: usize = 212;
/// The `get_cursor` cases: `GetCursor` defers at `Pgm()` (unit `common.generated.ui.p002`).
const DEFERRED_COUNT: usize = 12;

/// Every public case succeeds with the reference process's hosts, except `GetCursor`, which
/// defers at `Pgm()`; no refusal.
#[test]
fn every_public_case_succeeds_or_defers_at_pgm() {
    let mut count = 0;
    let mut deferred = 0;
    for line in CASES.lines() {
        let reply = dispatch(line);
        if reply["error"]["kind"] == "unported" {
            assert_eq!(reply["error"]["upstream"], "Pgm", "{line}\n{reply}");
            assert_eq!(
                reply["error"]["unit"], "common.generated.ui.p002",
                "{line}\n{reply}"
            );
            assert!(line.contains("\"get_cursor\""), "{line}");
            deferred += 1;
        } else {
            assert!(reply.get("result").is_some(), "{line}\n{reply}");
        }
        count += 1;
    }
    assert_eq!(count, CASE_COUNT);
    assert_eq!(deferred, DEFERRED_COUNT);
}

/// Every control is refused with exactly its recorded error.
#[test]
fn every_control_is_refused_as_recorded() {
    let mut count = 0;
    for line in CONTROLS.lines() {
        let control: Value = serde_json::from_str(line).unwrap_or_default();
        let reply = dispatch(&control["request"].to_string());
        assert_eq!(reply["error"], control["error"], "{line}\n{reply}");
        count += 1;
    }
    assert_eq!(count, CONTROL_COUNT);
}

/// The production KiROUND host defers exactly the requests that logged.
#[test]
fn production_log_host_defers_only_logging_requests() {
    let logged = kimath_log::check_hosts(CASES, |line, log| {
        dispatch_with(
            line,
            Options {
                log,
                ..Options::default()
            },
        )
    });
    assert!(logged > 0);
}

/// The production conversion assertion host defers exactly the insertions that asserted.
#[test]
fn production_assert_host_defers_only_asserting_insertions() {
    let deferred = Options {
        assert_host: AssertHost::Deferred,
        ..Options::default()
    };
    let mut asserted = 0;
    for line in CASES.lines() {
        let returning = dispatch(line);
        let calls = returning["result"]["assertions"].as_array().map(Vec::len);
        let production = dispatch_with(line, deferred);
        if calls.unwrap_or(0) == 0 {
            assert_eq!(returning, production, "{line}");
        } else {
            asserted += 1;
            assert_eq!(production["error"]["kind"], "unported", "{line}");
            assert_eq!(production["error"]["upstream"], "wxOnAssert", "{line}");
        }
    }
    assert!(asserted > 0);
}
