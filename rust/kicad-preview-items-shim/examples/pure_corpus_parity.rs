// SPDX-License-Identifier: GPL-3.0-or-later
//! Import-free replay of new pure cases, accepted UI cases, both controls, and every
//! successful control continuation, in exactly check_pure_replay.py's order.
#![forbid(unsafe_code)]
use kicad_preview_items_shim::dispatch;
use serde_json::Value;
const CASES: &str =
    include_str!("../../../port/cases/include.preview_items.application.pure.p001.jsonl");
const CALLERS: &str =
    include_str!("../../../port/cases/include.preview_items.application.ui.p001.jsonl");
const CONTROLS: &str =
    include_str!("../../../port/oracle/fixtures/preview-items-pure-controls.jsonl");
const UI_CONTROLS: &str =
    include_str!("../../../port/oracle/fixtures/preview-items-controls.jsonl");
const NATIVE: &str = include_str!(env!("KICAD_PREVIEW_ITEMS_PURE_WASM_REFERENCE"));
fn main() -> Result<(), String> {
    let cases = CASES
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    let mut requests = cases.clone();
    for line in CALLERS.lines() {
        requests.push(serde_json::from_str(line).map_err(|e| e.to_string())?);
    }
    let controls = CONTROLS
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    for line in CONTROLS.lines().chain(UI_CONTROLS.lines()) {
        let c: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        requests.push(c["request"].clone());
    }
    for c in &controls {
        let continuation = cases
            .iter()
            .find(|r| r["case"] == c["continuation"])
            .ok_or("missing continuation")?;
        requests.push(continuation.clone());
    }
    let mut reference = NATIVE.lines();
    for request in requests {
        let expected: Value = serde_json::from_str(reference.next().ok_or("missing native reply")?)
            .map_err(|e| e.to_string())?;
        let actual = dispatch(&request.to_string());
        if actual != expected {
            return Err(format!("native/wasm mismatch: {}", actual["case"]));
        }
    }
    if reference.next().is_some() {
        return Err("extra native reply".into());
    }
    Ok(())
}
