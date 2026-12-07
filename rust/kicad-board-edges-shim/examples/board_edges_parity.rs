// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use kicad_board_edges_shim::dispatch;
use serde_json::Value;
const CASES: &str =
    include_str!("../../../port/cases/pcbnew.zone_manager.application.thin.replacement.p001.jsonl");
const CONTROLS: &str = include_str!(env!("KICAD_BOARD_EDGES_CONTROLS"));
const NATIVE: &str = include_str!(env!("KICAD_BOARD_EDGES_WASM_REFERENCE"));
fn main() -> Result<(), String> {
    let mut reference = NATIVE.lines();
    for request in CASES.lines().chain(CONTROLS.lines()) {
        let expected: Value = serde_json::from_str(reference.next().ok_or("missing native reply")?)
            .map_err(|e| e.to_string())?;
        let actual = dispatch(request);
        if actual != expected {
            return Err(format!("native/wasm mismatch: {}", actual["case"]));
        }
    }
    if reference.next().is_some() {
        return Err("extra native reply".into());
    }
    Ok(())
}
