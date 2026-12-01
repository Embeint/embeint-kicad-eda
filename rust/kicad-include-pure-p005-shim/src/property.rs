// SPDX-License-Identifier: GPL-3.0-or-later
//! The `property` request: a program over heap `PROPERTY_HOLDER` and `PROPERTY_MIXIN` objects,
//! mirroring `PropertyStep` of `port/oracle/shims/include_pure_p005.cpp`. A step on a deleted
//! object, `SafeCast`/`SafeDelete` of a mixin and `SafeDelete` of a mixin's holder are undefined
//! and refused. The "counted" value type ([`Counted`], the adapter's `COUNTED`) counts its copy
//! constructions in a per-request counter, which the "copies" step reads and resets.

use crate::{
    at, boolean, bytes, double, field, float, hex, hex_bytes, hex_f32, int, int64, keys, list,
    string, unsigned, Error, Res, UNDEFINED,
};
use kicad_include_pure_p005::property_holder::{PropertyHolder, PropertyMixin};
use kicad_include_pure_p005::std_any::{
    any_cast_ref, AnyAssign, AnyValue, CStrPtr, CopyConstructible, StdAny, StdString, StdType, Void,
};
use serde_json::{json, Value};
use std::cell::Cell;
use std::rc::Rc;

/// The copy count of a request's "counted" values.
type Copies = Rc<Cell<u64>>;

/// `COUNTED` of the adapter: an `int` whose copy constructor increments the request's counter
/// (its move constructor is defaulted, which a Rust move is).
struct Counted {
    value: i32,
    copies: Copies,
}

impl StdType for Counted {
    /// `typeid( include_pure_p005::COUNTED )`.
    const TYPE_NAME: &'static [u8] = b"N17include_pure_p0057COUNTEDE";
}

impl CopyConstructible for Counted {
    /// `COUNTED( const COUNTED& )`: `++*copies`.
    fn copy(&self) -> kicad_include_pure_p005::Result<Self> {
        self.copies.set(self.copies.get().wrapping_add(1));
        Ok(Self {
            value: self.value,
            copies: self.copies.clone(),
        })
    }
}

impl AnyValue for Counted {}

impl AnyAssign for Counted {
    /// `any = COUNTED&&`: the value is moved into the `std::any`.
    fn assign_to(self, target: &mut StdAny) -> kicad_include_pure_p005::Result<()> {
        *target = StdAny::from_value(self);
        Ok(())
    }
}

/// The value types of the property requests.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Vt {
    Bool,
    Int,
    Unsigned,
    LongLong,
    Double,
    Float,
    String,
    CStr,
    Any,
    Void,
    Counted,
}

fn type_of(name: &Value, allow_void: bool) -> Res<Vt> {
    Ok(match string(name)? {
        "bool" => Vt::Bool,
        "int" => Vt::Int,
        "unsigned" => Vt::Unsigned,
        "long long" => Vt::LongLong,
        "double" => Vt::Double,
        "float" => Vt::Float,
        "string" => Vt::String,
        "cstr" => Vt::CStr,
        "any" => Vt::Any,
        "void" if allow_void => Vt::Void,
        "counted" => Vt::Counted,
        _ => return Err("unknown type".into()),
    })
}

/// A parsed value of a request.
enum Typed {
    Bool(bool),
    Int(i32),
    Unsigned(u32),
    LongLong(i64),
    Double(f64),
    Float(f32),
    String(StdString),
    CStr(CStrPtr),
    Any(StdAny),
    Counted(Counted),
}

