// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
#[test]
fn production_constructors_are_source_deferrals() {
    for class in ["TOOL_MANAGER", "TOOLS_HOLDER", "TOOL_MENU", "ZOOM_MENU"] {
        let v = dispatch(
            &json!({"unit":UNIT,"case":"c","input":{"op":"construct","class":class}}).to_string(),
        );
        assert_eq!(v["error"]["kind"], "unported");
        assert_eq!(v["error"]["unit"], SOURCE_UNIT);
    }
}
#[test]
fn all_public_and_diagnostic_programs_run_without_unexpected_errors() {
    for (source, diagnostic) in [
        (
            include_str!("../../../port/cases/include.tool.application.ui.p005.jsonl"),
            false,
        ),
        (include_str!("../diagnostics.jsonl"), true),
    ] {
        for line in source.lines() {
            let result = dispatch(line);
            assert!(
                result.get("result").is_some() || result["error"]["kind"] == "unported",
                "{result}"
            );
            if diagnostic {
                assert_eq!(
                    result["result"]["qualification"],
                    "diagnostic dependency seam"
                );
            }
        }
    }
}
#[test]
fn controls_refuse_and_each_process_can_continue() {
    for line in include_str!("../../../port/oracle/fixtures/tool-framework-controls.jsonl").lines()
    {
        let c: Value = serde_json::from_str(line).unwrap_or(Value::Null);
        let result = dispatch(&c["request"].to_string());
        assert_eq!(result["error"], c["error"]);
    }
    production_constructors_are_source_deferrals();
}

fn diagnostic_call(parameter: &str, failure: &str) -> Value {
    let mut c = json!({"call":"run_action","parameter":parameter,"value":31,"commit":9,
        "answer":false,"fail":false,"copy_fail":false,"move_fail":false,"alloc_fail":false});
    if !failure.is_empty() {
        c[failure] = json!(true);
    }
    dispatch(
        &json!({"unit":UNIT,"case":"lifecycle","input":{"op":"actions_probe","calls":[c]}})
            .to_string(),
    )
}
#[test]
fn value_cast_and_reference_cast_preserve_different_lifetimes() {
    assert_eq!(
        diagnostic_call("probe", "")["result"]["events"],
        json!([
            ["construct", 31],
            ["copy", 31],
            ["move", 31],
            ["destroy", -1],
            [
                "dispatch",
                ["action", 7],
                true,
                "N9tool_p0055PROBEE",
                31,
                0,
                false
            ],
            ["destroy", 31],
            ["destroy", 31]
        ])
    );
    assert_eq!(
        diagnostic_call("reference", "")["result"]["events"],
        json!([
            ["construct", 31],
            ["copy", 31],
            [
                "dispatch",
                ["action", 7],
                true,
                "N9tool_p0055PROBEE",
                31,
                0,
                false
            ],
            ["destroy", 31],
            ["destroy", 31]
        ])
    );
}
#[test]
fn failed_cast_or_allocation_cleans_only_constructed_objects() {
    assert_eq!(
        diagnostic_call("probe", "copy_fail")["result"]["events"],
        json!([["construct", 31], ["copy", 31], ["destroy", 31]])
    );
    assert_eq!(
        diagnostic_call("probe", "alloc_fail")["result"]["events"],
        json!([
            ["construct", 31],
            ["copy", 31],
            ["destroy", 31],
            ["destroy", 31]
        ])
    );
    assert_eq!(
        diagnostic_call("reference", "alloc_fail")["result"]["events"],
        json!([["construct", 31], ["destroy", 31]])
    );
}

#[test]
fn forwarding_keeps_complete_typed_host_failures() -> tool::Result<()> {
    struct Host;
    impl ManagerHost for Host {
        fn do_run_action(
            &mut self,
            _: Target<'_>,
            _: bool,
            _: &dyn Parameter,
            _: Pointer,
            _: bool,
        ) -> tool::Result<bool> {
            Err(Error::Thrown(Thrown {
                kind: "host-type",
                what: "detailed host context".into(),
            }))
        }
    }
    let manager = ToolManager::from_state_fixture(empty_state())?;
    assert_eq!(
        manager.run_action_parameter(
            &mut Host,
            &mut (),
            Pointer(1),
            ValueArgument::<Number>(Number(2))
        ),
        Err(Error::Thrown(Thrown {
            kind: "host-type",
            what: "detailed host context".into()
        }))
    );
    Ok(())
}

#[test]
fn named_reference_falls_back_through_action_conversion() -> Result<(), Box<dyn std::error::Error>>
{
    let original = include_str!("../diagnostics.jsonl")
        .lines()
        .find(|line| line.contains("control-name-reference"))
        .ok_or("missing preserved input")?;
    assert_eq!(
        dispatch(original)["result"]["events"],
        json!([
            ["construct", 31],
            ["construct_action", "fixture.action", 1, 0, "", "", "", 0, 0],
            ["copy", 31],
            [
                "dispatch",
                ["action", 7],
                true,
                "N9tool_p0055PROBEE",
                31,
                0,
                false
            ],
            ["destroy", 31],
            ["destroy_action"],
            ["destroy", 31]
        ])
    );
    Ok(())
}
