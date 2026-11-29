// SPDX-License-Identifier: GPL-3.0-or-later
//! Operations of unit `libs.kinng.src.application.ui.p001` (`kinng.cpp`): a scenario of calls
//! on one server against a scripted nng host, with the listener run to its next blocking point
//! after every step, the schedule the C++ adapter enforces on the real listener thread.
//!
//! A step may hold the listener at named points of its stretch (barriers) and run `Reply` or
//! `Stop` there, as another thread does while the C++ listener is held at that point. Here
//! those calls go to the shared control state from the host call or callback at that point.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::num::NonZeroI32;
use std::rc::Rc;

use kicad_kinng::nng::{LogTrace, NngHost, NngSize, NngStatus, Received};
use kicad_kinng::server::{
    reply, request_shutdown, CallbackControl, KinngRequestServer, Park, RequestCallback,
};
use serde_json::{json, Map, Value};

use crate::common::{
    check_keys, hex, member, read_bytes, read_integer, read_steps, read_u64, refuse, Refusal,
    Result, MAX_STEPS, MAX_TAG,
};
use crate::sync::LocalSync;

/// `NNG_ECLOSED`: what an exhausted host script answers (the case then fails).
pub const NNG_ECLOSED: i32 = 7;
/// The most operations one barrier runs.
pub const MAX_OPS: usize = 8;
/// The most targets in one callback chain (a target and the replacements it sets in turn).
pub const MAX_CHAIN: usize = 4;
/// The trace after which the `started` barrier holds the listener.
const STARTED_TRACE: &str = "KINNG_REQUEST_SERVER listener has started";

/// One scripted `nng_recv` result. `size` is the reference's 64-bit `size_t`, unrestricted.
#[derive(Clone, Debug)]
pub struct RecvReply {
    ret: i32,
    data: Option<Vec<u8>>,
    size: NngSize,
}

/// A point of a listener stretch where a barrier can hold it, in the order it passes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Point {
    /// In `wxLogTrace( "... listener has started" )`, before the first `m_shutdown` test.
    Started,
    /// In `nng_recv`, once it has its result, before it returns.
    Recv,
    /// In the callback, after it records the message, before its own `Reply`.
    Callback,
    /// At the end of the callback, after its own `Reply`; the listener locks `m_mutex` next.
    CallbackEnd,
    /// In `nng_send`, with `m_mutex` held by the listener.
    Send,
    /// Just after the listener unlocks `m_mutex` (end of the loop body, or the `break` on
    /// shutdown), before its next `m_shutdown` test.
    Unlocked,
}

impl Point {
    fn named(name: &str) -> Option<Point> {
        match name {
            "started" => Some(Point::Started),
            "recv" => Some(Point::Recv),
            "callback" => Some(Point::Callback),
            "callback_end" => Some(Point::CallbackEnd),
            "send" => Some(Point::Send),
            "unlocked" => Some(Point::Unlocked),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Point::Started => "started",
            Point::Recv => "recv",
            Point::Callback => "callback",
            Point::CallbackEnd => "callback_end",
            Point::Send => "send",
            Point::Unlocked => "unlocked",
        }
    }
}

/// What another thread does while the listener is held.
#[derive(Clone, Debug)]
enum Op {
    /// `Reply( data )`.
    Reply(Vec<u8>),
    /// `Stop()`: its signalling half runs at the barrier; its join completes with the step.
    Stop,
}

#[derive(Clone, Debug)]
struct Barrier {
    at: Point,
    ops: Vec<Op>,
}

