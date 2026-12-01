// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const CORPUS: &str = include_str!(
    "../../../port/cases/libs.kimath.src.geometry.shape_line_chain.application.ui.p001.jsonl"
);
const CONTROLS: &str =
    include_str!("../../../port/oracle/fixtures/shape-line-chain-source-p001-controls.jsonl");

#[test]
fn public_cases_succeed_or_defer_to_the_actual_owner() {
    let (mut ok, mut assertions, mut polygonization) = (0, 0, 0);
    for line in CORPUS.lines() {
        let reply = dispatch(line);
        if reply.get("result").is_some() {
            ok += 1;
        } else {
            assert_eq!(reply["error"]["kind"], "unported", "{reply}");
            match reply["error"]["upstream"].as_str() {
                Some("wxOnAssert") => {
                    assert_eq!(reply["error"]["unit"], UNIT);
                    assertions += 1;
                }
                Some("GetArcToSegmentCount(int, int, const EDA_ANGLE&)") => {
                    assert_eq!(
                        reply["error"]["unit"],
                        "libs.kimath.src.geometry.geometry_utils.application.ui.p001"
                    );
                    polygonization += 1;
                }
                _ => assert_eq!(
                    reply["error"]["upstream"], "known callee",
                    "unexpected deferral: {reply}"
                ),
            }
        }
    }
    assert_eq!((ok, assertions, polygonization), (3233, 407, 46));
}

#[test]
fn controls_preserve_refusals_and_deferral_first_order(
) -> core::result::Result<(), serde_json::Error> {
    let (mut count, mut deferred) = (0, 0);
    for line in CONTROLS.lines() {
        let control: Value = serde_json::from_str(line)?;
        let reply = dispatch(&control["request"].to_string());
        let expected = if let Some(owner) = control.get("rust_unported") {
            deferred += 1;
            json!({"kind": "unported", "unit": owner["unit"], "upstream": owner["upstream"]})
        } else {
            control["error"].clone()
        };
        assert_eq!(reply["error"], expected, "{line}");
        assert_eq!(reply["case"], control["request"]["case"]);
        count += 1;
    }
    assert_eq!((count, deferred), (386, 44));
    Ok(())
}

#[test]
fn duplicate_keys_and_invalid_envelopes_are_refused() {
    let reply = dispatch(r#"{"unit":"a","unit":"b","case":"t","input":{}}"#);
    assert_eq!(reply["error"]["message"], "invalid JSON or duplicate key");
    let reply = dispatch(&json!({"unit": UNIT, "case": "t", "input": {}, "extra": 0}).to_string());
    assert_eq!(reply["error"]["kind"], "invalid_request");
}

#[test]
fn logging_hosts_preserve_continuations() {
    assert_eq!(kimath_log::check_hosts(CORPUS, dispatch_with), 0);
}

#[test]
fn allocation_error_is_distinct_from_invalid_input() {
    let error: Error = ShapeError::Allocation.into();
    assert!(matches!(error, Error::Allocation));
}
