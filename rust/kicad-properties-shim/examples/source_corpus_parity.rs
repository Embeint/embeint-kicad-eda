// SPDX-License-Identifier: GPL-3.0-or-later
//! Compare the portable runtime with this revision's newly executed native shim: every public
//! case and every undefined-domain control, then every bootstrap case and control (the
//! constructor state compared against the properties bootstrap executable), reply for reply, in
//! import-free WebAssembly.
#![forbid(unsafe_code)]
use kicad_properties_shim::dispatch;
use serde_json::Value;
const CASES: &str = include_str!("../../../port/cases/common.properties.application.ui.p002.jsonl");
const CONTROLS: &str =
    include_str!("../../../port/oracle/fixtures/properties-source-p002-controls.jsonl");
const BOOTSTRAP: &str =
    include_str!("../../../port/oracle/fixtures/properties-p002-bootstrap.jsonl");
const BOOTSTRAP_CONTROLS: &str =
    include_str!("../../../port/oracle/fixtures/properties-p002-bootstrap-controls.jsonl");
const NATIVE: &str = include_str!(env!("KICAD_PROPERTIES_SOURCE_WASM_REFERENCE"));
fn main() -> Result<(), String> {
    let mut reference = NATIVE.lines();
    let requests = |controls: &str| {
        controls
            .lines()
            .map(|line| -> Result<String, String> {
                let control: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
                Ok(control["request"].to_string())
            })
            .collect::<Result<Vec<_>, _>>()
    };
    let followup: Value = serde_json::from_str(CASES.lines().next().ok_or("missing source case")?)
        .map_err(|e| e.to_string())?;
    let mut controls = Vec::new();
    for request in requests(CONTROLS)? {
        let control: Value = serde_json::from_str(&request).map_err(|e| e.to_string())?;
        let mut resumed = followup.clone();
        resumed["case"] = format!(
            "{}-followup",
            control["case"].as_str().ok_or("missing case")?
        )
        .into();
        controls.push(request);
        controls.push(resumed.to_string());
    }
    let bootstrap_controls = requests(BOOTSTRAP_CONTROLS)?;
    for request in CASES
        .lines()
        .map(str::to_string)
        .chain(controls)
        .chain(BOOTSTRAP.lines().map(str::to_string))
        .chain(bootstrap_controls)
    {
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
