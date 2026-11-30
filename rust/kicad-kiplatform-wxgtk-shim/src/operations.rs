// SPDX-License-Identifier: GPL-3.0-or-later
//! Operation decoding for the shim. Validation order and messages match the C++ adapter
//! exactly; only validation, the scripted libwayland-client host and calls into
//! `kicad-kiplatform-wxgtk` live here.
//!
//! The host records every call a wrapper makes and answers from the request's `host`
//! script, as the C++ adapter's renamed libwayland-client functions do. It never models
//! libwayland-client itself.

use kicad_kiplatform_wxgtk::pointer_constraints::{
    self as pc, Argument, InterfaceSymbol, WaylandClient, WaylandError, WaylandResult, WlInterface,
    WlMessage, WlPointer, WlRegion, WlSurface, ZwpConfinedPointerV1, ZwpConfinedPointerV1Listener,
    ZwpLockedPointerV1, ZwpLockedPointerV1Listener, ZwpPointerConstraintsV1,
    ZwpPointerConstraintsV1Error, ZwpPointerConstraintsV1Lifetime,
};
use serde_json::{json, Map, Value};

/// Number of distinct objects a handle can name (`0..OBJECTS`); `null` is the null pointer.
pub const OBJECTS: u64 = 8;

/// Why a request produced no result.
#[derive(Debug)]
pub enum Refusal {
    /// A malformed request, refused before any call.
    Input(String),
    /// A host call that is not ported.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

impl From<WaylandError> for Refusal {
    fn from(error: WaylandError) -> Self {
        match error {
            WaylandError::Unported { upstream, unit } => Self::Unported { upstream, unit },
        }
    }
}

type Result<T> = core::result::Result<T, Refusal>;

fn refuse<T>(message: impl Into<String>) -> Result<T> {
    Err(Refusal::Input(message.into()))
}

/// An object with its keys in sorted order, as the C++ adapter's nlohmann::json prints it.
fn object(mut pairs: Vec<(&str, Value)>) -> Value {
    pairs.sort_by(|a, b| a.0.cmp(b.0));
    Value::Object(
        pairs
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect::<Map<_, _>>(),
    )
}

fn check_keys(input: &Value, fields: &[&str], place: &str) -> Result<()> {
    let ok = input.as_object().is_some_and(|object| {
        object.len() == fields.len() && fields.iter().all(|f| object.contains_key(*f))
    });
    if ok {
        Ok(())
    } else if place.is_empty() {
        refuse("unexpected or missing field")
    } else {
        refuse(format!("unexpected or missing field: {place}"))
    }
}

fn member<'a>(input: &'a Value, name: &str) -> Result<&'a Value> {
    match input.get(name) {
        Some(value) => Ok(value),
        None => refuse("unexpected or missing field"),
    }
}

/// A JSON integer of any sign and size; `None` for every other value. Like nlohmann, `-0`
/// is an integer zero.
fn integer(value: &Value) -> Option<i128> {
    value
        .as_u64()
        .map(i128::from)
        .or_else(|| value.as_i64().map(i128::from))
}

fn unsigned32(value: &Value, name: &str) -> Result<u32> {
    match integer(value).and_then(|n| u32::try_from(n).ok()) {
        Some(number) => Ok(number),
        None => refuse(format!("integer out of range: {name}")),
    }
}

fn signed32(value: &Value, name: &str) -> Result<i32> {
    match integer(value).and_then(|n| i32::try_from(n).ok()) {
        Some(number) => Ok(number),
        None => refuse(format!("integer out of range: {name}")),
    }
}

/// A handle: `null` (the null pointer) or an object index below [`OBJECTS`].
type Handle = Option<u8>;

fn handle(value: &Value, name: &str) -> Result<Handle> {
    if value.is_null() {
        return Ok(None);
    }
    match integer(value).filter(|n| (0..i128::from(OBJECTS)).contains(n)) {
        Some(index) => Ok(u8::try_from(index).ok()),
        None => refuse(format!("expected handle: {name}")),
    }
}

fn handle_json(value: Handle) -> Value {
    value.map_or(Value::Null, Value::from)
}

/// A listener slot: `null`, or one of the adapter's two distinct (never called) handlers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Label {
    A,
    B,
}

type Callback = Option<Label>;

