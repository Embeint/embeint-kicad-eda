// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
//! Production comparisons and explicit state fixtures live in the public corpus.
//! `*_probe` operations are diagnostic dependency seams in a SEPARATE corpus: they
//! do not qualify native constructors, pumps, queues or unavailable source bodies.
use kicad_include_pure::ki_any::{AnyType, Thrown, TypeInfo};
use kicad_map_helpers::wx_string::WxString;
use kicad_math::vector::Vector2D;
use kicad_tool_framework::{
    self as tool, holder::*, manager::*, menu::*, parameter::*, Error, Pointer, SOURCE_UNIT, UNIT,
};
use serde_json::{json, Value};
use std::{cell::RefCell, rc::Rc};
type Res<T> = Result<T, String>;
type Log = Rc<RefCell<Vec<Value>>>;
fn keys(v: &Value, names: &[&str]) -> Res<()> {
    let o = v.as_object().ok_or("expected object")?;
    if o.len() != names.len() || names.iter().any(|n| !o.contains_key(*n)) {
        return Err("unexpected or missing field".into());
    }
    Ok(())
}
fn text<'a>(v: &'a Value, name: &str) -> Res<&'a str> {
    v[name]
        .as_str()
        .filter(|s| s.len() <= 128)
        .ok_or_else(|| format!("expected string: {name}"))
}
fn int(v: &Value, name: &str) -> Res<i32> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or_else(|| format!("integer out of range: {name}"))
}
fn pointer(v: &Value) -> Res<Pointer> {
    let n = int(v, "pointer")?;
    if !(0..=64).contains(&n) {
        return Err("integer out of range: pointer".into());
    }
    Ok(Pointer(n as u64))
}
fn boolean(v: &Value) -> Res<bool> {
    v.as_bool().ok_or_else(|| "expected bool".into())
}
fn list(v: &Value) -> Res<&Vec<Value>> {
    v.as_array()
        .filter(|v| v.len() <= 64)
        .ok_or_else(|| "expected bounded array".into())
}
fn bits(v: &Value) -> Res<u64> {
    let s = v
        .as_str()
        .filter(|s| s.len() == 16)
        .ok_or("expected binary64 bits")?;
    u64::from_str_radix(s, 16).map_err(|_| "expected binary64 bits".into())
}
fn strings(v: &Value) -> Res<Vec<String>> {
    list(v)?
        .iter()
        .map(|s| {
            s.as_str()
                .filter(|s| s.len() <= 128)
                .map(str::to_owned)
                .ok_or_else(|| "expected string".into())
        })
        .collect()
}
fn error(e: Error) -> Value {
    match e {
        Error::Unported { upstream, unit } => {
            json!({"kind":"unported","upstream":upstream,"unit":unit})
        }
        Error::InvalidState(m) => {
            json!({"kind":"invalid_input","message":format!("invalid fixture: {m}")})
        }
        Error::Undefined(m) => json!({"kind":"invalid_input","message":format!("undefined: {m}")}),
        Error::IllFormed(m) => json!({"kind":"invalid_input","message":format!("ill-formed: {m}")}),
        Error::Resource(m) => json!({"kind":"resource","message":m}),
        Error::Thrown(m) => json!({"kind":"thrown","message":m.what}),
        Error::Terminate => json!({"kind":"terminate"}),
    }
}
fn host_error(kind: &'static str) -> Error {
    Error::Thrown(Thrown {
        kind,
        what: kind.into(),
    })
}
fn outcome<T: Into<Value>>(result: tool::Result<T>) -> Value {
    match result {
        Ok(v) => json!({"value":v.into()}),
        Err(e) => json!({"error":error(e)}),
    }
}
fn state(v: &Value) -> Res<ManagerState> {
    keys(
        v,
        &[
            "order",
            "registered",
            "id_index",
            "types",
            "active",
            "environment",
            "cursor",
            "menu_active",
            "warp",
        ],
    )?;
    let environment = list(&v["environment"])?;
    let cursor = list(&v["cursor"])?;
    if environment.len() != 6 || cursor.len() != 2 {
        return Err("wrong fixture tuple length".into());
    }
    let types = list(&v["types"])?
        .iter()
        .map(|v| {
            let a = list(v)?;
            if a.len() != 2 {
                return Err("wrong fixture tuple length".into());
            }
            let name = int(&a[0], "type key")?;
            if !(1..=3).contains(&name) {
                return Err("integer out of range: type key".into());
            }
            let tool = pointer(&a[1])?;
            Ok(TypeEntry {
                name: TypeNamePointer(name as u64),
                tool,
                cast_tool: if name == 2 && tool.0 != 0 {
                    Pointer(tool.0 + 64)
                } else {
                    tool
                },
                downcast_valid: tool.0 == 0
                    || (name == 1 && tool.0 % 2 == 1)
                    || (name == 2 && tool.0 % 2 == 0),
            })
        })
        .collect::<Res<Vec<_>>>()?;
    Ok(ManagerState {
        tool_order: list(&v["order"])?.iter().map(pointer).collect::<Res<_>>()?,
        registered: list(&v["registered"])?
            .iter()
            .map(pointer)
            .collect::<Res<_>>()?,
        id_index: list(&v["id_index"])?
            .iter()
            .map(|v| {
                let a = list(v)?;
                if a.len() != 2 {
                    return Err("wrong fixture tuple length".into());
                }
                Ok((int(&a[0], "id")?, pointer(&a[1])?))
            })
            .collect::<Res<_>>()?,
        type_index: types,
        active_tools: list(&v["active"])?
            .iter()
            .map(|v| int(v, "id"))
            .collect::<Res<_>>()?,
        action_manager: pointer(&environment[0])?,
        model: pointer(&environment[1])?,
        view: pointer(&environment[2])?,
        view_controls: pointer(&environment[3])?,
        holder: pointer(&environment[4])?,
        settings: pointer(&environment[5])?,
        menu_cursor: Vector2D::new(
            f64::from_bits(bits(&cursor[0])?),
            f64::from_bits(bits(&cursor[1])?),
        ),
        menu_active: boolean(&v["menu_active"])?,
        warp_after_menu: boolean(&v["warp"])?,
    })
}
fn empty_state() -> ManagerState {
    ManagerState {
        tool_order: vec![],
        registered: vec![],
        id_index: vec![],
        type_index: vec![],
        active_tools: vec![],
        action_manager: Pointer(0),
        model: Pointer(0),
        view: Pointer(0),
        view_controls: Pointer(0),
        holder: Pointer(0),
        settings: Pointer(0),
        menu_cursor: Vector2D::new(0., 0.),
        menu_active: false,
        warp_after_menu: true,
    }
}
fn environment(m: &ToolManager) -> Value {
    json!([
        m.get_action_manager().0,
        m.get_model().0,
        m.get_view().0,
        m.get_view_controls().0,
        m.get_tool_holder().0,
        m.get_settings().0
    ])
}

