// SPDX-License-Identifier: GPL-3.0-or-later
//! Runtime probe against freshly collected native C++ replies, not stored goldens.
//! Each request of every kinng corpus, in `CORPORA` order, runs through the same dispatch as
//! the native shim. Every native reply must be a successful result and the Rust reply must
//! equal it exactly; there are no expected deferrals. The case counts must equal
//! `expected-replies.json`.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use serde_json::Value;
const CORPORA: &[(&str, &str)] = &[
    (
        "libs.kinng.include.application.pure.p001",
        include_str!("../../../port/cases/libs.kinng.include.application.pure.p001.jsonl"),
    ),
    (
        "libs.kinng.src.application.ui.p001",
        include_str!("../../../port/cases/libs.kinng.src.application.ui.p001.jsonl"),
    ),
];
const EXPECTED: &str = include_str!("../expected-replies.json");
// The host must supply output from this revision's live native comparison: the oracle's replies
// to every corpus, concatenated in CORPORA order.
const REFERENCE: &str = include_str!(env!("KICAD_KINNG_WASM_REFERENCE"));
fn main() -> Result<(), String> {
    let expected: Value = serde_json::from_str(EXPECTED).map_err(|e| e.to_string())?;
    let mut reference = REFERENCE.lines();
    for (unit, cases) in CORPORA {
        let counts = &expected[*unit];
        if counts["deferred"] != 0 {
            return Err(format!("{unit}: unexpected deferral specification"));
        }
        let mut count = 0u64;
        for request in cases.lines() {
            let native: Value =
                serde_json::from_str(reference.next().ok_or("missing native reply")?)
                    .map_err(|e| e.to_string())?;
            let sent: Value = serde_json::from_str(request).map_err(|e| e.to_string())?;
            let actual = kicad_kinng_shim::dispatch(request);
            count += 1;
            if native["unit"] != sent["unit"]
                || native["case"] != sent["case"]
                || native.get("result").is_none()
            {
                return Err(format!(
                    "identity mismatch or unsuccessful native reply: {}",
                    sent["case"]
                ));
            }
            if actual != native {
                return Err(format!("wasm mismatch: {}", sent["case"]));
            }
        }
        if Some(count) != counts["cases"].as_u64() || Some(count) != counts["compared"].as_u64() {
            return Err(format!("{unit}: counts differ: {count} cases"));
        }
    }
    if reference.next().is_some() {
        return Err("extra native reply".into());
    }
    Ok(())
}