fn callback(value: &Value, name: &str) -> Result<Callback> {
    match value {
        Value::Null => Ok(None),
        Value::String(text) if text == "a" => Ok(Some(Label::A)),
        Value::String(text) if text == "b" => Ok(Some(Label::B)),
        _ => refuse(format!("expected callback: {name}")),
    }
}

fn callback_json(value: Callback) -> Value {
    match value {
        None => Value::Null,
        Some(Label::A) => "a".into(),
        Some(Label::B) => "b".into(),
    }
}

/// The scripted libwayland-client: every call is recorded, and the values it returns come
/// from the request.
struct Recording {
    version: u32,
    user_data: Handle,
    returns: Handle,
    listener_result: i32,
    calls: Vec<Value>,
}

impl Recording {
    fn decode(value: &Value) -> Result<Self> {
        check_keys(
            value,
            &["version", "user_data", "returns", "listener_result"],
            "host",
        )?;
        Ok(Self {
            version: unsigned32(&value["version"], "host.version")?,
            user_data: handle(&value["user_data"], "host.user_data")?,
            returns: handle(&value["returns"], "host.returns")?,
            listener_result: signed32(&value["listener_result"], "host.listener_result")?,
            calls: Vec::new(),
        })
    }
}

fn argument_json(argument: &Argument<Handle>) -> Value {
    match *argument {
        Argument::NewId => json!(["new_id", null]),
        Argument::Object(value) => json!(["object", handle_json(value)]),
        Argument::Uint(value) => json!(["uint", value]),
        Argument::Fixed(value) => json!(["fixed", value]),
    }
}

impl WaylandClient for Recording {
    type Proxy = Handle;
    type UserData = Handle;
    type Callback = Callback;

    fn wl_proxy_set_user_data(&mut self, proxy: Handle, user_data: Handle) -> WaylandResult<()> {
        self.calls.push(object(vec![
            ("function", pc::upstream::WL_PROXY_SET_USER_DATA.into()),
            ("proxy", handle_json(proxy)),
            ("user_data", handle_json(user_data)),
        ]));
        Ok(())
    }

    fn wl_proxy_get_user_data(&mut self, proxy: Handle) -> WaylandResult<Handle> {
        self.calls.push(object(vec![
            ("function", pc::upstream::WL_PROXY_GET_USER_DATA.into()),
            ("proxy", handle_json(proxy)),
        ]));
        Ok(self.user_data)
    }

    fn wl_proxy_get_version(&mut self, proxy: Handle) -> WaylandResult<u32> {
        self.calls.push(object(vec![
            ("function", pc::upstream::WL_PROXY_GET_VERSION.into()),
            ("proxy", handle_json(proxy)),
        ]));
        Ok(self.version)
    }

    fn wl_proxy_marshal_flags(
        &mut self,
        proxy: Handle,
        opcode: u32,
        interface: Option<InterfaceSymbol>,
        version: u32,
        flags: u32,
        args: &[Argument<Handle>],
    ) -> WaylandResult<Handle> {
        self.calls.push(object(vec![
            ("function", pc::upstream::WL_PROXY_MARSHAL_FLAGS.into()),
            ("proxy", handle_json(proxy)),
            ("opcode", opcode.into()),
            (
                "interface",
                interface.map_or(Value::Null, |i| i.symbol().into()),
            ),
            ("version", version.into()),
            ("flags", flags.into()),
            ("args", args.iter().map(argument_json).collect()),
        ]));
        Ok(self.returns)
    }

    fn wl_proxy_add_listener(
        &mut self,
        proxy: Handle,
        implementation: Option<&[Callback]>,
        data: Handle,
    ) -> WaylandResult<i32> {
        // A null implementation (null listener pointer) is recorded as null, not as its slots.
        self.calls.push(object(vec![
            ("function", pc::upstream::WL_PROXY_ADD_LISTENER.into()),
            ("proxy", handle_json(proxy)),
            (
                "implementation",
                implementation.map_or(Value::Null, |slots| {
                    slots.iter().copied().map(callback_json).collect()
                }),
            ),
            ("data", handle_json(data)),
        ]));
        Ok(self.listener_result)
    }
}

// ---------------------------------------------------------------------------------------------
// Tables and constants.

/// Number of arguments in a signature: every character but the since-version digits and `?`.
fn argument_count(signature: &str) -> usize {
    signature
        .bytes()
        .filter(|b| !b.is_ascii_digit() && *b != b'?')
        .count()
}

