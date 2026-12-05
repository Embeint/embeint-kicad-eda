// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use kicad_tool_framework_shim::dispatch;
use serde_json::Value;
const CASES: &str = include_str!("../../../port/cases/include.tool.application.ui.p005.jsonl");
const PROBES: &str = include_str!("../diagnostics.jsonl");
const CONTROLS: &str = include_str!("../../../port/oracle/fixtures/tool-framework-controls.jsonl");
const NATIVE: &str = include_str!(env!("KICAD_TOOL_FRAMEWORK_WASM_REFERENCE"));
fn main() -> Result<(), String> {
    let mut reference = NATIVE.lines();
    let followup = CASES
        .lines()
        .next()
        .ok_or("missing successful continuation")?;
    let mut controls = Vec::new();
    for line in CONTROLS.lines() {
        let v: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        controls.push(v["request"].to_string());
        controls.push(followup.to_owned());
    }
    for request in CASES
        .lines()
        .chain(PROBES.lines())
        .map(str::to_owned)
        .chain(controls)
    {
        let expected: Value = serde_json::from_str(reference.next().ok_or("missing native reply")?)
            .map_err(|e| e.to_string())?;
        if dispatch(&request) != expected {
            return Err(format!(
                "native/wasm mismatch: {}",
                dispatch(&request)["case"]
            ));
        }
    }
    if reference.next().is_some() {
        return Err("extra native reply".into());
    }
    Ok(())
}