fn manager_fixture(v: &Value) -> Res<Result<Value, Error>> {
    keys(v, &["op", "state", "steps"])?;
    let mut m = match ToolManager::from_state_fixture(state(&v["state"])?) {
        Ok(m) => m,
        Err(e) => return Ok(Err(e)),
    };
    let mut results = vec![];
    for s in list(&v["steps"])? {
        let op = text(s, "op")?;
        results.push(match op {
            "environment" => {
                keys(s, &["op"])?;
                environment(&m)
            }
            "clear_model" => {
                keys(s, &["op"])?;
                m.clear_model();
                Value::Null
            }
            "current_id" => {
                keys(s, &["op"])?;
                json!(m.get_current_tool_id())
            }
            "current_state" => {
                keys(s, &["op"])?;
                json!(m.get_current_tool_state().0)
            }
            "current_tool" => {
                keys(s, &["op"])?;
                match m.get_current_tool(&mut ()) {
                    Ok(p) => json!(p.0),
                    Err(e) => return Ok(Err(e)),
                }
            }
            "tools" | "mutate_copy" => {
                keys(s, &["op"])?;
                let mut copy = match m.tools() {
                    Ok(c) => c,
                    Err(e) => return Ok(Err(e)),
                };
                if op == "mutate_copy" {
                    copy.clear();
                }
                json!(m
                    .tools()
                    .map_err(|_| "allocation")?
                    .iter()
                    .map(|p| p.0)
                    .collect::<Vec<_>>())
            }
            "registered" => {
                keys(s, &["op", "pointer"])?;
                json!(m.is_registered(pointer(&s["pointer"])?))
            }
            "get_tool" => {
                keys(s, &["op", "key"])?;
                let k = int(&s["key"], "type key")?;
                if !(1..=2).contains(&k) {
                    return Err("integer out of range: type key".into());
                }
                match m.get_tool(TypeNamePointer(k as u64)) {
                    Ok(p) => json!(p.0),
                    Err(e) => return Ok(Err(e)),
                }
            }
            "menu" => {
                keys(s, &["op"])?;
                let c = m.get_menu_cursor_pos();
                json!([
                    m.is_context_menu_active(),
                    format!("{:016x}", c.x.to_bits()),
                    format!("{:016x}", c.y.to_bits())
                ])
            }
            "veto" => {
                keys(s, &["op"])?;
                m.veto_context_menu_mouse_warp();
                Value::Null
            }
            _ => return Err("unknown step".into()),
        });
    }
    Ok(Ok(
        json!({"qualification":"state fixture","results":results,"environment":environment(&m),"warp":m.fixture_warp_after_menu()}),
    ))
}
fn holder_fixture(v: &Value) -> Res<Result<Value, Error>> {
    keys(
        v,
        &[
            "op",
            "manager",
            "dispatcher",
            "hover",
            "stack",
            "immediate",
            "drag",
            "warp",
            "steps",
        ],
    )?;
    let mut h = ToolsHolder::from_state_fixture(HolderState {
        manager: pointer(&v["manager"])?,
        dispatcher: pointer(&v["dispatcher"])?,
        selection: boolean(&v["hover"])?,
        tool_stack: strings(&v["stack"])?,
        immediate_actions: boolean(&v["immediate"])?,
        drag_action: MouseDragAction(int(&v["drag"], "drag")?),
        move_warps_cursor: boolean(&v["warp"])?,
    });
    let mut log = vec![];
    for s in list(&v["steps"])? {
        match text(s, "op")? {
            "get" => {
                keys(s, &["op"])?;
                let hover = *h.get_current_selection();
                log.push(json!([
                    h.get_tool_manager().0,
                    h.get_tool_dispatcher().0,
                    hover,
                    h.tool_stack_is_empty(),
                    h.get_do_immediate_actions(),
                    h.get_drag_action().0,
                    h.get_move_warps_cursor()
                ]));
            }
            "selection" => {
                keys(s, &["op", "hover"])?;
                *h.get_current_selection() = boolean(&s["hover"])?;
            }
            "defaults" => {
                keys(s, &["op"])?;
                h.register_ui_update_handler(17, &());
                h.unregister_ui_update_handler(-1);
                h.display_tool_msg(&WxString::new());
                h.select_toolbar_action(Pointer(0));
                h.refresh_canvas();
                log.push(json!(h.config_base_name().units()));
            }
            _ => return Err("unknown step".into()),
        }
    }
    let result = h.destroy(|_| Ok(()));
    Ok(result.map(|()| json!({"qualification":"state fixture","results":log})))
}