fn parse_typed(kind: Vt, v: &Value, copies: &Copies) -> Res<Typed> {
    Ok(match kind {
        Vt::Bool => Typed::Bool(boolean(v)?),
        Vt::Int => Typed::Int(int(v)?),
        Vt::Unsigned => Typed::Unsigned(unsigned(v)?),
        Vt::LongLong => Typed::LongLong(int64(v)?),
        Vt::Double => Typed::Double(double(v)?),
        Vt::Float => Typed::Float(float(v)?),
        Vt::String => Typed::String(StdString::from_bytes(&bytes(v)?)?),
        Vt::CStr => Typed::CStr(CStrPtr::from_bytes(&bytes(v)?)?),
        Vt::Counted => Typed::Counted(Counted {
            value: int(v)?,
            copies: copies.clone(),
        }),
        Vt::Any | Vt::Void => {
            // std::any: null or a typed non-any value.
            if v.is_null() {
                return Ok(Typed::Any(StdAny::new()));
            }
            keys(v, &["type", "v"])?;
            let inner = type_of(at(v, "type"), false)?;
            if inner == Vt::Any {
                return Err("unknown type".into());
            }
            Typed::Any(match parse_typed(inner, at(v, "v"), copies)? {
                Typed::Bool(x) => StdAny::from_value(x),
                Typed::Int(x) => StdAny::from_value(x),
                Typed::Unsigned(x) => StdAny::from_value(x),
                Typed::LongLong(x) => StdAny::from_value(x),
                Typed::Double(x) => StdAny::from_value(x),
                Typed::Float(x) => StdAny::from_value(x),
                Typed::String(x) => StdAny::from_value(x),
                Typed::CStr(x) => StdAny::from_value(x),
                Typed::Any(x) => x,
                Typed::Counted(x) => StdAny::from_value(x),
            })
        }
    })
}

/// `{"type": name, "v": value}`.
fn with_value(v: &Value, copies: &Copies) -> Res<Typed> {
    keys(v, &["type", "v"])?;
    let kind = type_of(at(v, "type"), false)?;
    parse_typed(kind, at(v, "v"), copies)
}

fn encode_any(value: &StdAny) -> Res<Value> {
    if !value.has_value() {
        return Ok(Value::Null);
    }
    if let Some(x) = any_cast_ref::<bool>(value)? {
        return Ok(encode(&Typed::Bool(*x)));
    }
    if let Some(x) = any_cast_ref::<i32>(value)? {
        return Ok(encode(&Typed::Int(*x)));
    }
    if let Some(x) = any_cast_ref::<u32>(value)? {
        return Ok(encode(&Typed::Unsigned(*x)));
    }
    if let Some(x) = any_cast_ref::<i64>(value)? {
        return Ok(encode(&Typed::LongLong(*x)));
    }
    if let Some(x) = any_cast_ref::<f64>(value)? {
        return Ok(encode(&Typed::Double(*x)));
    }
    if let Some(x) = any_cast_ref::<f32>(value)? {
        return Ok(encode(&Typed::Float(*x)));
    }
    if let Some(x) = any_cast_ref::<StdString>(value)? {
        return Ok(json!({"type": "string", "v": hex_bytes(&x.0)}));
    }
    if let Some(x) = any_cast_ref::<CStrPtr>(value)? {
        return Ok(json!({"type": "cstr", "v": hex_bytes(&x.0)}));
    }
    if let Some(x) = any_cast_ref::<Counted>(value)? {
        return Ok(json!({"type": "counted", "v": x.value}));
    }
    Err(Error::Execution("a std::any of an unknown type".into()))
}

fn encode(value: &Typed) -> Value {
    match value {
        Typed::Bool(v) => json!({"type": "bool", "v": v}),
        Typed::Int(v) => json!({"type": "int", "v": v}),
        Typed::Unsigned(v) => json!({"type": "unsigned", "v": v}),
        Typed::LongLong(v) => json!({"type": "long long", "v": v}),
        Typed::Double(v) => json!({"type": "double", "v": hex(*v)}),
        Typed::Float(v) => json!({"type": "float", "v": hex_f32(*v)}),
        Typed::String(v) => json!({"type": "string", "v": hex_bytes(&v.0)}),
        Typed::CStr(v) => json!({"type": "cstr", "v": hex_bytes(&v.0)}),
        Typed::Counted(v) => json!({"type": "counted", "v": v.value}),
        Typed::Any(v) => match encode_any(v) {
            Ok(inner) => json!({"type": "any", "v": inner}),
            Err(_) => Value::Null,
        },
    }
}

