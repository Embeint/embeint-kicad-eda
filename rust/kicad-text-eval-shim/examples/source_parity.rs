// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
const REQUESTS: &str = include_str!(env!("KICAD_TEXT_EVAL_REQUESTS"));
const REFERENCE: &str = include_str!(env!("KICAD_TEXT_EVAL_REFERENCE"));
fn main() -> Result<(), String> {
    let mut expected = REFERENCE.lines();
    for request in REQUESTS.lines() {
        let expected: serde_json::Value =
            serde_json::from_str(expected.next().ok_or("missing reference")?)
                .map_err(|e| e.to_string())?;
        let actual = kicad_text_eval_shim::dispatch(request);
        if actual != expected {
            return Err(format!("text evaluation wasm mismatch: {}", actual["case"]));
        }
    }
    if expected.next().is_some() {
        return Err("extra reference".into());
    }
    Ok(())
}