#[derive(Clone)]
struct Probe {
    value: i32,
    log: Log,
    throw_copy: bool,
    throw_move: bool,
}
impl AnyType for Probe {
    const TYPE: TypeInfo = TypeInfo::new("N9tool_p0055PROBEE");
    const SIZE: usize = 16;
    const ALIGN: usize = 8;
    const NOTHROW_MOVE: bool = false;
    fn copy(&self) -> Result<Self, Thrown> {
        self.log.borrow_mut().push(json!(["copy", self.value]));
        if self.throw_copy {
            return Err(Thrown {
                kind: "copy",
                what: "copy".into(),
            });
        }
        Ok(self.clone())
    }
    fn take(&mut self) -> Result<Self, Thrown> {
        self.log.borrow_mut().push(json!(["move", self.value]));
        if self.throw_move {
            return Err(Thrown {
                kind: "move",
                what: "move".into(),
            });
        }
        let r = self.clone();
        self.value = -1;
        Ok(r)
    }
    fn destroy(self) {
        self.log.borrow_mut().push(json!(["destroy", self.value]));
    }
}
#[derive(Clone, Copy)]
struct Number(i32);
impl AnyType for Number {
    const TYPE: TypeInfo = TypeInfo::new("i");
    const SIZE: usize = 4;
    const ALIGN: usize = 4;
    const NOTHROW_MOVE: bool = true;
    fn copy(&self) -> Result<Self, Thrown> {
        Ok(*self)
    }
    fn take(&mut self) -> Result<Self, Thrown> {
        Ok(*self)
    }
    fn destroy(self) {}
}
#[derive(Clone, Copy)]
struct CommitPointer(Pointer);
impl AnyType for CommitPointer {
    const TYPE: TypeInfo = TypeInfo::new("P6COMMIT");
    const SIZE: usize = 8;
    const ALIGN: usize = 8;
    const NOTHROW_MOVE: bool = true;
    fn copy(&self) -> Result<Self, Thrown> {
        Ok(*self)
    }
    fn take(&mut self) -> Result<Self, Thrown> {
        Ok(*self)
    }
    fn destroy(self) {}
}
struct Recorder {
    log: Log,
    answer: bool,
    fail: bool,
    diagnostic: bool,
    conversion_fail: bool,
}
impl ManagerHost for Recorder {
    fn action_from_name(&mut self, name: &str) -> tool::Result<Pointer> {
        self.log
            .borrow_mut()
            .push(json!(["construct_action", name, 1, 0, "", "", "", 0, 0]));
        if !self.diagnostic {
            return tool::unavailable(
                "TOOL_ACTION::TOOL_ACTION(string,...)",
                tool::EVENT_SOURCE_UNIT,
            );
        }
        if self.conversion_fail {
            return Err(host_error("action-constructor"));
        }
        Ok(Pointer(7))
    }
    fn destroy_converted_action(&mut self, _: Pointer) -> tool::Result<()> {
        self.log.borrow_mut().push(json!(["destroy_action"]));
        Ok(())
    }
    fn do_run_action(
        &mut self,
        t: Target<'_>,
        now: bool,
        p: &dyn Parameter,
        c: Pointer,
        api: bool,
    ) -> tool::Result<bool> {
        let value = p
            .value()
            .map(|v| {
                if let Some(x) = v.downcast_ref::<Number>() {
                    json!(x.0)
                } else if let Some(x) = v.downcast_ref::<Probe>() {
                    json!(x.value)
                } else if let Some(x) = v.downcast_ref::<CommitPointer>() {
                    json!(x.0 .0)
                } else {
                    Value::Null
                }
            })
            .unwrap_or(Value::Null);
        let target = match t {
            Target::Name(n) => json!(["name", n]),
            Target::Action(p) => json!(["action", p.0]),
        };
        self.log.borrow_mut().push(json!([
            "dispatch",
            target,
            now,
            p.type_info().name(),
            value,
            c.0,
            api
        ]));
        if !self.diagnostic {
            return tool::unavailable("TOOL_MANAGER::doRunAction", SOURCE_UNIT);
        }
        if self.fail {
            Err(host_error("dispatch"))
        } else {
            Ok(self.answer)
        }
    }
}
struct Allocator {
    fail: bool,
}
impl Allocation for Allocator {
    fn external_parameter(&mut self) -> tool::Result<()> {
        if self.fail {
            Err(Error::Resource("ki::any external allocation"))
        } else {
            Ok(())
        }
    }
}
fn action_call<A: Argument>(
    m: &ToolManager,
    h: &mut Recorder,
    a: &mut Allocator,
    call: &str,
    commit: Pointer,
    p: A,
) -> tool::Result<Value> {
    let r = match call {
        "run_name" => m.run_name_parameter(h, a, "fixture.action", p),
        "post_name" => m.post_name_parameter(h, a, "fixture.action", p),
        "run_action" => m.run_action_parameter(h, a, Pointer(7), p),
        "post_action" => m.post_action_parameter(h, a, Pointer(7), p),
        "sync" => m.run_synchronous_parameter(h, a, Pointer(7), commit, p),
        _ => return Err(Error::Undefined("unsupported parameterized call")),
    };
    r.map(Value::Bool)
}
fn actions(v: &Value, diagnostic: bool) -> Res<Result<Value, Error>> {
    keys(v, &["op", "calls"])?;
    let m = ToolManager::from_state_fixture(empty_state()).map_err(|_| "bad empty fixture")?;
    let log = Rc::new(RefCell::new(vec![]));
    let mut results = vec![];
    for c in list(&v["calls"])? {
        keys(
            c,
            &[
                "call",
                "parameter",
                "value",
                "commit",
                "answer",
                "fail",
                "copy_fail",
                "move_fail",
                "alloc_fail",
            ],
        )?;
        let call = text(c, "call")?;
        let p = text(c, "parameter")?;
        let value = int(&c["value"], "value")?;
        let commit = pointer(&c["commit"])?;
        let mut h = Recorder {
            log: log.clone(),
            answer: boolean(&c["answer"])?,
            fail: boolean(&c["fail"])?,
            diagnostic,
            conversion_fail: p == "reference_ctor_fail",
        };
        let mut a = Allocator {
            fail: boolean(&c["alloc_fail"])?,
        };
        let copy_fail = boolean(&c["copy_fail"])?;
        let move_fail = boolean(&c["move_fail"])?;
        if ![
            "run_name",
            "post_name",
            "run_action",
            "post_action",
            "sync",
            "api",
        ]
        .contains(&call)
        {
            return Err("unknown call".into());
        }
        let r = match p {
            "empty" => match call {
                "run_name" => m.run_name(&mut h, "fixture.action").map(Value::Bool),
                "post_name" => m.post_name(&mut h, "fixture.action").map(Value::Bool),
                "run_action" => m.run_action(&mut h, Pointer(7)).map(Value::Bool),
                "post_action" => m.post_action(&mut h, Pointer(7)).map(|()| Value::Null),
                "sync" => m
                    .run_synchronous(&mut h, Pointer(7), commit)
                    .map(Value::Bool),
                _ => m
                    .post_api_action(&mut h, Pointer(7), commit)
                    .map(Value::Bool),
            },
            "int" => action_call(
                &m,
                &mut h,
                &mut a,
                call,
                commit,
                ValueArgument::<Number>(Number(value)),
            ),
            "commit" => {
                if ["run_action", "post_action"].contains(&call) {
                    return Err(format!(
                        "ill-formed: {}",
                        if call == "run_action" {
                            "RunAction(action,T) enable_if"
                        } else {
                            "PostAction(action,T) enable_if"
                        }
                    ));
                }
                let p = Pointer(u64::try_from(value).map_err(|_| "integer out of range: pointer")?);
                if p.0 > 64 {
                    return Err("integer out of range: pointer".into());
                }
                action_call(
                    &m,
                    &mut h,
                    &mut a,
                    call,
                    commit,
                    ValueArgument::<CommitPointer, true, false>(CommitPointer(p)),
                )
            }
            "reference_commit" => return Err("ill-formed: RunAction(name,T) overload set".into()),
            "probe" | "reference" | "reference_ctor_fail" => {
                let probe = Probe {
                    value,
                    log: log.clone(),
                    throw_copy: copy_fail,
                    throw_move: move_fail,
                };
                log.borrow_mut().push(json!(["construct", value]));
                if p == "probe" {
                    action_call(
                        &m,
                        &mut h,
                        &mut a,
                        call,
                        commit,
                        ValueArgument::<Probe>(probe),
                    )
                } else {
                    let r = action_call(
                        &m,
                        &mut h,
                        &mut a,
                        call,
                        commit,
                        ReferenceArgument::<Probe>(&probe),
                    );
                    probe.destroy();
                    r
                }
            }
            _ => return Err("unknown parameter".into()),
        };
        if !diagnostic {
            if let Err(e) = r {
                return Ok(Err(e));
            }
        }
        results.push(match r {
            Ok(v) => json!({"value":v}),
            Err(e) => json!({"error":error(e)}),
        });
    }
    Ok(Ok(
        json!({"qualification":"diagnostic dependency seam","results":results,"events":*log.borrow()}),
    ))
}