fn encode_checked(value: &Typed) -> Res<Value> {
    if let Typed::Any(v) = value {
        return Ok(json!({"type": "any", "v": encode_any(v)?}));
    }
    Ok(encode(value))
}

/// The operations a value type supports, monomorphised.
trait Holderish {
    fn set<T: AnyAssign>(&mut self, key: &[u8], value: T) -> Res<Value>;
    fn get<T: StdType + CopyConstructible>(&self, key: &[u8]) -> Res<Option<T>>;
    fn get_or<T: StdType + CopyConstructible>(&self, key: &[u8], default: T) -> Res<T>;
}

/// Store a typed value (`SetProperty` / `SetTypedProperty`, which only forwards).
fn set_typed<H: Holderish>(holder: &mut H, key: &[u8], value: Typed) -> Res<Value> {
    match value {
        Typed::Bool(v) => holder.set(key, v),
        Typed::Int(v) => holder.set(key, v),
        Typed::Unsigned(v) => holder.set(key, v),
        Typed::LongLong(v) => holder.set(key, v),
        Typed::Double(v) => holder.set(key, v),
        Typed::Float(v) => holder.set(key, v),
        Typed::String(v) => holder.set(key, v),
        Typed::CStr(v) => holder.set(key, v),
        Typed::Any(v) => holder.set(key, v),
        Typed::Counted(v) => holder.set(key, v),
    }
}

fn get_typed<H: Holderish>(holder: &H, key: &[u8], kind: Vt) -> Res<Value> {
    let found = match kind {
        Vt::Bool => holder.get::<bool>(key)?.map(Typed::Bool),
        Vt::Int => holder.get::<i32>(key)?.map(Typed::Int),
        Vt::Unsigned => holder.get::<u32>(key)?.map(Typed::Unsigned),
        Vt::LongLong => holder.get::<i64>(key)?.map(Typed::LongLong),
        Vt::Double => holder.get::<f64>(key)?.map(Typed::Double),
        Vt::Float => holder.get::<f32>(key)?.map(Typed::Float),
        Vt::String => holder.get::<StdString>(key)?.map(Typed::String),
        Vt::CStr => holder.get::<CStrPtr>(key)?.map(Typed::CStr),
        Vt::Any | Vt::Void => holder.get::<StdAny>(key)?.map(Typed::Any),
        Vt::Counted => holder.get::<Counted>(key)?.map(Typed::Counted),
    };
    match found {
        Some(value) => encode_checked(&value),
        None => Ok(Value::Null),
    }
}

fn get_or_typed<H: Holderish>(holder: &H, key: &[u8], default: Typed) -> Res<Value> {
    let value = match default {
        Typed::Bool(v) => Typed::Bool(holder.get_or(key, v)?),
        Typed::Int(v) => Typed::Int(holder.get_or(key, v)?),
        Typed::Unsigned(v) => Typed::Unsigned(holder.get_or(key, v)?),
        Typed::LongLong(v) => Typed::LongLong(holder.get_or(key, v)?),
        Typed::Double(v) => Typed::Double(holder.get_or(key, v)?),
        Typed::Float(v) => Typed::Float(holder.get_or(key, v)?),
        Typed::String(v) => Typed::String(holder.get_or(key, v)?),
        Typed::CStr(v) => Typed::CStr(holder.get_or(key, v)?),
        Typed::Any(v) => Typed::Any(holder.get_or(key, v)?),
        Typed::Counted(v) => Typed::Counted(holder.get_or(key, v)?),
    };
    encode_checked(&value)
}