/// The scripted nng library and everything it observed, shared with the adapter.
#[derive(Default)]
pub struct HostState {
    open: VecDeque<(i32, u32)>,
    create: VecDeque<(i32, u32)>,
    set_ms: VecDeque<i32>,
    start: VecDeque<i32>,
    send: VecDeque<i32>,
    close: VecDeque<i32>,
    recv: VecDeque<RecvReply>,
    buffers: u32,
    events: Vec<Value>,
    exhausted: Option<&'static str>,
    /// The server's control state, for the operations barriers run.
    sync: LocalSync,
    /// The current step's barriers, in point order; only the first can hold.
    barriers: VecDeque<Barrier>,
    /// A barrier ran `Stop` in the current step.
    stop_signalled: bool,
}

impl HostState {
    fn exhaust(&mut self, call: &'static str) -> i32 {
        self.exhausted.get_or_insert(call);
        NNG_ECLOSED
    }
}

fn status(ret: i32) -> NngStatus {
    NonZeroI32::new(ret).map_or(Ok(()), Err)
}

/// Holds the listener at `point` if the current step's next barrier is there: runs its
/// operations as another thread would, then lets the listener continue. A `Reply` while the
/// listener holds `m_mutex` (in `nng_send`) blocks until it unlocks.
fn hold(shared: &Rc<RefCell<HostState>>, point: Point) {
    let (barrier, sync) = {
        let mut s = shared.borrow_mut();
        if s.barriers.front().map(|b| b.at) != Some(point) {
            return;
        }
        (s.barriers.pop_front(), s.sync.clone())
    };
    // The operations are other threads'.
    let listener = sync.set_listener(false);
    for op in barrier.map(|b| b.ops).unwrap_or_default() {
        match op {
            Op::Reply(data) if point == Point::Send => sync.reply_when_unlocked(data),
            Op::Reply(data) => reply(&sync, &data),
            Op::Stop => {
                // Stop(): the thread is joinable (the listener is running), so it signals.
                request_shutdown(&sync);
                shared.borrow_mut().stop_signalled = true;
            }
        }
    }
    sync.set_listener(listener);
}

/// Runs the listener's own code to its next blocking point.
fn run_listener(server: &mut Server, sync: &LocalSync) -> Option<Park> {
    sync.set_listener(true);
    let park = server.run_listener();
    sync.set_listener(false);
    park
}

/// A buffer `nng_recv` allocated: its allocation index and its bytes.
pub struct ShimBuffer {
    index: u32,
    bytes: Vec<u8>,
}

#[derive(Clone)]
pub struct ScriptHost(Rc<RefCell<HostState>>);

impl NngHost for ScriptHost {
    type Socket = u32;
    type Listener = u32;
    type Buffer = ShimBuffer;

    fn rep0_open(&mut self) -> core::result::Result<u32, NonZeroI32> {
        let mut s = self.0.borrow_mut();
        s.events.push(json!({"call": "nng_rep0_open"}));
        let (ret, socket) = match s.open.pop_front() {
            Some(reply) => reply,
            None => (s.exhaust("nng_rep0_open"), 0),
        };
        status(ret).map(|()| socket)
    }

    fn listener_create(
        &mut self,
        socket: u32,
        url: &[u8],
    ) -> core::result::Result<u32, NonZeroI32> {
        let mut s = self.0.borrow_mut();
        s.events
            .push(json!({"call": "nng_listener_create", "socket": socket, "url": hex(url)}));
        let (ret, listener) = match s.create.pop_front() {
            Some(reply) => reply,
            None => (s.exhaust("nng_listener_create"), 0),
        };
        status(ret).map(|()| listener)
    }

    fn socket_set_ms(&mut self, socket: u32, option: &str, duration: i32) -> NngStatus {
        let mut s = self.0.borrow_mut();
        s.events.push(
            json!({"call": "nng_socket_set_ms", "socket": socket, "option": option,
                             "duration": duration}),
        );
        let ret = match s.set_ms.pop_front() {
            Some(ret) => ret,
            None => s.exhaust("nng_socket_set_ms"),
        };
        status(ret)
    }