#[derive(Clone)]
struct Event {
    data: Value,
    log: Log,
    copy_fail: bool,
}
impl EventValue for Event {
    fn copy_event(&self) -> tool::Result<Self> {
        self.log.borrow_mut().push(json!(["copy_event", self.data]));
        if self.copy_fail {
            Err(host_error("event-copy"))
        } else {
            Ok(self.clone())
        }
    }
    fn destroy_event(self) {
        self.log
            .borrow_mut()
            .push(json!(["destroy_event", self.data]));
    }
}
struct HolderRecorder {
    log: Log,
    push_fail: bool,
    pop_fail: bool,
    diagnostic: bool,
}
impl HolderHost<Event> for HolderRecorder {
    fn push_tool(&mut self, e: &Event) -> tool::Result<()> {
        self.log.borrow_mut().push(json!(["push", e.data]));
        if !self.diagnostic {
            return tool::unavailable("TOOLS_HOLDER::PushTool", SOURCE_UNIT);
        }
        if self.push_fail {
            Err(host_error("push"))
        } else {
            Ok(())
        }
    }
    fn pop_tool(&mut self, e: &Event) -> tool::Result<()> {
        self.log.borrow_mut().push(json!(["pop", e.data]));
        if self.pop_fail {
            Err(host_error("pop"))
        } else {
            Ok(())
        }
    }
}
fn pusher(v: &Value, diagnostic: bool) -> Res<Result<Value, Error>> {
    keys(
        v,
        &[
            "op",
            "event",
            "null_holder",
            "copy_fail",
            "push_fail",
            "pop_fail",
            "body_fail",
            "nested",
        ],
    )?;
    keys(&v["event"], &["command", "commit", "parameter"])?;
    let _ = text(&v["event"], "command")?;
    let _ = pointer(&v["event"]["commit"])?;
    let _ = int(&v["event"]["parameter"], "parameter")?;
    let log = Rc::new(RefCell::new(vec![]));
    let event = Event {
        data: v["event"].clone(),
        log: log.clone(),
        copy_fail: boolean(&v["copy_fail"])?,
    };
    let mut holder = HolderRecorder {
        log: log.clone(),
        push_fail: boolean(&v["push_fail"])?,
        pop_fail: boolean(&v["pop_fail"])?,
        diagnostic,
    };
    let null = boolean(&v["null_holder"])?;
    let fail = boolean(&v["body_fail"])?;
    let nested = boolean(&v["nested"])?;
    let result =
        ScopedToolPusher::with_scope(if null { None } else { Some(&mut holder) }, &event, |h| {
            log.borrow_mut().push(json!(["body"]));
            if nested {
                ScopedToolPusher::with_scope(Some(h), &event, |_| {
                    log.borrow_mut().push(json!(["nested"]));
                    Ok(())
                })?;
            }
            if fail {
                Err(host_error("body"))
            } else {
                Ok(Value::Null)
            }
        });
    if !diagnostic {
        return Ok(result);
    }
    Ok(Ok(
        json!({"qualification":"diagnostic dependency seam","outcome":outcome(result),"events":*log.borrow()}),
    ))
}