/// `HasPropertyOfType<T>` on a holder.
fn holder_has_type(holder: &PropertyHolder, key: &[u8], kind: Vt) -> Res<bool> {
    Ok(match kind {
        Vt::Bool => holder.has_property_of_type::<bool>(key)?,
        Vt::Int => holder.has_property_of_type::<i32>(key)?,
        Vt::Unsigned => holder.has_property_of_type::<u32>(key)?,
        Vt::LongLong => holder.has_property_of_type::<i64>(key)?,
        Vt::Double => holder.has_property_of_type::<f64>(key)?,
        Vt::Float => holder.has_property_of_type::<f32>(key)?,
        Vt::String => holder.has_property_of_type::<StdString>(key)?,
        Vt::CStr => holder.has_property_of_type::<CStrPtr>(key)?,
        Vt::Any => holder.has_property_of_type::<StdAny>(key)?,
        Vt::Void => holder.has_property_of_type::<Void>(key)?,
        Vt::Counted => holder.has_property_of_type::<Counted>(key)?,
    })
}

/// `HasPropertyOfType<T>` on a mixin.
fn mixin_has_type(mixin: &PropertyMixin, key: &[u8], kind: Vt) -> Res<bool> {
    Ok(match kind {
        Vt::Bool => mixin.has_property_of_type::<bool>(key)?,
        Vt::Int => mixin.has_property_of_type::<i32>(key)?,
        Vt::Unsigned => mixin.has_property_of_type::<u32>(key)?,
        Vt::LongLong => mixin.has_property_of_type::<i64>(key)?,
        Vt::Double => mixin.has_property_of_type::<f64>(key)?,
        Vt::Float => mixin.has_property_of_type::<f32>(key)?,
        Vt::String => mixin.has_property_of_type::<StdString>(key)?,
        Vt::CStr => mixin.has_property_of_type::<CStrPtr>(key)?,
        Vt::Any => mixin.has_property_of_type::<StdAny>(key)?,
        Vt::Void => mixin.has_property_of_type::<Void>(key)?,
        Vt::Counted => mixin.has_property_of_type::<Counted>(key)?,
    })
}

/// A holder reached mutably, for `SetProperty`.
struct HolderSet<'a>(&'a mut PropertyHolder);
/// A holder reached through `SetTypedProperty`.
struct HolderSetTyped<'a>(&'a mut PropertyHolder);
/// A holder read.
struct HolderRead<'a>(&'a PropertyHolder);

impl Holderish for HolderSet<'_> {
    fn set<T: AnyAssign>(&mut self, key: &[u8], value: T) -> Res<Value> {
        Ok(json!({"r": self.0.set_property(key, value)?}))
    }
    fn get<T: StdType + CopyConstructible>(&self, key: &[u8]) -> Res<Option<T>> {
        Ok(self.0.get_property::<T>(key)?)
    }
    fn get_or<T: StdType + CopyConstructible>(&self, key: &[u8], default: T) -> Res<T> {
        Ok(self.0.get_property_or(key, default)?)
    }
}

impl Holderish for HolderSetTyped<'_> {
    fn set<T: AnyAssign>(&mut self, key: &[u8], value: T) -> Res<Value> {
        // The concept holds for every value type of the requests.
        Ok(json!({"r": self.0.set_property(key, value)?}))
    }
    fn get<T: StdType + CopyConstructible>(&self, key: &[u8]) -> Res<Option<T>> {
        Ok(self.0.get_property::<T>(key)?)
    }
    fn get_or<T: StdType + CopyConstructible>(&self, key: &[u8], default: T) -> Res<T> {
        Ok(self.0.get_property_or(key, default)?)
    }
}

impl Holderish for HolderRead<'_> {
    fn set<T: AnyAssign>(&mut self, _: &[u8], _: T) -> Res<Value> {
        Err("const holder".into())
    }
    fn get<T: StdType + CopyConstructible>(&self, key: &[u8]) -> Res<Option<T>> {
        Ok(self.0.get_property::<T>(key)?)
    }
    fn get_or<T: StdType + CopyConstructible>(&self, key: &[u8], default: T) -> Res<T> {
        Ok(self.0.get_property_or(key, default)?)
    }
}

/// A mixin's convenience members.
struct MixinOps<'a>(&'a mut PropertyMixin);

