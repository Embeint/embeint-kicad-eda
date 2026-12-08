// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
const REQUESTS: &str = include_str!(env!("KICAD_MATERIALS_PALETTES_REQUESTS"));
const REFERENCE: &str = include_str!(env!("KICAD_MATERIALS_PALETTES_WASM_REFERENCE"));
fn main() -> Result<(), String> {
    let mut reference = REFERENCE.lines();
    for request in REQUESTS.lines() {
        let expected: serde_json::Value =
            serde_json::from_str(reference.next().ok_or("missing native reply")?)
                .map_err(|e| e.to_string())?;
        let actual = kicad_materials_palettes_shim::dispatch(request);
        if actual != expected {
            return Err(format!("native/wasm mismatch: {actual}"));
        }
    }
    if reference.next().is_some() {
        return Err("extra native reply".into());
    }
    Ok(())
}
