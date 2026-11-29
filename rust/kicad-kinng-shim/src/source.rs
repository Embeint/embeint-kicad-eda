// SPDX-License-Identifier: GPL-3.0-or-later
//! Operations of unit `libs.kinng.src.application.ui.p001` (`kinng.cpp`): a scenario of calls
//! on one server against a scripted nng host, with the listener run to its next blocking point
//! after every step, the schedule the C++ adapter enforces on the real listener thread.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::num::NonZeroI32;
use std::rc::Rc;

use kicad_kinng::nng::{LogTrace, NngHost, NngStatus, Received};
use kicad_kinng::server::{KinngRequestServer, Park, ReplySlot, RequestCallback};
use serde_json::{json, Map, Value};

use crate::common::{
    check_keys, hex, member, read_bytes, read_integer, read_steps, refuse, Refusal, Result,
    MAX_STEPS, MAX_TAG,
};

/// `NNG_ECLOSED`: what an exhausted host script answers (the case then fails).
pub const NNG_ECLOSED: i32 = 7;
/// The largest `size` an `nng_recv` reply may report.
pub const MAX_SIZE: u64 = u32::MAX as u64;

/// One scripted `nng_recv` result.
#[derive(Clone, Debug)]
pub struct RecvReply {
    ret: i32,
    data: Option<Vec<u8>>,
    size: usize,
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
    }

    fn buffer_bytes<'a>(&'a self, buffer: &'a ShimBuffer, size: usize) -> &'a [u8] {
        // The adapter admits a successful reply only with `size` <= its byte count.
        buffer.bytes.get(..size).unwrap_or(&buffer.bytes)
    }

    fn free(&mut self, buffer: Option<ShimBuffer>, size: usize) {
        let index = buffer.map(|b| b.index);
        self.0
            .borrow_mut()
            .events
            .push(json!({"call": "nng_free", "buffer": index, "size": size}));
    }

    fn send(&mut self, socket: u32, data: &[u8], flags: i32) -> NngStatus {
        let mut s = self.0.borrow_mut();
        s.events
            .push(json!({"call": "nng_send", "socket": socket, "data": hex(data), "flags": flags}));
        let ret = match s.send.pop_front() {
            Some(ret) => ret,
            None => s.exhaust("nng_send"),
        };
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
    }
}

/// A callback target: records each message it receives and, if scripted, replies from the
/// listener as a C++ callback calling `Reply` would.
pub struct ShimCallback {
    tag: u8,
    reply: Option<Vec<u8>>,
    host: Rc<RefCell<HostState>>,
}

impl RequestCallback for ShimCallback {
    fn call(&mut self, message: &mut Vec<u8>, replies: &mut ReplySlot) {
        self.host
            .borrow_mut()
            .events
            .push(json!({"call": "callback", "tag": self.tag, "message": hex(message)}));
        if let Some(reply) = &self.reply {
            replies.reply(reply);
        }
    }
}

type Server = KinngRequestServer<ScriptHost, ShimCallback>;

/// A callback step's target: tag and optional reply.
type Target = Option<(u8, Option<Vec<u8>>)>;

enum Step {
    Start,
    Running,
    SocketPath,
    Deliver(RecvReply),
    Reply(Vec<u8>),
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
    let size = read_integer(&value["size"], 0, MAX_SIZE as i64, "invalid recv")?;
    let size = usize::try_from(size).map_err(|_| invalid())?;
    // m_sharedMessage.assign( buf, sz ) reads sz bytes from buf after a successful receive.
    let defined = ret != 0
        || match &data {
            Some(bytes) => size <= bytes.len(),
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

fn read_callback(value: &Value) -> Result<Target> {
    if value.is_null() {
        return Ok(None);
    }
    let invalid = || Refusal::Input("invalid callback".into());
    let object = value.as_object().ok_or_else(invalid)?;
    let with_reply = match object.len() {
        1 if object.contains_key("tag") => false,
        2 if object.contains_key("tag") && object.contains_key("reply") => true,
        _ => return Err(invalid()),
    };
    let tag = read_integer(&value["tag"], 0, MAX_TAG as i64, "invalid tag")?;
    let tag = u8::try_from(tag).map_err(|_| Refusal::Input("invalid tag".into()))?;
    let reply = if with_reply {
        Some(read_bytes(&value["reply"], "reply")?)
    } else {
        None
    };
    Ok(Some((tag, reply)))
}

fn read_step(value: &Value) -> Result<Step> {
    let invalid = || Refusal::Input("invalid step".into());
    let kind = value
        .get("do")
        .and_then(Value::as_str)
        .ok_or_else(invalid)?;
    let keys = |fields: &[&str]| check_keys(value, fields).map_err(|_| invalid());
    match kind {
        "start" => keys(&["do"]).map(|()| Step::Start),
        "running" => keys(&["do"]).map(|()| Step::Running),
        "socket_path" => keys(&["do"]).map(|()| Step::SocketPath),
        "deliver" => {
            keys(&["do", "recv"])?;
            Ok(Step::Deliver(read_recv(&value["recv"])?))
        }
        "reply" => {
            keys(&["do", "data"])?;
            Ok(Step::Reply(read_bytes(&value["data"], "data")?))
        }
        "set_callback" => {
            keys(&["do", "callback"])?;
            Ok(Step::SetCallback(read_callback(&value["callback"])?))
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
    let state = HostState {
        open: read_pairs(host, "open")?,
        create: read_pairs(host, "listener_create")?,
        set_ms: read_rets(host, "socket_set_ms")?,
        start: read_rets(host, "listener_start")?,
        send: read_rets(host, "send")?,
        close: read_rets(host, "close")?,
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
    let mut server = Some(Server::new(ScriptHost(Rc::clone(&shared)), &url));
    let mut listener: Option<Park> = None;
    let mut replies = Vec::new();
    for step in steps {
        let Some(live) = server.as_mut() else {
            return Err(Refusal::Execution("server used after destroy".into()));
        };
        let mut reply = Map::new();
        match step {
            Step::Start => {
                reply.insert("do".into(), json!("start"));
                let was_running = live.running();
                reply.insert("returned".into(), json!(live.start()));
                if !was_running {
                    listener = live.run_listener();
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
            Step::Deliver(recv) => {
                reply.insert("do".into(), json!("deliver"));
                if listener != Some(Park::Recv) {
                    return refuse("deliver needs a pending nng_recv");
                }
                shared.borrow_mut().recv.push_back(recv);
                listener = live.run_listener();
            }
            Step::Reply(data) => {
                reply.insert("do".into(), json!("reply"));
                live.reply(&data);
                if listener == Some(Park::Reply) {
                    listener = live.run_listener();
                }
            }
            Step::SetCallback(target) => {
                reply.insert("do".into(), json!("set_callback"));
                live.set_callback(target.map(|(tag, reply)| ShimCallback {
                    tag,
                    reply,
                    host: Rc::clone(&shared),
                }));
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