impl Holderish for MixinOps<'_> {
    fn set<T: AnyAssign>(&mut self, key: &[u8], value: T) -> Res<Value> {
        self.0.set_property(key, value)?;
        Ok(json!({}))
    }
    fn get<T: StdType + CopyConstructible>(&self, key: &[u8]) -> Res<Option<T>> {
        Ok(self.0.get_property::<T>(key)?)
    }
    fn get_or<T: StdType + CopyConstructible>(&self, key: &[u8], default: T) -> Res<T> {
        Ok(self.0.get_property_or(key, default)?)
    }
}

struct Slot {
    mixin: bool,
    holder: Option<Box<PropertyHolder>>,
    mixin_object: Option<Box<PropertyMixin>>,
    alive: bool,
}

impl Slot {
    fn holder(holder: PropertyHolder) -> Self {
        Self {
            mixin: false,
            holder: Some(Box::new(holder)),
            mixin_object: None,
            alive: true,
        }
    }
    fn mixin(mixin: PropertyMixin) -> Self {
        Self {
            mixin: true,
            holder: None,
            mixin_object: Some(Box::new(mixin)),
            alive: true,
        }
    }
    fn holder_ref(&self) -> Res<&PropertyHolder> {
        self.holder.as_deref().ok_or_else(missing)
    }
    fn holder_mut(&mut self) -> Res<&mut PropertyHolder> {
        self.holder.as_deref_mut().ok_or_else(missing)
    }
    fn mixin_ref(&self) -> Res<&PropertyMixin> {
        self.mixin_object.as_deref().ok_or_else(missing)
    }
    fn mixin_mut(&mut self) -> Res<&mut PropertyMixin> {
        self.mixin_object.as_deref_mut().ok_or_else(missing)
    }
}

fn missing() -> Error {
    Error::Execution("slot object missing".into())
}

fn live(slots: &[Slot], index: &Value) -> Res<usize> {
    let index = int64(index)?;
    let index = usize::try_from(index).map_err(|_| "no such slot")?;
    let slot = slots.get(index).ok_or("no such slot")?;
    if !slot.alive {
        return Err(UNDEFINED.into());
    }
    Ok(index)
}

fn slot_at(slots: &mut [Slot], index: usize) -> Res<&mut Slot> {
    slots.get_mut(index).ok_or_else(missing)
}

/// Two distinct slots, mutably.
fn pair(slots: &mut [Slot], a: usize, b: usize) -> Res<(&mut Slot, &mut Slot)> {
    if a < b {
        let (left, right) = slots.split_at_mut(b);
        Ok((
            left.get_mut(a).ok_or_else(missing)?,
            right.get_mut(0).ok_or_else(missing)?,
        ))
    } else {
        let (left, right) = slots.split_at_mut(a);
        let second = left.get_mut(b).ok_or_else(missing)?;
        Ok((right.get_mut(0).ok_or_else(missing)?, second))
    }
}

fn writable(holder: Option<&mut PropertyHolder>) -> Res<&mut PropertyHolder> {
    holder.ok_or_else(|| "const holder".into())
}

/// The writing holder operations shared by holder slots and `GetPropertyHolder()` results.
fn holder_step(
    what: &str,
    step: &Value,
    base: &[&str],
    mutable: Option<&mut PropertyHolder>,
    copies: &Copies,
) -> Res<Value> {
    let fields = |extra: &[&str]| -> Res<()> {
        let all: Vec<&str> = base.iter().chain(extra.iter()).copied().collect();
        keys(step, &all)
    };
    match what {
        "set" | "set_typed" => {
            fields(&["key", "value"])?;
            let holder = writable(mutable)?;
            let key = bytes(at(step, "key"))?;
            let value = with_value(at(step, "value"), copies)?;
            if what == "set" {
                set_typed(&mut HolderSet(holder), &key, value)
            } else {
                set_typed(&mut HolderSetTyped(holder), &key, value)
            }
        }
        "remove" => {
            fields(&["key"])?;
            let holder = writable(mutable)?;
            Ok(json!({"r": holder.remove_property(&bytes(at(step, "key"))?)?}))
        }
        "clear" => {
            fields(&[])?;
            let holder = writable(mutable)?;
            Ok(json!({ "r": holder.clear() }))
        }
        _ => Err("read".into()),
    }
}