    fn listener_start(&mut self, listener: u32, flags: i32) -> NngStatus {
        let mut s = self.0.borrow_mut();
        s.events
            .push(json!({"call": "nng_listener_start", "listener": listener, "flags": flags}));
        let ret = match s.start.pop_front() {
            Some(ret) => ret,
            None => s.exhaust("nng_listener_start"),
        };
        status(ret)
    }

    fn recv(&mut self, socket: u32, flags: i32) -> Received<ShimBuffer> {
        let received = {
            let mut s = self.0.borrow_mut();
            s.events
                .push(json!({"call": "nng_recv", "socket": socket, "flags": flags}));
            let reply = match s.recv.pop_front() {
                Some(reply) => reply,
                None => RecvReply {
                    ret: s.exhaust("nng_recv"),
                    data: None,
                    size: 0,
                },
            };
            let buffer = reply.data.map(|bytes| {
                let index = s.buffers;
                s.buffers = s.buffers.saturating_add(1);
                ShimBuffer { index, bytes }
            });
            Received {
                status: status(reply.ret),
                buffer,
                size: reply.size,
            }
        };
        hold(&self.0, Point::Recv);
        received
    }

    fn buffer_bytes<'a>(&'a self, buffer: &'a ShimBuffer, size: NngSize) -> &'a [u8] {
        // The adapter admits a successful reply only with `size` <= its byte count.
        usize::try_from(size)
            .ok()
            .and_then(|size| buffer.bytes.get(..size))
            .unwrap_or(&buffer.bytes)
    }

    fn free(&mut self, buffer: Option<ShimBuffer>, size: NngSize) {
        let index = buffer.map(|b| b.index);
        self.0
            .borrow_mut()
            .events
            .push(json!({"call": "nng_free", "buffer": index, "size": size}));
    }

    fn send(&mut self, socket: u32, data: &[u8], flags: i32) -> NngStatus {
        let ret = {
            let mut s = self.0.borrow_mut();
            s.events.push(
                json!({"call": "nng_send", "socket": socket, "data": hex(data), "flags": flags}),
            );
            match s.send.pop_front() {
                Some(ret) => ret,
                None => s.exhaust("nng_send"),
            }
        };
        hold(&self.0, Point::Send);
        status(ret)
    }

    fn close(&mut self, socket: u32) -> NngStatus {
        let mut s = self.0.borrow_mut();
        s.events
            .push(json!({"call": "nng_close", "socket": socket}));
        let ret = match s.close.pop_front() {
            Some(ret) => ret,
            None => s.exhaust("nng_close"),
        };
        status(ret)
    }
}

impl LogTrace for ScriptHost {
    fn log_trace(&mut self, mask: &str, message: &str) {
        self.0
            .borrow_mut()
            .events
            .push(json!({"call": "wxLogTrace", "mask": mask, "message": message}));
        if message == STARTED_TRACE {
            hold(&self.0, Point::Started);
        }
    }
}

/// A scripted callback target: its tag, optional reply, and the `SetCallback` it makes on its
/// own server (`Some(None)` clears the callback, `Some(Some(t))` replaces it with `t`).
#[derive(Clone, Debug)]
pub struct TargetSpec {
    tag: u8,
    reply: Option<Vec<u8>>,
    set_callback: Option<Option<Box<TargetSpec>>>,
}

/// A callback target: records each message it receives; if scripted, calls `SetCallback` on
/// the server running it (clearing or replacing itself; the replacement is what the next
/// request calls), then replies from the listener through the server it captured, as a C++
/// callback calling `Reply` would.
pub struct ShimCallback {
    spec: TargetSpec,
    host: Rc<RefCell<HostState>>,
    sync: LocalSync,
}

impl ShimCallback {
    fn new(spec: TargetSpec, host: &Rc<RefCell<HostState>>, sync: &LocalSync) -> Self {
        Self {
            spec,
            host: Rc::clone(host),
            sync: sync.clone(),
        }
    }
}