fn message_json(message: &WlMessage) -> Result<Value> {
    let count = argument_count(message.signature);
    let Some(types) = message.types().and_then(|t| t.get(..count)) else {
        return Err(Refusal::Input("types outside the types array".into()));
    };
    Ok(object(vec![
        ("name", message.name.into()),
        ("signature", message.signature.into()),
        ("types_offset", message.types_offset.into()),
        (
            "types",
            types
                .iter()
                .map(|t| t.map_or(Value::Null, |s| s.symbol().into()))
                .collect(),
        ),
    ]))
}

fn messages_json(messages: Option<&'static [WlMessage]>) -> Result<Value> {
    match messages {
        None => Ok(Value::Null),
        Some(list) => list
            .iter()
            .map(message_json)
            .collect::<Result<Vec<_>>>()
            .map(Value::Array),
    }
}

fn interface_json(symbol: InterfaceSymbol, interface: &WlInterface) -> Result<Value> {
    Ok(object(vec![
        ("symbol", symbol.symbol().into()),
        ("name", interface.name.into()),
        ("version", interface.version.into()),
        ("method_count", interface.method_count.into()),
        ("methods", messages_json(interface.methods)?),
        ("event_count", interface.event_count.into()),
        ("events", messages_json(interface.events)?),
    ]))
}

fn tables() -> Result<Value> {
    let mut interfaces = Vec::new();
    for symbol in [
        InterfaceSymbol::ZwpPointerConstraintsV1,
        InterfaceSymbol::ZwpLockedPointerV1,
        InterfaceSymbol::ZwpConfinedPointerV1,
    ] {
        let Some(interface) = symbol.definition() else {
            return Err(Refusal::Input("interface without a definition".into()));
        };
        interfaces.push(interface_json(symbol, interface)?);
    }
    Ok(json!({ "interfaces": interfaces }))
}

