// SPDX-License-Identifier: GPL-3.0-or-later
//! The wx host of util.cpp's logging in the shims of its callers, mirroring the oracle's
//! `port/oracle/kimath_log.h`. Each caller shim includes this file with `#[path]`.
//!
//! [`LogHost::Recording`] (the default) supplies a [`RecordingLog`]: every `wxOnAssert` and log
//! record call returns, as wx does in the reference process, and a successful reply whose
//! request made such calls gains `"kimath_log"`, the calls in order, exactly as the oracle
//! reports them. [`LogHost::Deferred`] supplies the production [`PINNED_LOG`], which defers at
//! the first wx call (`--kimath-log=deferred`).
#![allow(dead_code)]

use kicad_math::math_util::{KimathLog, LogEvent, RecordingLog, PINNED_LOG};
use serde_json::{json, Value};

/// Which wx host the shim supplies to util.cpp's logging.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LogHost {
    /// Record each call and return, as the reference process does.
    #[default]
    Recording,
    /// The production host: a typed deferral at the first wx call.
    Deferred,
}

impl LogHost {
    /// The host a process argument selects: `--kimath-log=recording` or `--kimath-log=deferred`.
    pub fn from_arg(arg: &str) -> Option<Self> {
        match arg {
            "--kimath-log=recording" => Some(Self::Recording),
            "--kimath-log=deferred" => Some(Self::Deferred),
            _ => None,
        }
    }
}

/// The recorded calls, as the oracle reports them (keys in the oracle's sorted order, so a
/// reply can be byte-identical to the oracle's).
pub fn events_json(events: &[LogEvent]) -> Value {
    Value::Array(
        events
            .iter()
            .map(|event| match event {
                LogEvent::Assert(call) => json!({"call": "wxOnAssert",
                    "condition": call.condition, "function": call.function, "line": call.line,
                    "message": call.message}),
                LogEvent::Log(call) => json!({"call": "wxLog", "component": call.component,
                    "function": call.function, "level": call.level, "line": call.line,
                    "message": call.message}),
            })
            .collect(),
    )
}

/// Test support: replays `corpus` with both hosts. Every reply the recording host gives
/// without `"kimath_log"` must be the same with the production host, and every reply with it
/// must instead defer at this unit's `wxOnAssert` (the first wx call). Returns the number of
/// requests that logged.
#[cfg(test)]
pub fn check_hosts(corpus: &str, dispatch: impl Fn(&str, LogHost) -> Value) -> usize {
    let mut logged = 0;
    for line in corpus.lines() {
        let recording = dispatch(line, LogHost::Recording);
        let deferred = dispatch(line, LogHost::Deferred);
        let calls = recording.get("result").and_then(|r| r.get("kimath_log"));
        if calls.is_none() {
            assert_eq!(recording, deferred, "{line}");
            continue;
        }
        logged += 1;
        assert!(
            calls
                .and_then(Value::as_array)
                .is_some_and(|c| !c.is_empty()),
            "{recording}"
        );
        assert_eq!(
            deferred.get("error"),
            Some(&json!({"kind": "unported", "upstream": "wxOnAssert",
                         "unit": "libs.kimath.src.math.util.application.ui.p001"})),
            "{line}"
        );
    }
    logged
}

/// Runs one request with the selected host. With [`LogHost::Recording`], when any call was
/// recorded a successful object reply gains `"kimath_log"` and any other reply becomes
/// `{"value": reply, "kimath_log": calls}`; a refusal discards them, as the oracle does.
pub fn with_log<E: From<String>>(
    host: LogHost,
    run: impl FnOnce(&dyn KimathLog) -> Result<Value, E>,
) -> Result<Value, E> {
    match host {
        LogHost::Deferred => run(&PINNED_LOG),
        LogHost::Recording => {
            let log = RecordingLog::default();
            let mut result = run(&log)?;
            let events = log.events();
            if !events.is_empty() {
                // An object reply gains the key; any other reply becomes {"value", "kimath_log"}.
                if !result.is_object() {
                    result = json!({ "value": result });
                }
                let object = result
                    .as_object_mut()
                    .filter(|object| !object.contains_key("kimath_log"))
                    .ok_or_else(|| E::from("reply already has kimath_log".to_string()))?;
                object.insert("kimath_log".into(), events_json(&events));
            }
            Ok(result)
        }
    }
}