struct ZoomRecorder {
    log: Log,
    fail: bool,
    diagnostic: bool,
    counter: u64,
}
impl ZoomHost for ZoomRecorder {
    type Allocation = u64;
    type Menu = Pointer;
    fn allocate(&mut self) -> tool::Result<u64> {
        self.log.borrow_mut().push(json!(["allocate"]));
        if self.fail {
            Err(Error::Resource("ZOOM_MENU allocation"))
        } else {
            self.counter += 1;
            Ok(self.counter)
        }
    }
    fn construct(&mut self, a: &mut u64, p: Pointer) -> tool::Result<Pointer> {
        self.log.borrow_mut().push(json!(["construct_zoom", p.0]));
        if !self.diagnostic {
            return tool::unavailable("ZOOM_MENU::ZOOM_MENU", SOURCE_UNIT);
        }
        Ok(Pointer(*a))
    }
    fn release_failed(&mut self, _: u64) {
        self.log.borrow_mut().push(json!(["release_failed"]));
    }
    fn complete(&mut self, _: u64, m: Pointer) -> Pointer {
        m
    }
}
fn zoom(v: &Value, diagnostic: bool) -> Res<Result<Value, Error>> {
    keys(v, &["op", "parent", "allocation_fail"])?;
    let z = ZoomMenu::from_state_fixture(pointer(&v["parent"])?);
    let log = Rc::new(RefCell::new(vec![]));
    let mut host = ZoomRecorder {
        log: log.clone(),
        fail: boolean(&v["allocation_fail"])?,
        diagnostic,
        counter: 0,
    };
    let a = z.create(&mut host);
    if !diagnostic {
        return Ok(a.map(|p| json!(p.0)));
    }
    let b = z.create(&mut host);
    Ok(Ok(
        json!({"qualification":"diagnostic dependency seam","results":[outcome(a.map(|p|p.0)),outcome(b.map(|p|p.0))],"events":*log.borrow()}),
    ))
}

