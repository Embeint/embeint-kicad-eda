// SPDX-License-Identifier: GPL-3.0-or-later
//! Compare the portable runtime with this revision's newly executed native shim: every public
//! case and every undefined-domain control, reply for reply, in import-free WebAssembly.
#![forbid(unsafe_code)]
use kicad_direction45_shim::dispatch;
use serde_json::Value;
const CASES: &str = include_str!(
    "../../../port/cases/libs.kimath.src.geometry.direction_45.application.ui.p001.jsonl"
);
const CONTROLS: &str = include_str!("../../../port/oracle/fixtures/direction45-controls.jsonl");
const NATIVE: &str = include_str!(env!("KICAD_DIRECTION45_WASM_REFERENCE"));
fn main() -> Result<(), String> {
    let mut reference = NATIVE.lines();
    let mut controls = Vec::new();
    for line in CONTROLS.lines() {
        let c: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        controls.push(c["request"].to_string());
        let name = c["request"]["case"].as_str().ok_or("missing case")?;
        controls.push(serde_json::json!({"unit":kicad_direction45_shim::UNIT,"case":format!("{name}-followup"),"input":{"p0":[0,0],"p1":[10,0]}}).to_string());
    }
    for request in CASES.lines().map(str::to_string).chain(controls) {
        let expected: Value = serde_json::from_str(reference.next().ok_or("missing native reply")?)
            .map_err(|e| e.to_string())?;
        let actual = dispatch(&request);
        if actual != expected {
            return Err(format!("native/wasm mismatch: {}", actual["case"]));
        }
    }
    if reference.next().is_some() {
        return Err("extra native reply".into());
    }
    Ok(())
}