/// The read-only holder operations.
fn holder_read(
    what: &str,
    step: &Value,
    base: &[&str],
    holder: &PropertyHolder,
    copies: &Copies,
) -> Res<Value> {
    let fields = |extra: &[&str]| -> Res<()> {
        let all: Vec<&str> = base.iter().chain(extra.iter()).copied().collect();
        keys(step, &all)
    };
    match what {
        "get" => {
            fields(&["key", "type"])?;
            let key = bytes(at(step, "key"))?;
            let kind = type_of(at(step, "type"), false)?;
            Ok(json!({"r": get_typed(&HolderRead(holder), &key, kind)?}))
        }
        "get_or" => {
            fields(&["key", "value"])?;
            let key = bytes(at(step, "key"))?;
            let value = with_value(at(step, "value"), copies)?;
            Ok(json!({"r": get_or_typed(&HolderRead(holder), &key, value)?}))
        }
        "has" => {
            fields(&["key"])?;
            Ok(json!({"r": holder.has_property(&bytes(at(step, "key"))?)?}))
        }
        "size" => {
            fields(&[])?;
            Ok(json!({ "r": holder.size() }))
        }
        "empty" => {
            fields(&[])?;
            Ok(json!({ "r": holder.empty() }))
        }
        "keys" => {
            fields(&[])?;
            Ok(json!({ "r": key_list(holder)? }))
        }
        "type" => {
            fields(&["key"])?;
            let name = holder
                .get_property_type(&bytes(at(step, "key"))?)?
                .map(|t| Value::from(String::from_utf8_lossy(t.name())));
            Ok(json!({"r": name.unwrap_or(Value::Null)}))
        }
        "has_type" => {
            fields(&["key", "type"])?;
            let key = bytes(at(step, "key"))?;
            let kind = type_of(at(step, "type"), true)?;
            Ok(json!({"r": holder_has_type(holder, &key, kind)?}))
        }
        "is_valid" => {
            fields(&[])?;
            Ok(json!({ "r": holder.is_valid() }))
        }
        "state" => {
            fields(&[])?;
            Ok(json!({
                "valid": holder.is_valid(),
                "size": holder.size(),
                "bucket_count": holder.bucket_count(),
                "keys": key_list(holder)?,
            }))
        }
        _ => Err("unknown step".into()),
    }
}

fn key_list(holder: &PropertyHolder) -> Res<Vec<String>> {
    Ok(holder.get_keys()?.iter().map(|k| hex_bytes(k)).collect())
}

/// Dispatch a holder member: the writing members need `mutable`.
fn holder_member(
    what: &str,
    step: &Value,
    base: &[&str],
    mutable: Option<&mut PropertyHolder>,
    read: Option<&PropertyHolder>,
    copies: &Copies,
) -> Res<Value> {
    if matches!(what, "set" | "set_typed" | "remove" | "clear") {
        return holder_step(what, step, base, mutable, copies);
    }
    match (mutable, read) {
        (Some(holder), _) => holder_read(what, step, base, holder, copies),
        (None, Some(holder)) => holder_read(what, step, base, holder, copies),
        (None, None) => Err(missing()),
    }
}

