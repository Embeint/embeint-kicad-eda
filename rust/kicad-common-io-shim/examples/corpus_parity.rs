// SPDX-License-Identifier: GPL-3.0-or-later
//! Compare the portable runtime with this revision's newly executed native shim: every public
//! case and every malformed-request control, reply for reply, in import-free WebAssembly.
#![forbid(unsafe_code)]
use kicad_common_io_shim::dispatch;
use serde_json::Value;
const CASES: &str = include_str!("../../../port/cases/common.io.application.ui.p001.jsonl");
const CONTROLS: &str = include_str!("../../../port/oracle/fixtures/common-io-p001-controls.jsonl");
const NATIVE: &str = include_str!(env!("KICAD_COMMON_IO_WASM_REFERENCE"));
fn main() -> Result<(), String> {
    let mut reference = NATIVE.lines();
    let controls = CONTROLS
        .lines()
        .map(|line| -> Result<Vec<String>, String> {
            let control: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
            Ok(vec![
                control["request"].to_string(),
                control["followup"].to_string(),
            ])
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten();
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