impl RequestCallback for ShimCallback {
    fn call(&mut self, message: &mut Vec<u8>, control: &mut CallbackControl<Self>) {
        self.host
            .borrow_mut()
            .events
            .push(json!({"call": "callback", "tag": self.spec.tag, "message": hex(message)}));
        if let Some(next) = &self.spec.set_callback {
            let next = next
                .as_deref()
                .map(|spec| ShimCallback::new(spec.clone(), &self.host, &self.sync));
            control.set_callback(next);
        }
        hold(&self.host, Point::Callback);
        if let Some(data) = &self.spec.reply {
            // The callback's own Reply, not the listener loop's unlock.
            let listener = self.sync.set_listener(false);
            reply(&self.sync, data);
            self.sync.set_listener(listener);
        }
        hold(&self.host, Point::CallbackEnd);
    }
}

type Server = KinngRequestServer<ScriptHost, ShimCallback, LocalSync>;

/// A callback step's target, or `None` for an empty function.
type Target = Option<TargetSpec>;

enum Step {
    Start(Vec<Barrier>),
    Running,
    SocketPath,
    Deliver(RecvReply, Vec<Barrier>),
    Reply(Vec<u8>, Vec<Barrier>),
    SetCallback(Target),
    Stop(Vec<RecvReply>),
    Destroy(Vec<RecvReply>),
}

fn invalid_host() -> Refusal {
    Refusal::Input("invalid host".into())
}

fn read_i32(value: &Value, message: &str) -> Result<i32> {
    let n = read_integer(value, i64::from(i32::MIN), i64::from(i32::MAX), message)?;
    i32::try_from(n).map_err(|_| Refusal::Input(message.into()))
}

fn host_list<'a>(host: &'a Value, name: &str) -> Result<&'a Vec<Value>> {
    host.get(name)
        .and_then(Value::as_array)
        .filter(|list| list.len() <= MAX_STEPS)
        .ok_or_else(invalid_host)
}

fn read_pairs(host: &Value, name: &str) -> Result<VecDeque<(i32, u32)>> {
    host_list(host, name)?
        .iter()
        .map(|entry| match entry.as_array().map(Vec::as_slice) {
            Some([ret, id]) => Ok((
                read_i32(ret, "invalid host")?,
                u32::try_from(read_integer(id, 0, i64::from(u32::MAX), "invalid host")?)
                    .map_err(|_| invalid_host())?,
            )),
            _ => Err(invalid_host()),
        })
        .collect()
}

fn read_rets(host: &Value, name: &str) -> Result<VecDeque<i32>> {
    host_list(host, name)?
        .iter()
        .map(|entry| read_i32(entry, "invalid host"))
        .collect()
}

fn read_recv(value: &Value) -> Result<RecvReply> {
    let invalid = || Refusal::Input("invalid recv".into());
    let ok = value.as_object().is_some_and(|o| {
        o.len() == 3 && ["ret", "data", "size"].iter().all(|k| o.contains_key(*k))
    });
    if !ok {
        return Err(invalid());
    }
    let ret = read_i32(&value["ret"], "invalid recv")?;
    let data = if value["data"].is_null() {
        None
    } else {
        Some(read_bytes(&value["data"], "data").map_err(|_| invalid())?)
    };
    let size = read_u64(&value["size"], "invalid recv")?;
    // m_sharedMessage.assign( buf, sz ) reads sz bytes from buf after a successful receive;
    // after an error the size is only passed to nng_free.
    let defined = ret != 0
        || match &data {
            Some(bytes) => u64::try_from(bytes.len()).is_ok_and(|len| size <= len),
            None => size == 0,
        };
    if !defined {
        return refuse("undefined nng_recv reply");
    }
    Ok(RecvReply { ret, data, size })
}

fn read_recv_list(value: &Value) -> Result<Vec<RecvReply>> {
    value
        .as_array()
        .filter(|list| list.len() <= MAX_STEPS)
        .ok_or_else(|| Refusal::Input("invalid recv".into()))?
        .iter()
        .map(read_recv)
        .collect()
}