/// The `PROPERTY_MIXIN` convenience members.
fn mixin_step(what: &str, step: &Value, mixin: &mut PropertyMixin, copies: &Copies) -> Res<Value> {
    match what {
        "set" => {
            keys(step, &["do", "slot", "key", "value"])?;
            let key = bytes(at(step, "key"))?;
            let value = with_value(at(step, "value"), copies)?;
            set_typed(&mut MixinOps(mixin), &key, value)
        }
        "get" => {
            keys(step, &["do", "slot", "key", "type"])?;
            let key = bytes(at(step, "key"))?;
            let kind = type_of(at(step, "type"), false)?;
            Ok(json!({"r": get_typed(&MixinOps(mixin), &key, kind)?}))
        }
        "get_or" => {
            keys(step, &["do", "slot", "key", "value"])?;
            let key = bytes(at(step, "key"))?;
            let value = with_value(at(step, "value"), copies)?;
            Ok(json!({"r": get_or_typed(&MixinOps(mixin), &key, value)?}))
        }
        "has" => {
            keys(step, &["do", "slot", "key"])?;
            Ok(json!({"r": mixin.has_property(&bytes(at(step, "key"))?)?}))
        }
        "remove" => {
            keys(step, &["do", "slot", "key"])?;
            Ok(json!({"r": mixin.remove_property(&bytes(at(step, "key"))?)?}))
        }
        "has_type" => {
            keys(step, &["do", "slot", "key", "type"])?;
            let key = bytes(at(step, "key"))?;
            let kind = type_of(at(step, "type"), true)?;
            Ok(json!({"r": mixin_has_type(mixin, &key, kind)?}))
        }
        _ => Err("not a PROPERTY_MIXIN member".into()),
    }
}

