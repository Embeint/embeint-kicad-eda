// SPDX-License-Identifier: GPL-3.0-or-later
//! Compare the portable runtime with this revision's newly executed native shim: every public
//! case and every undefined-domain control, reply for reply, in import-free WebAssembly.
#![forbid(unsafe_code)]
use kicad_vector_utils_shim::dispatch;
use serde_json::Value;
const CASES: &str = include_str!(
    "../../../port/cases/libs.kimath.src.geometry.vector_utils.application.pure.p001.jsonl"
);
const CONTROLS: &str = include_str!("../../../port/oracle/fixtures/vector-utils-controls.jsonl");
const NATIVE: &str = include_str!(env!("KICAD_VECTOR_UTILS_WASM_REFERENCE"));
fn main() -> Result<(), String> {
    let mut reference = NATIVE.lines();
    let mut controls = Vec::new();
    for line in CONTROLS.lines() {
        let c: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        controls.push(c["request"].to_string());
        let case = c["request"]["case"]
            .as_str()
            .ok_or("control case missing")?;
        controls.push(serde_json::json!({"unit":kicad_vector_utils_shim::UNIT,"case":format!("{case}-followup"),"input":{"op":"round_grid","point":[3,-3],"grid":2}}).to_string());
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