/// `null` (an empty function) or a target `{"tag":T}` with optional `reply` and
/// `set_callback` (`null` or a target); `depth` is the target's place in its chain, from 1.
/// Checked in order: the keys, `tag`, `reply`, then `set_callback`.
fn read_callback(value: &Value, depth: usize) -> Result<Target> {
    if value.is_null() {
        return Ok(None);
    }
    let invalid = || Refusal::Input("invalid callback".into());
    let object = value.as_object().ok_or_else(invalid)?;
    let known = object
        .keys()
        .all(|key| matches!(key.as_str(), "tag" | "reply" | "set_callback"));
    if !object.contains_key("tag") || !known {
        return Err(invalid());
    }
    let tag = read_integer(&value["tag"], 0, MAX_TAG as i64, "invalid tag")?;
    let tag = u8::try_from(tag).map_err(|_| Refusal::Input("invalid tag".into()))?;
    let reply = match object.get("reply") {
        Some(reply) => Some(read_bytes(reply, "reply")?),
        None => None,
    };
    let set_callback = match object.get("set_callback") {
        None => None,
        Some(next) if next.is_null() => Some(None),
        Some(_) if depth >= MAX_CHAIN => return Err(invalid()),
        Some(next) => Some(read_callback(next, depth + 1)?.map(Box::new)),
    };
    Ok(Some(TargetSpec {
        tag,
        reply,
        set_callback,
    }))
}

fn invalid_during() -> Refusal {
    Refusal::Input("invalid during".into())
}

fn read_op(value: &Value) -> Result<Op> {
    match value.get("do").and_then(Value::as_str) {
        Some("reply") => {
            check_keys(value, &["do", "data"]).map_err(|_| invalid_during())?;
            let data = read_bytes(&value["data"], "data").map_err(|_| invalid_during())?;
            Ok(Op::Reply(data))
        }
        Some("stop") => {
            check_keys(value, &["do"]).map_err(|_| invalid_during())?;
            Ok(Op::Stop)
        }
        _ => Err(invalid_during()),
    }
}

/// The barriers of a step whose stretch can pass `allowed`, from its optional `during` list.
///
/// Refused as racy (the C++ outcome is not determined by the schedule): two `Stop`s in one
/// step (both would join the thread), and anything but a single `Reply` in `nng_send` (two
/// replies blocked on the mutex race for it; a blocked `Stop`'s store races with the
/// listener's unlocked `m_shutdown` test once it unlocks). Each outcome of those races is the
/// schedule with the operations at the `unlocked` barrier instead, in the order they won.
fn read_during(value: &Value, allowed: &[Point]) -> Result<Vec<Barrier>> {
    let Some(list) = value.get("during") else {
        return Ok(Vec::new());
    };
    let list = list
        .as_array()
        .filter(|list| list.len() <= allowed.len())
        .ok_or_else(invalid_during)?;
    let mut barriers: Vec<Barrier> = Vec::new();
    for entry in list {
        check_keys(entry, &["at", "ops"]).map_err(|_| invalid_during())?;
        let after = barriers.last().map(|last| last.at);
        let at = entry["at"]
            .as_str()
            .and_then(Point::named)
            .filter(|at| allowed.contains(at) && after.is_none_or(|after| after < *at))
            .ok_or_else(invalid_during)?;
        let ops = entry["ops"]
            .as_array()
            .filter(|ops| (1..=MAX_OPS).contains(&ops.len()))
            .ok_or_else(invalid_during)?
            .iter()
            .map(read_op)
            .collect::<Result<Vec<Op>>>()?;
        barriers.push(Barrier { at, ops });
    }
    let stops = barriers
        .iter()
        .flat_map(|b| &b.ops)
        .filter(|op| matches!(op, Op::Stop))
        .count();
    let racy_send = barriers
        .iter()
        .any(|b| b.at == Point::Send && !matches!(b.ops.as_slice(), [Op::Reply(_)]));
    if stops > 1 || racy_send {
        return refuse("racy schedule");
    }
    Ok(barriers)
}