fn property_step(slots: &mut Vec<Slot>, step: &Value, copies: &Copies) -> Res<Value> {
    let what = string(field(step, "do")?)?;
    match what {
        "new" => {
            keys(step, &["do", "kind"])?;
            let slot = match string(at(step, "kind"))? {
                "holder" => Slot::holder(PropertyHolder::new()),
                "mixin" => Slot::mixin(PropertyMixin::new()),
                _ => return Err("unknown kind".into()),
            };
            slots.push(slot);
            return Ok(json!({"slot": slots.len() - 1}));
        }
        "copy" | "move" => {
            keys(step, &["do", "from"])?;
            let index = live(slots, at(step, "from"))?;
            let from = slot_at(slots, index)?;
            let slot = if from.mixin {
                let source = from.mixin_mut()?;
                Slot::mixin(if what == "copy" {
                    source.try_clone()?
                } else {
                    PropertyMixin::take_from(source)
                })
            } else {
                let source = from.holder_mut()?;
                Slot::holder(if what == "copy" {
                    source.try_clone()?
                } else {
                    PropertyHolder::take_from(source)
                })
            };
            slots.push(slot);
            return Ok(json!({"slot": slots.len() - 1}));
        }
        "copy_assign" | "move_assign" => {
            keys(step, &["do", "to", "from"])?;
            let to = live(slots, at(step, "to"))?;
            let from = live(slots, at(step, "from"))?;
            let to_mixin = slot_at(slots, to)?.mixin;
            if to_mixin != slot_at(slots, from)?.mixin {
                return Err("slot kind mismatch".into());
            }
            let copy = what == "copy_assign";
            if to == from {
                // this == &other: the assignment changes nothing.
                let slot = slot_at(slots, to)?;
                match (to_mixin, copy) {
                    (true, true) => slot.mixin_mut()?.copy_assign_self(),
                    (true, false) => slot.mixin_mut()?.move_assign_self(),
                    (false, true) => slot.holder_mut()?.copy_assign_self(),
                    (false, false) => slot.holder_mut()?.move_assign_self(),
                }
                return Ok(json!({}));
            }
            let (target, source) = pair(slots, to, from)?;
            match (to_mixin, copy) {
                (true, true) => target.mixin_mut()?.copy_assign(source.mixin_ref()?)?,
                (true, false) => target.mixin_mut()?.move_assign(source.mixin_mut()?),
                (false, true) => target.holder_mut()?.copy_assign(source.holder_ref()?)?,
                (false, false) => target.holder_mut()?.move_assign(source.holder_mut()?),
            }
            return Ok(json!({}));
        }
        "safe_cast" => {
            keys(step, &["do", "slot", "const"])?;
            let is_const = boolean(at(step, "const"))?;
            if at(step, "slot").is_null() {
                let is_null = if is_const {
                    PropertyHolder::safe_cast(None).is_none()
                } else {
                    PropertyHolder::safe_cast_mut(None).is_none()
                };
                return Ok(json!({ "null": is_null }));
            }
            let index = live(slots, at(step, "slot"))?;
            let slot = slot_at(slots, index)?;
            if slot.mixin {
                return Err(UNDEFINED.into());
            }
            let holder = slot.holder_mut()?;
            let address: *const PropertyHolder = holder;
            let result: Option<*const PropertyHolder> = if is_const {
                PropertyHolder::safe_cast(Some(holder)).map(|r| r as *const PropertyHolder)
            } else {
                PropertyHolder::safe_cast_mut(Some(holder)).map(|r| r as *const PropertyHolder)
            };
            return Ok(json!({
                "null": result.is_none(),
                "same": result.is_some_and(|r| std::ptr::eq(r, address)),
            }));
        }
        "safe_delete_void" | "safe_delete" => {
            keys(step, &["do", "slot"])?;
            if at(step, "slot").is_null() {
                let result = if what == "safe_delete_void" {
                    PropertyHolder::safe_delete_void(None)
                } else {
                    PropertyHolder::safe_delete(None)
                };
                return Ok(json!({ "r": result }));
            }
            let index = live(slots, at(step, "slot"))?;
            let slot = slot_at(slots, index)?;
            if slot.mixin {
                return Err(UNDEFINED.into());
            }
            let holder = slot.holder.take();
            let result = if what == "safe_delete_void" {
                PropertyHolder::safe_delete_void(holder)
            } else {
                PropertyHolder::safe_delete(holder)
            };
            if !result {
                return Err(Error::Execution("a live holder was refused".into()));
            }
            slot.alive = false;
            return Ok(json!({ "r": result }));
        }
        "copies" => {
            // The copies of "counted" values since the start or the last "copies" step.
            keys(step, &["do"])?;
            return Ok(json!({ "r": copies.replace(0) }));
        }
        "delete" => {
            keys(step, &["do", "slot"])?;
            let index = live(slots, at(step, "slot"))?;
            let slot = slot_at(slots, index)?;
            slot.holder = None;
            slot.mixin_object = None;
            slot.alive = false;
            return Ok(json!({}));
        }
        _ => {}
    }

    // A member of a live object: a holder, or a mixin directly or through GetPropertyHolder().
    if step.get("slot").is_none() {
        return Err("unexpected or missing field".into());
    }

    if let Some(via) = step.get("via") {
        let via = string(via)?;
        let index = live(slots, at(step, "slot"))?;
        let slot = slot_at(slots, index)?;
        if !slot.mixin {
            return Err("not a PROPERTY_MIXIN member".into());
        }
        let base = ["do", "slot", "via"];
        return match via {
            "holder" => {
                let holder = slot.mixin_mut()?.get_property_holder_mut();
                holder_member(what, step, &base, Some(holder), None, copies)
            }
            "const_holder" => {
                let holder = slot.mixin_ref()?.get_property_holder();
                holder_member(what, step, &base, None, Some(holder), copies)
            }
            _ => Err("unknown via".into()),
        };
    }

    let index = live(slots, at(step, "slot"))?;
    let slot = slot_at(slots, index)?;
    if slot.mixin {
        return mixin_step(what, step, slot.mixin_mut()?, copies);
    }
    holder_member(
        what,
        step,
        &["do", "slot"],
        Some(slot.holder_mut()?),
        None,
        copies,
    )
}

pub(crate) fn property(input: &Value) -> Res<Value> {
    keys(input, &["op", "steps"])?;
    let steps = list(at(input, "steps"))?;
    let mut slots = Vec::new();
    let mut results = Vec::new();
    let copies = Copies::default();
    for step in steps {
        results.push(property_step(&mut slots, step, &copies)?);
    }
    Ok(json!({ "results": results }))
}
