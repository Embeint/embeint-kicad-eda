// SPDX-License-Identifier: GPL-3.0-or-later
//! Operations of unit `libs.kinng.include.application.pure.p001` (`kinng.h`): the members a
//! constructed server holds, `SetCallback` and `SocketPath`. No listener is started, so no nng
//! call is made; the host records any call as an adapter failure.

use std::cell::RefCell;
use std::num::NonZeroI32;
use std::rc::Rc;

use kicad_kinng::nng::{LogTrace, NngHost, NngSize, NngStatus, Received};
use kicad_kinng::server::{CallbackControl, KinngRequestServer, Members, RequestCallback};
use serde_json::{json, Value};

use crate::common::{
    check_keys, hex, member, read_bytes, read_steps, read_tag, refuse, Refusal, Result,
};
use crate::sync::LocalSync;

/// An nng library the header operations never reach (no listener is started).
#[derive(Default)]
pub struct UnusedHost {
    called: bool,
}

impl UnusedHost {
    fn unexpected(&mut self) -> NngStatus {
        self.called = true;
        Err(NonZeroI32::MIN)
    }
}

impl NngHost for UnusedHost {
    type Socket = u32;
    type Listener = u32;
    type Buffer = Vec<u8>;

    fn rep0_open(&mut self) -> core::result::Result<u32, NonZeroI32> {
        self.unexpected().map(|()| 0)
    }
    fn listener_create(&mut self, _: u32, _: &[u8]) -> core::result::Result<u32, NonZeroI32> {
        self.unexpected().map(|()| 0)
    }
    fn socket_set_ms(&mut self, _: u32, _: &str, _: i32) -> NngStatus {
        self.unexpected()
    }
    fn listener_start(&mut self, _: u32, _: i32) -> NngStatus {
        self.unexpected()
    }
    fn recv(&mut self, _: u32, _: i32) -> Received<Vec<u8>> {
        Received {
            status: self.unexpected(),
            buffer: None,
            size: 0,
        }
    }
    fn buffer_bytes<'a>(&'a self, buffer: &'a Vec<u8>, size: NngSize) -> &'a [u8] {
        usize::try_from(size)
            .ok()
            .and_then(|size| buffer.get(..size))
            .unwrap_or(buffer)
    }
    fn free(&mut self, _: Option<Vec<u8>>, _: NngSize) {
        self.called = true;
    }
    fn send(&mut self, _: u32, _: &[u8], _: i32) -> NngStatus {
        self.unexpected()
    }
    fn close(&mut self, _: u32) -> NngStatus {
        self.unexpected()
    }
}

impl LogTrace for UnusedHost {
    fn log_trace(&mut self, _: &str, _: &str) {
        self.called = true;
    }
}

/// A callback target that records what it receives, tagged so replacements are visible.
pub struct Tagged {
    tag: u8,
    log: Rc<RefCell<Vec<Value>>>,
}

impl RequestCallback for Tagged {
    fn call(&mut self, message: &mut Vec<u8>, _: &mut CallbackControl<Self>) {
        self.log
            .borrow_mut()
            .push(json!({"tag": self.tag, "message": hex(message)}));
    }
}

type Server = KinngRequestServer<UnusedHost, Tagged, LocalSync>;

pub fn members(members: Members<'_>) -> Value {
    json!({
        "joinable": members.joinable,
        "shutdown": members.shutdown,
        "socket_url": hex(members.socket_url),
        "callback_set": members.callback_set,
        "shared_message": hex(members.shared_message),
        "pending_reply": hex(&members.pending_reply),
        "has_reply": members.has_reply,
    })
}

enum Step {
    Set(Option<u8>),
    Invoke(Vec<u8>),
    SocketPath,
}

fn read_step(value: &Value) -> Result<Step> {
    let invalid = || Refusal::Input("invalid step".into());
    let object = value
        .as_object()
        .filter(|o| o.len() == 1)
        .ok_or_else(invalid)?;
    let (key, value) = object.iter().next().ok_or_else(invalid)?;
    match key.as_str() {
        "set" => Ok(Step::Set(read_tag(value)?)),
        "invoke" => Ok(Step::Invoke(read_bytes(value, "invoke")?)),
        "socket_path" if *value == Value::Bool(true) => Ok(Step::SocketPath),
        _ => Err(invalid()),
    }
}

fn finish(server: &Server, result: Value) -> Result<Value> {
    if server.host().called {
        return Err(Refusal::Execution("unexpected nng call".into()));
    }
    Ok(result)
}

pub fn run(input: &Value) -> Result<Value> {
    match input.get("op").and_then(Value::as_str) {
        Some("construct") => {
            check_keys(input, &["op", "url"])?;
            let url = read_bytes(member(input, "url")?, "url")?;
            let server = Server::new(UnusedHost::default(), LocalSync::default(), &url);
            let result = json!({
                "socket_path": hex(server.socket_path()),
                "members": members(server.members()),
            });
            finish(&server, result)
        }
        Some("callbacks") => {
            check_keys(input, &["op", "url", "steps"])?;
            let url = read_bytes(member(input, "url")?, "url")?;
            let steps = read_steps(member(input, "steps")?)?
                .iter()
                .map(read_step)
                .collect::<Result<Vec<Step>>>()?;
            let log = Rc::new(RefCell::new(Vec::new()));
            let mut server = Server::new(UnusedHost::default(), LocalSync::default(), &url);
            let first = server.socket_path().as_ptr() as usize;
            let mut replies = Vec::new();
            for step in steps {
                replies.push(match step {
                    Step::Set(tag) => {
                        server.set_callback(tag.map(|tag| Tagged {
                            tag,
                            log: Rc::clone(&log),
                        }));
                        json!({"callback_set": server.members().callback_set})
                    }
                    Step::Invoke(bytes) => {
                        let mut message = bytes;
                        let called = server.invoke_callback(&mut message);
                        let received: Vec<Value> = log.borrow_mut().drain(..).collect();
                        json!({"called": called, "received": received})
                    }
                    Step::SocketPath => {
                        let path = server.socket_path();
                        json!({
                            "socket_path": hex(path),
                            "same_reference": path.as_ptr() as usize == first,
                        })
                    }
                });
            }
            let result = json!({"steps": replies, "members": members(server.members())});
            finish(&server, result)
        }
        _ => refuse("unknown op"),
    }
}