fn read_step(value: &Value) -> Result<Step> {
    let invalid = || Refusal::Input("invalid step".into());
    let kind = value
        .get("do")
        .and_then(Value::as_str)
        .ok_or_else(invalid)?;
    let keys = |fields: &[&str]| check_keys(value, fields).map_err(|_| invalid());
    // start, deliver and reply may also have a `during` list.
    let keys_during = |fields: &[&str]| {
        let mut all = fields.to_vec();
        if value.get("during").is_some() {
            all.push("during");
        }
        keys(&all)
    };
    match kind {
        "start" => {
            keys_during(&["do"])?;
            Ok(Step::Start(read_during(value, &[Point::Started])?))
        }
        "running" => keys(&["do"]).map(|()| Step::Running),
        "socket_path" => keys(&["do"]).map(|()| Step::SocketPath),
        "deliver" => {
            keys_during(&["do", "recv"])?;
            let recv = read_recv(&value["recv"])?;
            let points = [
                Point::Recv,
                Point::Callback,
                Point::CallbackEnd,
                Point::Send,
                Point::Unlocked,
            ];
            Ok(Step::Deliver(recv, read_during(value, &points)?))
        }
        "reply" => {
            keys_during(&["do", "data"])?;
            let data = read_bytes(&value["data"], "data")?;
            let points = [Point::Send, Point::Unlocked];
            Ok(Step::Reply(data, read_during(value, &points)?))
        }
        "set_callback" => {
            keys(&["do", "callback"])?;
            Ok(Step::SetCallback(read_callback(&value["callback"], 1)?))
        }
        "stop" => {
            keys(&["do", "recv"])?;
            Ok(Step::Stop(read_recv_list(&value["recv"])?))
        }
        "destroy" => {
            keys(&["do", "recv"])?;
            Ok(Step::Destroy(read_recv_list(&value["recv"])?))
        }
        _ => Err(invalid()),
    }
}

fn listener_name(park: Option<Park>) -> &'static str {
    match park {
        None => "none",
        Some(Park::Recv) => "recv",
        Some(Park::Reply) => "wait",
        Some(Park::Exited) => "exited",
    }
}