fn submenus(v: &Value) -> Res<Result<Value, Error>> {
    keys(v, &["op", "owners", "steps"])?;
    let owners = list(&v["owners"])?
        .iter()
        .map(|v| int(v, "owner"))
        .collect::<Res<Vec<_>>>()?;
    if owners.iter().any(|x| !(0..=8).contains(x)) {
        return Err("integer out of range: owner".into());
    }
    let roots: Vec<_> = (1..=8).map(Rc::new).collect();
    let mut m = ToolMenu::from_state_fixture(
        owners
            .iter()
            .map(|i| {
                if *i == 0 {
                    None
                } else {
                    roots.get((*i - 1) as usize).cloned()
                }
            })
            .collect(),
    );
    let mut results = vec![];
    for s in list(&v["steps"])? {
        match text(s, "op")? {
            "get" => {
                keys(s, &["op"])?;
                results.push(json!({"owners":m.get_sub_menus().iter().map(|r|r.as_ref().map_or(0,|r|**r)).collect::<Vec<_>>(),"counts":roots.iter().map(Rc::strong_count).collect::<Vec<_>>()}));
            }
            "reverse" => {
                keys(s, &["op"])?;
                m.get_sub_menus().reverse();
            }
            "clear" => {
                keys(s, &["op"])?;
                m.get_sub_menus().clear();
            }
            "copy_first" => {
                keys(s, &["op"])?;
                let first = m
                    .get_sub_menus()
                    .first()
                    .cloned()
                    .ok_or("undefined: empty submenu front")?;
                m.get_sub_menus().push(first);
            }
            _ => return Err("unknown step".into()),
        }
    }
    drop(m);
    Ok(Ok(
        json!({"qualification":"shared owner alias fixture","results":results,"after":roots.iter().map(Rc::strong_count).collect::<Vec<_>>()}),
    ))
}

