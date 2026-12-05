// SPDX-License-Identifier: GPL-3.0-or-later
//! Source-unit programs over genuine accepted property types and explicit fixture host contexts.
use super::*;
use kicad_gal::color4d::Color4D;
use kicad_math::{Box2I, Vector2I};
use kicad_properties::property::{DummyProperty, Property, PropertyError};
use kicad_properties::property_mgr::{
    InspectableContext, InspectableId, PropertyCommitHandler, PropertyId,
};
use kicad_properties::type_id::{type_hash, KicadType};
use kicad_properties::wx_any::{AnyColor4D, NoEnums};
use kicad_properties::wx_any_utils::{equals_with_choices, AnyValue};
use std::cell::RefCell;
use std::rc::Rc;

pub const SOURCE_UNIT: &str = "common.properties.application.ui.p002";
struct P002Root;
struct P002Base;
struct P002Item;
impl KicadType for P002Root {
    const TYPE_INFO_NAME: &'static str = "8P002Root";
}
impl KicadType for P002Base {
    const TYPE_INFO_NAME: &'static str = "8P002Base";
}
impl KicadType for P002Item {
    const TYPE_INFO_NAME: &'static str = "8P002Item";
}
struct EdaBaseline;
impl KicadType for EdaBaseline {
    const TYPE_INFO_NAME: &'static str = "8EDA_ITEM";
}
impl kicad_properties::property::DerivedFrom<P002Root> for P002Item {
    const BASE_OFFSET: u64 = 0;
}
impl kicad_properties::property::DerivedFrom<P002Base> for P002Item {
    const BASE_OFFSET: u64 = 8;
}
fn ty(v: &Value) -> Result<u64, String> {
    match v.as_str() {
        Some("root") => Ok(type_hash::<P002Root>()),
        Some("base") => Ok(type_hash::<P002Base>()),
        Some("item") => Ok(type_hash::<P002Item>()),
        Some(s) => hex64(&json!(s)),
        None => Err("unknown class".into()),
    }
}
fn prop_error(e: PropertyError) -> Error {
    match e {
        PropertyError::Properties(e) => e.into(),
        PropertyError::InvalidArgument(s) => s.into(),
        PropertyError::BadFunctionCall => "bad_function_call".into(),
    }
}
fn descriptor(o: &Map<String, Value>) -> Result<Box<dyn Property>, Error> {
    keys(o, &["owner", "base", "name", "available", "writeable"])?;
    let name = units(get(o, "name")?)?;
    fn make<O: KicadType + 'static, B: KicadType + 'static>(
        name: &WxString,
    ) -> Result<Box<dyn Property>, Error> {
        Ok(Box::new(
            DummyProperty::<O, i32, B>::new(name).map_err(prop_error)?,
        ))
    }
    macro_rules! base {
        ($owner:ty) => {
            match text(o, "base")? {
                "root" => make::<$owner, P002Root>(&name),
                "base" => make::<$owner, P002Base>(&name),
                "item" => make::<$owner, P002Item>(&name),
                _ => Err("unknown class".into()),
            }
        };
    }
    let mut prop = match text(o, "owner")? {
        "root" => base!(P002Root),
        "base" => base!(P002Base),
        "item" => base!(P002Item),
        _ => Err("unknown class".into()),
    }?;
    let available = boolean(get(o, "available")?)?;
    let writeable = boolean(get(o, "writeable")?)?;
    prop.base_mut()
        .set_available_func(Some(Box::new(move |_| available)));
    prop.base_mut()
        .set_writeable_func(Some(Box::new(move |_| writeable)));
    Ok(prop)
}
struct Objects(Vec<(u64, Vec<PropertyId>)>);
impl InspectableContext for Objects {
    fn type_of(&self, object: InspectableId) -> Result<u64, PropertiesError> {
        self.0
            .get(object.0 as usize)
            .map(|x| x.0)
            .ok_or(PropertiesError::Undefined {
                upstream: "fixture object index",
            })
    }
    fn dynamic_properties(
        &self,
        object: InspectableId,
    ) -> Result<Vec<PropertyId>, PropertiesError> {
        self.0
            .get(object.0 as usize)
            .map(|x| x.1.clone())
            .ok_or(PropertiesError::Undefined {
                upstream: "fixture object index",
            })
    }
}
fn ids(ids: &[PropertyId]) -> Value {
    json!(ids.iter().map(|id| id.0).collect::<Vec<_>>())
}
fn snapshot(manager: &mut PropertyManager, class: u64) -> Result<Value, Error> {
    let props = ids(manager.get_properties(class)?);
    let display: Vec<_> = manager
        .get_display_order(class)?
        .iter()
        .map(|(id, v)| json!([id.0, v]))
        .collect();
    let groups: Vec<_> = manager
        .get_group_display_order(class)?
        .iter()
        .map(units_json)
        .collect();
    Ok(json!({"properties":props,"display":display,"groups":groups}))
}
fn all(manager: &mut PropertyManager, named: &[u64]) -> Result<Value, Error> {
    Ok(json!(manager.get_all_classes()?.into_iter().filter(|c| named.contains(&c.type_id)).map(|c| json!({"type":format!("{:016x}",c.type_id),"name":units_json(&c.name),"properties":ids(&c.properties)})).collect::<Vec<_>>()))
}
fn registry(v: &Map<String, Value>) -> Result<Value, Error> {
    keys(v, &["op", "properties", "objects", "steps"])?;
    let descriptions = steps(get(v, "properties")?)?;
    let mut slot = PropertyManagerSlot::new();
    let manager = slot.instance();
    manager.set_assertion_handler(|_| Ok(()));
    // Explicit initialized host baseline: the genuine shared oracle has EDA_ITEM's class.
    // No baseline property operation or EDA_ITEM constructor is claimed by this fixture.
    manager.get_class(type_hash::<EdaBaseline>())?;
    manager.register_type(
        type_hash::<EdaBaseline>(),
        &WxString::from_units(&[56, 69, 68, 65, 95, 73, 84, 69, 77])
            .map_err(|e| format!("{e:?}"))?,
    )?;
    let mut named = Vec::new();
    for (i, p) in descriptions.iter().enumerate() {
        let prop = descriptor(object(p)?)?;
        manager.insert_descriptor(PropertyId(i as u64), prop)?;
    }
    let mut objects = Objects(Vec::new());
    for o in steps(get(v, "objects")?)? {
        let o = object(o)?;
        keys(o, &["type", "dynamic"])?;
        let class = ty(get(o, "type")?)?;
        // Registry operations permit arbitrary IDs, but this host can only
        // construct the same three genuine fixture classes as the oracle.
        if ![
            type_hash::<P002Root>(),
            type_hash::<P002Base>(),
            type_hash::<P002Item>(),
        ]
        .contains(&class)
        {
            return Err("unknown class".into());
        }
        let mut dynamic = Vec::new();
        for p in steps(get(o, "dynamic")?)? {
            dynamic.push(PropertyId(index(p, descriptions.len())? as u64));
        }
        objects.0.push((class, dynamic));
    }
    let mut casts = Vec::new();
    let events = Rc::new(RefCell::new(Vec::<Value>::new()));
    let mut subscriptions = Vec::new();
    let mut commits = Vec::<PropertyCommitHandler>::new();
    let mut out = Vec::new();
    let mut deleted = vec![false; descriptions.len()];
    let property = |s: &Map<String, Value>, deleted: &[bool]| -> Result<PropertyId, Error> {
        let i = index(get(s, "property")?, deleted.len())?;
        if deleted.get(i).copied().unwrap_or(true) {
            return Err("undefined registry operation".into());
        }
        Ok(PropertyId(i as u64))
    };
    for s in steps(get(v, "steps")?)? {
        let s = object(s)?;
        let op = text(s, "op")?;
        let class = || ty(get(s, "class")?);
        let result: Result<Value, Error> = (|| {
            Ok(match op {
                "register" => {
                    keys(s, &["op", "class", "name"])?;
                    let t = class()?;
                    if !named.contains(&t) {
                        named.push(t);
                    }
                    manager.register_type(t, &units(get(s, "name")?)?)?;
                    Value::Null
                }
                "add" | "replace" => {
                    if op == "add" {
                        keys(s, &["op", "property", "group"])?;
                    } else {
                        keys(s, &["op", "property", "group", "base", "name"])?;
                    }
                    let id = property(s, &deleted)?;
                    let owner = manager.property(id)?.owner_hash();
                    if !named.contains(&owner) {
                        named.push(owner);
                    }
                    let added = if op == "add" {
                        manager.add_descriptor(id, &units(get(s, "group")?)?)?
                    } else {
                        manager.replace_descriptor(
                            ty(get(s, "base")?)?,
                            &units(get(s, "name")?)?,
                            id,
                            &units(get(s, "group")?)?,
                        )?
                    };
                    if added != id {
                        if let Some(d) = deleted.get_mut(id.0 as usize) {
                            *d = true;
                        }
                    }
                    json!(added.0)
                }
                "inherit" => {
                    keys(s, &["op", "class", "base"])?;
                    let t = class()?;
                    let base = ty(get(s, "base")?)?;
                    for c in [t, base] {
                        if !named.contains(&c) {
                            named.push(c);
                        }
                    }
                    manager.inherits_after(t, base)?;
                    Value::Null
                }
                "mask" => {
                    keys(s, &["op", "class", "base", "name"])?;
                    let t = class()?;
                    if !named.contains(&t) {
                        named.push(t);
                    }
                    manager.mask(t, ty(get(s, "base")?)?, &units(get(s, "name")?)?)?;
                    Value::Null
                }
                "override" => {
                    keys(s, &["op", "class", "base", "name", "writeable", "value"])?;
                    let value = get(s, "value")?;
                    let fun = if value.is_null() {
                        None
                    } else {
                        let b = boolean(value)?;
                        Some(Box::new(move |_| b)
                            as kicad_properties::property_mgr::InspectablePredicate)
                    };
                    let t = class()?;
                    if !named.contains(&t) {
                        named.push(t);
                    }
                    manager.override_predicate(
                        t,
                        ty(get(s, "base")?)?,
                        &units(get(s, "name")?)?,
                        fun,
                        boolean(get(s, "writeable")?)?,
                    )?;
                    Value::Null
                }
                "available" | "writeable" => {
                    keys(s, &["op", "class", "property", "object"])?;
                    let object = if get(s, "object")?.is_null() {
                        None
                    } else {
                        Some(InspectableId(
                            index(get(s, "object")?, objects.0.len())? as u64
                        ))
                    };
                    let id = property(s, &deleted)?;
                    json!(if op == "available" {
                        manager.is_available_for(class()?, Some(id), object)?
                    } else {
                        manager.is_writeable_for(class()?, Some(id), object)?
                    })
                }
                "snapshot" => {
                    keys(s, &["op", "class"])?;
                    snapshot(manager, class()?)?
                }
                "lookup" => {
                    keys(s, &["op", "class", "name"])?;
                    json!(manager
                        .get_property(class()?, &units(get(s, "name")?)?)?
                        .map(|id| id.0))
                }
                "is_a" => {
                    keys(s, &["op", "class", "base"])?;
                    json!(manager.is_of_type_observed(class()?, ty(get(s, "base")?)?)?)
                }
                "all" => {
                    keys(s, &["op"])?;
                    all(manager, &named)?
                }
                "rebuild" => {
                    keys(s, &["op"])?;
                    manager.rebuild()?;
                    Value::Null
                }
                "object_properties" => {
                    keys(s, &["op", "object"])?;
                    let o = index(get(s, "object")?, objects.0.len())?;
                    ids(&manager.get_object_properties(Some(InspectableId(o as u64)), &objects)?)
                }
                "object_lookup" => {
                    keys(s, &["op", "object", "name"])?;
                    let o = index(get(s, "object")?, objects.0.len())?;
                    json!(manager
                        .get_object_property(
                            Some(InspectableId(o as u64)),
                            &units(get(s, "name")?)?,
                            &objects
                        )?
                        .map(|id| id.0))
                }
                "common" => {
                    keys(s, &["op", "objects"])?;
                    let mut os = Vec::new();
                    for o in steps(get(s, "objects")?)? {
                        os.push(if o.is_null() {
                            None
                        } else {
                            Some(InspectableId(index(o, objects.0.len())? as u64))
                        });
                    }
                    ids(&manager.get_common_dynamic_properties(&os, &objects)?)
                }
                "listen_empty" => {
                    keys(s, &["op", "class"])?;
                    subscriptions.push(manager.register_empty_listener(class()?)?);
                    json!(subscriptions.len() - 1)
                }
                "listen" => {
                    keys(s, &["op", "class", "tag"])?;
                    let tag = signed(get(s, "tag")?, i32::MIN as i64, i32::MAX as i64)?;
                    let e = events.clone();
                    subscriptions.push(manager.register_listener(
                        class()?,
                        Box::new(move |o, p, c| {
                            e.borrow_mut().push(json!([
                                tag,
                                o.map(|v| v.0),
                                p.map(|v| v.0),
                                c.map(|v| v.0)
                            ]))
                        }),
                    )?);
                    json!(subscriptions.len() - 1)
                }
                "reset" => {
                    keys(s, &["op", "subscription"])?;
                    let i = index(get(s, "subscription")?, subscriptions.len())?;
                    subscriptions
                        .get_mut(i)
                        .ok_or("index out of range")?
                        .reset(manager)?;
                    Value::Null
                }
                "change" => {
                    keys(s, &["op", "object", "property"])?;
                    let i = index(get(s, "object")?, objects.0.len())?;
                    let p = if get(s, "property")?.is_null() {
                        None
                    } else {
                        Some(property(s, &deleted)?)
                    };
                    manager.property_changed(Some(InspectableId(i as u64)), p, &objects)?;
                    Value::Null
                }
                "begin" => {
                    keys(s, &["op", "commit"])?;
                    let commit = if get(s, "commit")?.is_null() {
                        None
                    } else {
                        Some(CommitId(unsigned(get(s, "commit")?, 3)?))
                    };
                    commits.push(PropertyCommitHandler::new(manager, commit)?);
                    Value::Null
                }
                "end" => {
                    keys(s, &["op"])?;
                    commits
                        .pop()
                        .ok_or("no managed handler")?
                        .destroy(manager)?;
                    Value::Null
                }
                "cast_add" => {
                    keys(s, &["op", "base"])?;
                    let base = text(s, "base")?;
                    casts.push(ty(&json!(base))?);
                    match base {
                        "root" => manager.add_type_cast(Box::new(
                            kicad_properties::property::TypeCast::<P002Root, P002Item>::new(),
                        ))?,
                        "base" => manager.add_type_cast(Box::new(
                            kicad_properties::property::TypeCast::<P002Base, P002Item>::new(),
                        ))?,
                        _ => return Err("unknown class".into()),
                    };
                    Value::Null
                }
                "cast" => {
                    keys(s, &["op", "class", "target", "source"])?;
                    let src = if get(s, "source")?.is_null() {
                        None
                    } else {
                        Some(ObjectRef(unsigned(get(s, "source")?, 64)?))
                    };
                    let base = class()?;
                    let target = ty(get(s, "target")?)?;
                    if base != target
                        && target == type_hash::<P002Item>()
                        && casts.contains(&base)
                        && src.is_some_and(|p| {
                            p.0 != if base == type_hash::<P002Base>() {
                                8
                            } else {
                                0
                            }
                        })
                    {
                        return Err("undefined registry operation".into());
                    }
                    json!(manager.type_cast(src, base, target)?.map(|r| r.0))
                }
                _ => return Err("unknown step".into()),
            })
        })();
        match result {
            Ok(v) => out.push(json!({"ok":v})),
            Err(Error::Invalid(s)) if s.starts_with("runtime_error: ") => out.push(
                json!({"throw":"runtime_error","what":s.trim_start_matches("runtime_error: ")}),
            ),
            Err(Error::Invalid(s)) if s == "bad_function_call: bad_function_call" => {
                out.push(json!({"throw":"bad_function_call"}))
            }
            Err(e) => return Err(e),
        }
    }
    // Destructors run before taking assertions; a null commit handler's destructor asserts.
    while let Some(h) = commits.pop() {
        h.destroy(manager)?;
    }
    for s in subscriptions {
        s.destroy(manager)?;
    }
    let assertions:Vec<_>=manager.assertions().iter().map(|a|json!({"line":a.line,"function":a.function,"condition":a.condition,"message":a.message})).collect();
    let event_values = events.borrow().clone();
    Ok(json!({"steps":out,"events":event_values,"assertions":assertions}))
}
fn extended(v: &Value) -> Result<AnyValue, Error> {
    let o = object(v)?;
    match text(o, "type")? {
        "std_string" => {
            keys(o, &["type", "bytes"])?;
            let mut b = Vec::new();
            for x in steps(get(o, "bytes")?)? {
                b.push(unsigned(x, 255)? as u8);
            }
            Ok(AnyValue::StdString(b))
        }
        "vector" => {
            keys(o, &["type", "x", "y"])?;
            Ok(AnyValue::Vector2I(Vector2I::new(
                int32(get(o, "x")?)?,
                int32(get(o, "y")?)?,
            )))
        }
        "box" => {
            keys(o, &["type", "x", "y", "w", "h"])?;
            Ok(AnyValue::Box2I(
                Box2I::new(
                    Vector2I::new(int32(get(o, "x")?)?, int32(get(o, "y")?)?),
                    kicad_math::Vector2L::new(
                        signed(get(o, "w")?, i32::MIN as i64, i32::MAX as i64)?,
                        signed(get(o, "h")?, i32::MIN as i64, i32::MAX as i64)?,
                    ),
                )
                .map_err(|_| "undefined registry operation")?,
            ))
        }
        "layer" => {
            keys(o, &["type", "value"])?;
            Ok(AnyValue::PcbLayerId(
                signed(get(o, "value")?, 0, 127)? as i32
            ))
        }
        "unsupported" => {
            keys(o, &["type"])?;
            Ok(AnyValue::Unsupported)
        }
        "kiid" => {
            keys(o, &["type", "bytes"])?;
            let bytes = array(get(o, "bytes")?)?;
            if bytes.len() != 16 {
                return Err("expected 16 bytes".into());
            }
            let mut id = [0; 16];
            for (dst, v) in id.iter_mut().zip(bytes) {
                *dst = unsigned(v, 255)? as u8;
            }
            Ok(AnyValue::Kiid(id))
        }
        "angle" => {
            keys(o, &["type", "bits"])?;
            Ok(AnyValue::Scalar(WxAny::EdaAngle(
                kicad_math::eda_angle::EdaAngle::degrees(f64::from_bits(hex64(get(o, "bits")?)?)),
            )))
        }
        "color" => {
            keys(o, &["type", "bits"])?;
            let b = array(get(o, "bits")?)?;
            if b.len() != 4 {
                return Err("expected 4 channels".into());
            }
            let mut c = [0.0; 4];
            for (dst, v) in c.iter_mut().zip(b) {
                *dst = f64::from_bits(hex64(v)?);
            }
            Ok(AnyValue::Scalar(WxAny::Color4D(AnyColor4D(Color4D {
                r: c[0],
                g: c[1],
                b: c[2],
                a: c[3],
                m_text: None,
            }))))
        }
        _ => Ok(AnyValue::Scalar(any(v)?)),
    }
}
fn listener_reentry() -> Result<Value, Error> {
    let mut slot = PropertyManagerSlot::new();
    let manager = slot.instance();
    let events = Rc::new(RefCell::new(Vec::<Value>::new()));
    let handler = Rc::new(RefCell::new(None::<PropertyCommitHandler>));
    let context = Objects(vec![(type_hash::<P002Item>(), Vec::new())]);
    let retained = Rc::new(RefCell::new(Vec::new()));
    let retained_callback = retained.clone();
    let e = events.clone();
    let h = handler.clone();
    let first = manager.register_context_listener(
        type_hash::<P002Item>(),
        Rc::new(move |m, _, _, c| {
            e.borrow_mut().push(json!([1, c.map(|v| v.0)]));
            m.inherits_after(type_hash::<P002Item>(), type_hash::<P002Root>())?;
            *h.borrow_mut() = Some(PropertyCommitHandler::new(m, Some(CommitId(1)))?);
            let e = e.clone();
            let added = m.register_context_listener(
                type_hash::<P002Root>(),
                Rc::new(move |_, _, _, c| {
                    e.borrow_mut().push(json!([3, c.map(|v| v.0)]));
                    Ok(())
                }),
            )?;
            // Deliberately retained subscription, like the C++ fixture's vector.
            retained_callback.borrow_mut().push(added);
            Ok(())
        }),
    )?;
    let e = events.clone();
    let second = manager.register_context_listener(
        type_hash::<P002Item>(),
        Rc::new(move |_, _, _, c| {
            e.borrow_mut().push(json!([2, c.map(|v| v.0)]));
            Ok(())
        }),
    )?;
    manager.property_changed(Some(InspectableId(0)), None, &context)?;
    if let Some(handler) = handler.borrow_mut().take() {
        handler.destroy(manager)?;
    }
    for sub in retained.borrow_mut().drain(..) {
        sub.destroy(manager)?;
    }
    first.destroy(manager)?;
    second.destroy(manager)?;
    let values = events.borrow().clone();
    Ok(json!(values))
}
fn run_inner(v: &Map<String, Value>) -> Result<Value, Error> {
    match text(v, "op")? {
        "listener_reentry" => {
            keys(v, &["op"])?;
            listener_reentry()
        }
        "registry" => registry(v),
        "equals" => {
            keys(v, &["op", "a", "b", "choices"])?;
            let a = extended(get(v, "a")?)?;
            let b = extended(get(v, "b")?)?;
            Ok(json!(equals_with_choices(
                &a,
                &b,
                boolean(get(v, "choices")?)?,
                &mut NoEnums
            )?))
        }
        "optional_eq" => {
            keys(v, &["op", "a", "b"])?;
            let a = any(get(v, "a")?)?;
            let b = any(get(v, "b")?)?;
            let eq = match (&a, &b) {
                (WxAny::OptionalInt(a), WxAny::OptionalInt(b)) => {
                    StdOptionalIntVariantData::with_value(*a)?
                        .eq(&StdOptionalIntVariantData::with_value(*b)?)?
                }
                (WxAny::OptionalDouble(a), WxAny::OptionalDouble(b)) => {
                    StdOptionalDoubleVariantData::with_value(*a)?
                        .eq(&StdOptionalDoubleVariantData::with_value(*b)?)?
                }
                (WxAny::OptionalInt(_), _) | (WxAny::OptionalDouble(_), _) => false,
                _ => return Err("expected optional lhs".into()),
            };
            Ok(json!(eq))
        }
        _ => Err("unknown operation".into()),
    }
}

pub(super) fn run(v: &Map<String, Value>) -> Result<Value, Error> {
    run_inner(v).map_err(|e| match e {
        Error::Invalid(s) if s == UNDEFINED => {
            Error::Invalid("undefined registry operation".into())
        }
        e => e,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genuine_object_types_accept_numeric_aliases() {
        for (name, hash) in [
            ("root", type_hash::<P002Root>()),
            ("base", type_hash::<P002Base>()),
            ("item", type_hash::<P002Item>()),
        ] {
            let request = json!({"unit": SOURCE_UNIT, "case": "numeric-object-alias", "input": {
                "op": "registry", "properties": [], "objects": [{"type": name, "dynamic": []}],
                "steps": [{"op": "object_properties", "object": 0}]
            }});
            let named = crate::dispatch(&request.to_string());
            assert!(named.get("result").is_some(), "{named}");
            let mut numeric = request;
            numeric["input"]["objects"][0]["type"] = format!("{hash:016x}").into();
            assert_eq!(crate::dispatch(&numeric.to_string()), named);
        }
    }
}