fn constants() -> Value {
    use ZwpPointerConstraintsV1Lifetime as L;
    let enums = vec![
        (
            "ZWP_POINTER_CONSTRAINTS_V1_ERROR_ALREADY_CONSTRAINED",
            ZwpPointerConstraintsV1Error::AlreadyConstrained
                .value()
                .into(),
        ),
        (
            "ZWP_POINTER_CONSTRAINTS_V1_LIFETIME_ONESHOT",
            L::Oneshot.value().into(),
        ),
        (
            "ZWP_POINTER_CONSTRAINTS_V1_LIFETIME_PERSISTENT",
            L::Persistent.value().into(),
        ),
    ];
    let macros: Vec<(&str, Value)> = vec![
        (
            "ZWP_POINTER_CONSTRAINTS_V1_DESTROY",
            pc::ZWP_POINTER_CONSTRAINTS_V1_DESTROY.into(),
        ),
        (
            "ZWP_POINTER_CONSTRAINTS_V1_LOCK_POINTER",
            pc::ZWP_POINTER_CONSTRAINTS_V1_LOCK_POINTER.into(),
        ),
        (
            "ZWP_POINTER_CONSTRAINTS_V1_CONFINE_POINTER",
            pc::ZWP_POINTER_CONSTRAINTS_V1_CONFINE_POINTER.into(),
        ),
        (
            "ZWP_POINTER_CONSTRAINTS_V1_DESTROY_SINCE_VERSION",
            pc::ZWP_POINTER_CONSTRAINTS_V1_DESTROY_SINCE_VERSION.into(),
        ),
        (
            "ZWP_POINTER_CONSTRAINTS_V1_LOCK_POINTER_SINCE_VERSION",
            pc::ZWP_POINTER_CONSTRAINTS_V1_LOCK_POINTER_SINCE_VERSION.into(),
        ),
        (
            "ZWP_POINTER_CONSTRAINTS_V1_CONFINE_POINTER_SINCE_VERSION",
            pc::ZWP_POINTER_CONSTRAINTS_V1_CONFINE_POINTER_SINCE_VERSION.into(),
        ),
        (
            "ZWP_LOCKED_POINTER_V1_DESTROY",
            pc::ZWP_LOCKED_POINTER_V1_DESTROY.into(),
        ),
        (
            "ZWP_LOCKED_POINTER_V1_SET_CURSOR_POSITION_HINT",
            pc::ZWP_LOCKED_POINTER_V1_SET_CURSOR_POSITION_HINT.into(),
        ),
        (
            "ZWP_LOCKED_POINTER_V1_SET_REGION",
            pc::ZWP_LOCKED_POINTER_V1_SET_REGION.into(),
        ),
        (
            "ZWP_LOCKED_POINTER_V1_LOCKED_SINCE_VERSION",
            pc::ZWP_LOCKED_POINTER_V1_LOCKED_SINCE_VERSION.into(),
        ),
        (
            "ZWP_LOCKED_POINTER_V1_UNLOCKED_SINCE_VERSION",
            pc::ZWP_LOCKED_POINTER_V1_UNLOCKED_SINCE_VERSION.into(),
        ),
        (
            "ZWP_LOCKED_POINTER_V1_DESTROY_SINCE_VERSION",
            pc::ZWP_LOCKED_POINTER_V1_DESTROY_SINCE_VERSION.into(),
        ),
        (
            "ZWP_LOCKED_POINTER_V1_SET_CURSOR_POSITION_HINT_SINCE_VERSION",
            pc::ZWP_LOCKED_POINTER_V1_SET_CURSOR_POSITION_HINT_SINCE_VERSION.into(),
        ),
        (
            "ZWP_LOCKED_POINTER_V1_SET_REGION_SINCE_VERSION",
            pc::ZWP_LOCKED_POINTER_V1_SET_REGION_SINCE_VERSION.into(),
        ),
        (
            "ZWP_CONFINED_POINTER_V1_DESTROY",
            pc::ZWP_CONFINED_POINTER_V1_DESTROY.into(),
        ),
        (
            "ZWP_CONFINED_POINTER_V1_SET_REGION",
            pc::ZWP_CONFINED_POINTER_V1_SET_REGION.into(),
        ),
        (
            "ZWP_CONFINED_POINTER_V1_CONFINED_SINCE_VERSION",
            pc::ZWP_CONFINED_POINTER_V1_CONFINED_SINCE_VERSION.into(),
        ),
        (
            "ZWP_CONFINED_POINTER_V1_UNCONFINED_SINCE_VERSION",
            pc::ZWP_CONFINED_POINTER_V1_UNCONFINED_SINCE_VERSION.into(),
        ),
        (
            "ZWP_CONFINED_POINTER_V1_DESTROY_SINCE_VERSION",
            pc::ZWP_CONFINED_POINTER_V1_DESTROY_SINCE_VERSION.into(),
        ),
        (
            "ZWP_CONFINED_POINTER_V1_SET_REGION_SINCE_VERSION",
            pc::ZWP_CONFINED_POINTER_V1_SET_REGION_SINCE_VERSION.into(),
        ),
    ];
    object(vec![("enums", object(enums)), ("macros", object(macros))])
}

// ---------------------------------------------------------------------------------------------
// Wrapper operations.

/// The wrapper operations (each named after its C function) and the request fields after `op`,
/// in decoding order; `host` follows them.
const WRAPPERS: &[(&str, &[&str])] = &[
    (
        "zwp_pointer_constraints_v1_set_user_data",
        &["proxy", "user_data"],
    ),
    ("zwp_pointer_constraints_v1_get_user_data", &["proxy"]),
    ("zwp_pointer_constraints_v1_get_version", &["proxy"]),
    ("zwp_pointer_constraints_v1_destroy", &["proxy"]),
    (
        "zwp_pointer_constraints_v1_lock_pointer",
        &["proxy", "surface", "pointer", "region", "lifetime"],
    ),
    (
        "zwp_pointer_constraints_v1_confine_pointer",
        &["proxy", "surface", "pointer", "region", "lifetime"],
    ),
    (
        "zwp_locked_pointer_v1_add_listener",
        &["proxy", "listener", "data"],
    ),
    (
        "zwp_locked_pointer_v1_set_user_data",
        &["proxy", "user_data"],
    ),
    ("zwp_locked_pointer_v1_get_user_data", &["proxy"]),
    ("zwp_locked_pointer_v1_get_version", &["proxy"]),
    ("zwp_locked_pointer_v1_destroy", &["proxy"]),
    (
        "zwp_locked_pointer_v1_set_cursor_position_hint",
        &["proxy", "surface_x", "surface_y"],
    ),
    ("zwp_locked_pointer_v1_set_region", &["proxy", "region"]),
    (
        "zwp_confined_pointer_v1_add_listener",
        &["proxy", "listener", "data"],
    ),
    (
        "zwp_confined_pointer_v1_set_user_data",
        &["proxy", "user_data"],
    ),
    ("zwp_confined_pointer_v1_get_user_data", &["proxy"]),
    ("zwp_confined_pointer_v1_get_version", &["proxy"]),
    ("zwp_confined_pointer_v1_destroy", &["proxy"]),
    ("zwp_confined_pointer_v1_set_region", &["proxy", "region"]),
];