fn run(v: &Value) -> Res<Result<Value, Error>> {
    match text(v, "op")? {
        "manager_fixture" => manager_fixture(v),
        "holder_fixture" => holder_fixture(v),
        "submenus_fixture" => submenus(v),
        "actions" => actions(v, false),
        "actions_probe" => actions(v, true),
        "pusher_fixture" => pusher(v, false),
        "pusher_probe" => pusher(v, true),
        "zoom_fixture" => zoom(v, false),
        "zoom_probe" => zoom(v, true),
        "construct" => {
            keys(v, &["op", "class"])?;
            let e = match text(v, "class")? {
                "TOOL_MANAGER" => ToolManager::new().map(|_| Value::Null),
                "TOOLS_HOLDER" => ToolsHolder::<bool>::new().map(|_| Value::Null),
                "TOOL_MENU" => ToolMenu::<Pointer>::new(Pointer(1)).map(|_| Value::Null),
                "ZOOM_MENU" => ZoomMenu::new(Pointer(0)).map(|_| Value::Null),
                "TOOL_EVENT" => tool::unavailable("TOOL_EVENT::init", tool::EVENT_SOURCE_UNIT),
                _ => return Err("unknown class".into()),
            };
            Ok(e)
        }
        _ => Err("unknown operation".into()),
    }
}
pub fn dispatch(line: &str) -> Value {
    let mut unit = Value::Null;
    let mut case = Value::Null;
    let failure = |unit: Value, case: Value, kind: &str, message: &str| json!({"unit":unit,"case":case,"error":{"kind":kind,"message":message}});
    let v = match kicad_difftest::request::parse(line) {
        Ok(v) => v,
        Err(_) => {
            return failure(
                unit,
                case,
                "invalid_request",
                "invalid JSON or duplicate key",
            )
        }
    };
    if v["unit"].is_string() {
        unit = v["unit"].clone();
    }
    if v["case"].is_string() {
        case = v["case"].clone();
    }
    if keys(&v, &["unit", "case", "input"]).is_err()
        || unit.as_str().is_none_or(str::is_empty)
        || case.as_str().is_none_or(str::is_empty)
        || !v["input"].is_object()
    {
        return failure(
            unit,
            case,
            "invalid_request",
            "expected unit, case, input object",
        );
    }
    if unit != UNIT {
        return failure(unit, case, "unknown_unit", "unit has no registered shim");
    }
    match run(&v["input"]) {
        Ok(Ok(r)) => json!({"unit":unit,"case":case,"result":r}),
        Ok(Err(e)) => json!({"unit":unit,"case":case,"error":error(e)}),
        Err(m) => failure(unit, case, "invalid_input", &m),
    }
}

#[cfg(test)]
mod tests;
