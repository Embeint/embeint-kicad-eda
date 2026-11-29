// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

const CASES: usize = 779;
const CONTROLS: usize = 91;

fn request(input: Value) -> String {
    json!({"unit": UNIT, "case": "t", "input": input}).to_string()
}

/// Every public case succeeds: no header body on these paths defers.
#[test]
fn public_cases_all_succeed() {
    let mut count = 0;
    for line in
        include_str!("../../../port/cases/libs.snap.include.snap.application.pure.p001.jsonl")
            .lines()
    {
        let reply = dispatch(line);
        assert!(reply.get("result").is_some(), "{reply}");
        count += 1;
    }
    assert_eq!(count, CASES);
}

#[test]
fn controls_refuse_exactly_as_recorded() -> Result<(), serde_json::Error> {
    let mut count = 0;
    for line in include_str!("../../../port/oracle/fixtures/snap-headers-controls.jsonl").lines() {
        let control: Value = serde_json::from_str(line)?;
        let reply = dispatch(&control["request"].to_string());
        assert_eq!(reply["error"], control["error"], "{reply}");
        count += 1;
    }
    assert_eq!(count, CONTROLS);
    Ok(())
}

#[test]
fn defaults_are_the_member_initializers() {
    let reply = dispatch(&request(
        json!({"op": "default", "type": "SNAP_REFERENCE_PREFERENCE", "init": "value"}),
    ));
    assert_eq!(
        reply["result"]["value"],
        json!({"kind": 0, "horizontal_feature": -1, "vertical_feature": -1})
    );
    let reply = dispatch(&request(
        json!({"op": "default", "type": "SNAP_RESULT", "init": "default"}),
    ));
    assert_eq!(reply["result"]["value"]["remaining_dof"], json!(2));
    let reply = dispatch(&request(
        json!({"op": "default", "type": "SNAP_RESOLVER", "init": "value"}),
    ));
    assert_eq!(reply["result"]["value"]["deadline_ns"], json!(8_000_000));
    assert_eq!(
        reply["result"]["value"]["ranking_hysteresis"],
        json!("3fc999999999999a")
    );
}

#[test]
fn equality_compares_every_member() {
    let zero =
        json!({"kind": 0, "target": vec![0u8; 16], "feature_index": 0, "solution_branch": 0});
    let mut other = zero.clone();
    other["target"][15] = json!(1);
    let reply = dispatch(&request(
        json!({"op": "stable_id_compare", "a": zero, "b": other}),
    ));
    assert_eq!(reply["result"], json!({"eq": false, "ne": true}));
    let reply = dispatch(&request(
        json!({"op": "stable_id_compare", "a": zero, "b": zero}),
    ));
    assert_eq!(reply["result"], json!({"eq": true, "ne": false}));
}

#[test]
fn default_clock_reads_the_host_once() {
    struct Fixed(Vec<i64>);
    impl SteadyClock for Fixed {
        fn now(&mut self) -> TimePoint {
            self.0.pop().unwrap_or(0)
        }
    }
    // Readings in call order 10, 20, 30: the lambda's reading lies between the direct ones.
    let mut clock = Fixed(vec![30, 20, 10]);
    let reply = dispatch_with(&request(json!({"op": "resolver_clock"})), &mut clock);
    assert_eq!(reply["result"]["steady"], json!(true));
    assert!(clock.0.is_empty());
    // A reading out of order shows the lambda read the host clock, not a constant.
    let mut clock = Fixed(vec![30, 40, 10]);
    let reply = dispatch_with(&request(json!({"op": "resolver_clock"})), &mut clock);
    assert_eq!(reply["result"]["steady"], json!(false));
}

#[test]
fn declared_bodies_defer_to_the_source_unit() {
    use kicad_snap::snap_resolver::make_derived_snap_id;
    use kicad_snap::{SnapError, SOURCE_UNIT};
    let id = SnapStableId::default();
    assert_eq!(
        make_derived_snap_id(SnapIdKind::TANGENT, &id, 0, 0),
        Err(SnapError::Unported {
            upstream: "MakeDerivedSnapId",
            unit: SOURCE_UNIT
        })
    );
    assert!(SnapResolver::default()
        .resolve(&SnapSourceContext::default())
        .is_err());
    assert!(SnapInferenceProvider::default().clear().is_err());
}