/// Decoded wrapper fields, in decoding order.
struct Fields<'a> {
    input: &'a Value,
}

impl Fields<'_> {
    fn handle(&self, name: &str) -> Result<Handle> {
        handle(member(self.input, name)?, name)
    }

    /// The listener pointer: `null` is the null pointer (`None`), otherwise its two slots.
    fn listener(&self, slots: [&str; 2]) -> Result<Option<[Callback; 2]>> {
        let value = member(self.input, "listener")?;
        if value.is_null() {
            return Ok(None);
        }
        check_keys(value, &slots, "listener")?;
        let first = callback(&value[slots[0]], &format!("listener.{}", slots[0]))?;
        let second = callback(&value[slots[1]], &format!("listener.{}", slots[1]))?;
        Ok(Some([first, second]))
    }
}

fn returned(value: Value, calls: Vec<Value>) -> Value {
    json!({"calls": calls, "returned": value})
}

fn void(calls: Vec<Value>) -> Value {
    json!({ "calls": calls })
}

fn wrapper(op: &str, fields: &[&str], input: &Value) -> Result<Value> {
    let mut keys = vec!["op"];
    keys.extend_from_slice(fields);
    keys.push("host");
    check_keys(input, &keys, "")?;
    let f = Fields { input };
    let proxy = f.handle("proxy")?;

    // Every field is decoded, in order, before the host script.
    enum Args {
        None,
        UserData(Handle),
        Constrain(Handle, Handle, Handle, u32),
        Hint(i32, i32),
        Region(Handle),
        Listener(Option<[Callback; 2]>, Handle),
    }
    let args = match fields.get(1).copied() {
        None => Args::None,
        Some("user_data") => Args::UserData(f.handle("user_data")?),
        Some("surface") => Args::Constrain(
            f.handle("surface")?,
            f.handle("pointer")?,
            f.handle("region")?,
            unsigned32(member(input, "lifetime")?, "lifetime")?,
        ),
        Some("surface_x") => Args::Hint(
            signed32(member(input, "surface_x")?, "surface_x")?,
            signed32(member(input, "surface_y")?, "surface_y")?,
        ),
        Some("region") => Args::Region(f.handle("region")?),
        Some("listener") => {
            let slots = if op.starts_with("zwp_locked") {
                ["locked", "unlocked"]
            } else {
                ["confined", "unconfined"]
            };
            Args::Listener(f.listener(slots)?, f.handle("data")?)
        }
        Some(_) => return refuse("unknown operation"),
    };
    let mut host = Recording::decode(member(input, "host")?)?;
    let h = &mut host;

    let value = match (op, args) {
        ("zwp_pointer_constraints_v1_set_user_data", Args::UserData(u)) => {
            pc::zwp_pointer_constraints_v1_set_user_data(h, ZwpPointerConstraintsV1(proxy), u)?;
            None
        }
        ("zwp_pointer_constraints_v1_get_user_data", Args::None) => Some(handle_json(
            pc::zwp_pointer_constraints_v1_get_user_data(h, ZwpPointerConstraintsV1(proxy))?,
        )),
        ("zwp_pointer_constraints_v1_get_version", Args::None) => Some(Value::from(
            pc::zwp_pointer_constraints_v1_get_version(h, ZwpPointerConstraintsV1(proxy))?,
        )),
        ("zwp_pointer_constraints_v1_destroy", Args::None) => {
            pc::zwp_pointer_constraints_v1_destroy(h, ZwpPointerConstraintsV1(proxy))?;
            None
        }
        ("zwp_pointer_constraints_v1_lock_pointer", Args::Constrain(s, p, r, l)) => {
            let locked = pc::zwp_pointer_constraints_v1_lock_pointer(
                h,
                ZwpPointerConstraintsV1(proxy),
                WlSurface(s),
                WlPointer(p),
                WlRegion(r),
                l,
            )?;
            Some(handle_json(locked.0))
        }
        ("zwp_pointer_constraints_v1_confine_pointer", Args::Constrain(s, p, r, l)) => {
            let confined = pc::zwp_pointer_constraints_v1_confine_pointer(
                h,
                ZwpPointerConstraintsV1(proxy),
                WlSurface(s),
                WlPointer(p),
                WlRegion(r),
                l,
            )?;
            Some(handle_json(confined.0))
        }
        ("zwp_locked_pointer_v1_add_listener", Args::Listener(slots, data)) => {
            let listener = slots.map(|[a, b]| ZwpLockedPointerV1Listener {
                locked: a,
                unlocked: b,
            });
            Some(Value::from(pc::zwp_locked_pointer_v1_add_listener(
                h,
                ZwpLockedPointerV1(proxy),
                listener.as_ref(),
                data,
            )?))
        }
        ("zwp_locked_pointer_v1_set_user_data", Args::UserData(u)) => {
            pc::zwp_locked_pointer_v1_set_user_data(h, ZwpLockedPointerV1(proxy), u)?;
            None
        }
        ("zwp_locked_pointer_v1_get_user_data", Args::None) => Some(handle_json(
            pc::zwp_locked_pointer_v1_get_user_data(h, ZwpLockedPointerV1(proxy))?,
        )),
        ("zwp_locked_pointer_v1_get_version", Args::None) => Some(Value::from(
            pc::zwp_locked_pointer_v1_get_version(h, ZwpLockedPointerV1(proxy))?,
        )),
        ("zwp_locked_pointer_v1_destroy", Args::None) => {
            pc::zwp_locked_pointer_v1_destroy(h, ZwpLockedPointerV1(proxy))?;
            None
        }
        ("zwp_locked_pointer_v1_set_cursor_position_hint", Args::Hint(x, y)) => {
            pc::zwp_locked_pointer_v1_set_cursor_position_hint(h, ZwpLockedPointerV1(proxy), x, y)?;
            None
        }
        ("zwp_locked_pointer_v1_set_region", Args::Region(r)) => {
            pc::zwp_locked_pointer_v1_set_region(h, ZwpLockedPointerV1(proxy), WlRegion(r))?;
            None
        }
        ("zwp_confined_pointer_v1_add_listener", Args::Listener(slots, data)) => {
            let listener = slots.map(|[a, b]| ZwpConfinedPointerV1Listener {
                confined: a,
                unconfined: b,
            });
            Some(Value::from(pc::zwp_confined_pointer_v1_add_listener(
                h,
                ZwpConfinedPointerV1(proxy),
                listener.as_ref(),
                data,
            )?))
        }
        ("zwp_confined_pointer_v1_set_user_data", Args::UserData(u)) => {
            pc::zwp_confined_pointer_v1_set_user_data(h, ZwpConfinedPointerV1(proxy), u)?;
            None
        }
        ("zwp_confined_pointer_v1_get_user_data", Args::None) => Some(handle_json(
            pc::zwp_confined_pointer_v1_get_user_data(h, ZwpConfinedPointerV1(proxy))?,
        )),
        ("zwp_confined_pointer_v1_get_version", Args::None) => Some(Value::from(
            pc::zwp_confined_pointer_v1_get_version(h, ZwpConfinedPointerV1(proxy))?,
        )),
        ("zwp_confined_pointer_v1_destroy", Args::None) => {
            pc::zwp_confined_pointer_v1_destroy(h, ZwpConfinedPointerV1(proxy))?;
            None
        }
        ("zwp_confined_pointer_v1_set_region", Args::Region(r)) => {
            pc::zwp_confined_pointer_v1_set_region(h, ZwpConfinedPointerV1(proxy), WlRegion(r))?;
            None
        }
        _ => return refuse("unknown operation"),
    };
    Ok(match value {
        Some(value) => returned(value, host.calls),
        None => void(host.calls),
    })
}

/// Run one request's `input`.
pub fn run(input: &Value) -> Result<Value> {
    let Some(op) = input.get("op").and_then(Value::as_str) else {
        return refuse("expected string: op");
    };
    match op {
        "tables" => {
            check_keys(input, &["op"], "")?;
            tables()
        }
        "constants" => {
            check_keys(input, &["op"], "")?;
            Ok(constants())
        }
        _ => match WRAPPERS.iter().find(|(name, _)| *name == op) {
            Some((name, fields)) => wrapper(name, fields, input),
            None => refuse("unknown operation"),
        },
    }
}
