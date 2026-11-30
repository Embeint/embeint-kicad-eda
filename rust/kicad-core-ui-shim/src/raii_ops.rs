// SPDX-License-Identifier: GPL-3.0-or-later
//! The `raii.h` requests, over a scripted `wxWindow` host that records every call.

use kicad_core::raii::{Nuller, WindowDisabler, WindowThawer, WxWindow};
use kicad_core::ui_header::{UiHeaderError, UiResult};
use serde_json::{json, Value};

use crate::{check_keys, field, read_array, read_bool, read_u64, undefined, Error, Res};

/// The recording window: `IsFrozen()` replies come from the request.
struct Window {
    calls: Vec<&'static str>,
    frozen: Vec<bool>,
    next: usize,
    /// A harness error raised inside a host call (a missing reply).
    harness: Option<&'static str>,
}

const HARNESS: UiHeaderError = UiHeaderError::Undefined {
    upstream: "harness",
    reason: "harness",
};

impl WxWindow for Window {
    fn is_frozen(&mut self) -> UiResult<bool> {
        self.calls.push("IsFrozen");
        let Some(&reply) = self.frozen.get(self.next) else {
            self.harness = Some("missing IsFrozen reply");
            return Err(HARNESS);
        };
        self.next += 1;
        Ok(reply)
    }

    fn thaw(&mut self) -> UiResult<()> {
        self.calls.push("Thaw");
        Ok(())
    }

    fn freeze(&mut self) -> UiResult<()> {
        self.calls.push("Freeze");
        Ok(())
    }

    fn disable(&mut self) -> UiResult<()> {
        self.calls.push("Disable");
        Ok(())
    }

    fn enable(&mut self) -> UiResult<()> {
        self.calls.push("Enable");
        Ok(())
    }

    fn raise(&mut self) -> UiResult<()> {
        self.calls.push("Raise");
        Ok(())
    }
}

impl Window {
    fn new(frozen: Vec<bool>) -> Self {
        Self {
            calls: Vec::new(),
            frozen,
            next: 0,
            harness: None,
        }
    }
}

pub(crate) fn nuller(input: &Value) -> Res<Value> {
    check_keys(input, &["op", "ptr"])?;
    let value = read_u64(field(input, "ptr")?, "ptr")?;
    let mut pointer = (value != 0).then_some(value);
    let inside;
    {
        let guard = Nuller::new(&mut pointer);
        inside = guard.get().unwrap_or(0);
    }
    Ok(json!({"inside": inside, "after": pointer.unwrap_or(0)}))
}

pub(crate) fn window_thawer(input: &Value) -> Res<Value> {
    check_keys(input, &["op", "window"])?;
    let window = field(input, "window")?;
    if window.is_null() {
        return undefined("dereferencing a null wxWindow");
    }
    check_keys(window, &["frozen"])?;
    let frozen = read_array(window, "frozen", 1024)?
        .iter()
        .map(|reply| reply.as_bool().ok_or("expected boolean: frozen"))
        .collect::<Result<Vec<_>, _>>()?;
    let mut recorder = Window::new(frozen);
    let count = {
        let thawer = match WindowThawer::new(Some(&mut recorder)) {
            Ok(thawer) => thawer,
            Err(error) => return Err(harness_or(&recorder, error)),
        };
        let count = thawer.freeze_count();
        // CheckUsed() runs while the thawer is alive; its destructor runs either way.
        thawer.destroy()?;
        count
    };
    if recorder.next != recorder.frozen.len() {
        return Err("unused IsFrozen reply".into());
    }
    Ok(json!({"calls": recorder.calls, "freeze_count": count}))
}

fn harness_or(window: &Window, error: UiHeaderError) -> Error {
    match window.harness {
        Some(message) => Error::Invalid(message.into()),
        None => error.into(),
    }
}

pub(crate) fn window_disabler(input: &Value) -> Res<Value> {
    check_keys(input, &["op", "window", "steps"])?;
    let has_window = read_bool(input, "window")?;
    let steps = read_array(input, "steps", 64)?
        .iter()
        .map(|step| match step.as_str() {
            Some(name @ ("suspend" | "resume")) => Ok(name),
            _ => Err(Error::from("invalid steps")),
        })
        .collect::<Res<Vec<_>>>()?;
    let mut recorder = Window::new(Vec::new());
    {
        let mut disabler = WindowDisabler::new(has_window.then_some(&mut recorder))?;
        for step in steps {
            if step == "suspend" {
                disabler.suspend_for_true_modal()?;
            } else {
                disabler.resume_after_true_modal()?;
            }
        }
        disabler.destroy()?;
    }
    Ok(json!({"calls": recorder.calls}))
}
