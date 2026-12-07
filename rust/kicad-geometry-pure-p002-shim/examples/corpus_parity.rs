// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
use kicad_geometry_pure_p002_shim::dispatch;
use serde_json::Value;
const CASES: &str =
    include_str!("../../../port/cases/libs.kimath.include.geometry.application.pure.p002.jsonl");
const REQUESTS: &str = include_str!(env!("KICAD_GEOMETRY_PURE_P002_WASM_REQUESTS"));
const REPLIES: &str = include_str!(env!("KICAD_GEOMETRY_PURE_P002_WASM_REPLIES"));
fn main() -> Result<(), String> {
    let q = REQUESTS.lines().collect::<Vec<_>>();
    let r = REPLIES.lines().collect::<Vec<_>>();
    if q.len() != r.len() || q.len() < CASES.lines().count() {
        return Err("replay length mismatch".into());
    }
    for (actual, public) in q.iter().zip(CASES.lines()) {
        let actual: Value = serde_json::from_str(actual).map_err(|e| e.to_string())?;
        let public: Value = serde_json::from_str(public).map_err(|e| e.to_string())?;
        if actual != public {
            return Err("public corpus prefix mismatch".into());
        }
    }
    for (request, reply) in q.iter().zip(r) {
        let expected: Value = serde_json::from_str(reply).map_err(|e| e.to_string())?;
        let actual = dispatch(request);
        if actual != expected {
            return Err(format!("wasm replay mismatch: {}", actual["case"]));
        }
    }
    Ok(())
}