pub fn run(input: &Value) -> Result<Value> {
    if input.get("op").and_then(Value::as_str) != Some("scenario") {
        return refuse("unknown op");
    }
    check_keys(input, &["op", "url", "host", "steps"])?;
    let url = read_bytes(member(input, "url")?, "url")?;
    let host = member(input, "host")?;
    let fields = [
        "open",
        "listener_create",
        "socket_set_ms",
        "listener_start",
        "send",
        "close",
    ];
    check_keys(host, &fields).map_err(|_| invalid_host())?;
    let sync = LocalSync::default();
    let state = HostState {
        open: read_pairs(host, "open")?,
        create: read_pairs(host, "listener_create")?,
        set_ms: read_rets(host, "socket_set_ms")?,
        start: read_rets(host, "listener_start")?,
        send: read_rets(host, "send")?,
        close: read_rets(host, "close")?,
        sync: sync.clone(),
        ..HostState::default()
    };
    let steps = read_steps(member(input, "steps")?)?
        .iter()
        .map(read_step)
        .collect::<Result<Vec<Step>>>()?;
    let destroys = steps
        .iter()
        .filter(|s| matches!(s, Step::Destroy(_)))
        .count();
    if destroys != 1 || !matches!(steps.last(), Some(Step::Destroy(_))) {
        return refuse("destroy must be the last step");
    }

    let shared = Rc::new(RefCell::new(state));
    // Weak: the control state the hook lives in is part of the host state.
    let hook_state = Rc::downgrade(&shared);
    sync.set_unlock_hook(Rc::new(move || {
        if let Some(state) = hook_state.upgrade() {
            hold(&state, Point::Unlocked);
        }
    }));
    let mut server = Some(Server::new(
        ScriptHost(Rc::clone(&shared)),
        sync.clone(),
        &url,
    ));
    let mut listener: Option<Park> = None;
    let mut replies = Vec::new();
    for step in steps {
        let Some(live) = server.as_mut() else {
            return Err(Refusal::Execution("server used after destroy".into()));
        };
        let mut reply = Map::new();
        match step {
            Step::Start(during) => {
                reply.insert("do".into(), json!("start"));
                shared.borrow_mut().barriers = during.into();
                let was_running = live.running();
                reply.insert("returned".into(), json!(live.start()));
                if !was_running {
                    listener = run_listener(live, &sync);
                }
            }
            Step::Running => {
                reply.insert("do".into(), json!("running"));
                reply.insert("returned".into(), json!(live.running()));
            }
            Step::SocketPath => {
                reply.insert("do".into(), json!("socket_path"));
                reply.insert("socket_path".into(), json!(hex(live.socket_path())));
            }
            Step::Deliver(recv, during) => {
                reply.insert("do".into(), json!("deliver"));
                if listener != Some(Park::Recv) {
                    return refuse("deliver needs a pending nng_recv");
                }
                {
                    let mut s = shared.borrow_mut();
                    s.recv.push_back(recv);
                    s.barriers = during.into();
                }
                listener = run_listener(live, &sync);
            }
            Step::Reply(data, during) => {
                reply.insert("do".into(), json!("reply"));
                shared.borrow_mut().barriers = during.into();
                live.reply(&data);
                if listener == Some(Park::Reply) {
                    listener = run_listener(live, &sync);
                }
            }
            Step::SetCallback(target) => {
                reply.insert("do".into(), json!("set_callback"));
                live.set_callback(target.map(|spec| ShimCallback::new(spec, &shared, &sync)));
            }
            Step::Stop(recv) => {
                reply.insert("do".into(), json!("stop"));
                shared.borrow_mut().recv = recv.into();
                live.stop();
                listener = None;
                let unused = shared.borrow_mut().recv.drain(..).count();
                reply.insert("unused_recv".into(), json!(unused));
            }
            Step::Destroy(recv) => {
                reply.insert("do".into(), json!("destroy"));
                shared.borrow_mut().recv = recv.into();
                // ~KINNG_REQUEST_SERVER() { Stop(); }
                drop(server.take());
                listener = None;
                let unused = shared.borrow_mut().recv.drain(..).count();
                reply.insert("unused_recv".into(), json!(unused));
            }
        }
        // A barrier's Stop() returns from its join once the listener has run to its exit.
        if std::mem::take(&mut shared.borrow_mut().stop_signalled) {
            if let Some(live) = server.as_mut() {
                live.join();
            }
            listener = None;
        }
        let unreached = {
            let mut s = shared.borrow_mut();
            let first = s.barriers.front().map(|b| b.at);
            s.barriers.clear();
            first
        };
        if let Some(at) = unreached {
            return refuse(format!("barrier not reached: {}", at.name()));
        }
        let events = std::mem::take(&mut shared.borrow_mut().events);
        reply.insert("events".into(), Value::Array(events));
        reply.insert("listener".into(), json!(listener_name(listener)));
        replies.push(Value::Object(reply));
    }
    let s = shared.borrow();
    if let Some(call) = s.exhausted {
        return refuse(format!("host replies exhausted: {call}"));
    }
    Ok(json!({
        "steps": replies,
        "unused_host": {
            "open": s.open.len(), "listener_create": s.create.len(),
            "socket_set_ms": s.set_ms.len(), "listener_start": s.start.len(),
            "send": s.send.len(), "close": s.close.len(),
        },
    }))
}
