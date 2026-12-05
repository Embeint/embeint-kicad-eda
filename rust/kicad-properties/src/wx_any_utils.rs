// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad wx_any_utils.cpp. Copyright The KiCad Developers, see AUTHORS.txt.
//! KiWxAnyEquals. Additional generic wxAny classes retain their exact type identity.
use crate::property::{Property, PropertyContext, PropertyResult};
use crate::wx_any::{EnumMaps, ValueClass, WxAny};
use crate::{PropertiesError, PropertiesResult};
use alloc::vec::Vec;
use kicad_gal::color4d::Color4D;
use kicad_math::{Box2I, Vector2I};

/// Generic wxAny classes used only by the source helper. Scalar/property conversions keep the
/// accepted WxAny representation; unsupported classes deliberately never compare equal.
pub enum AnyValue {
    Scalar(WxAny),
    StdString(Vec<u8>),
    Vector2I(Vector2I),
    Box2I(Box2I),
    Kiid([u8; 16]),
    PcbLayerId(i32),
    Unsupported,
}

pub fn equals(
    a: &AnyValue,
    b: &AnyValue,
    property: Option<&dyn Property>,
    ctx: &mut PropertyContext<'_>,
) -> PropertyResult<bool> {
    let has_choices = match property {
        Some(p) => p.has_choices(ctx)?,
        None => false,
    };
    Ok(equals_with_choices(a, b, has_choices, ctx.enums)?)
}

pub fn equals_with_choices(
    a: &AnyValue,
    b: &AnyValue,
    choices: bool,
    enums: &mut dyn EnumMaps,
) -> PropertiesResult<bool> {
    let convert = |value: &AnyValue, class, enums: &mut dyn EnumMaps| match value {
        AnyValue::Scalar(value) => value.get_as(class, enums),
        _ => Ok(None),
    };
    // The lhs conversion executes even if the rhs has an unsupported generic class.
    // Retain its failure/deferral/undefined evaluation before short-circuiting the rhs.
    if choices {
        if let Some(a) = convert(a, ValueClass::Int, enums)? {
            if let Some(b) = convert(b, ValueClass::Int, enums)? {
                return Ok(a.as_::<i32>()? == b.as_::<i32>()?);
            }
        }
        if let Some(a) = convert(a, ValueClass::String, enums)? {
            if let Some(b) = convert(b, ValueClass::String, enums)? {
                return Ok(matches!((&a, &b), (WxAny::String(a), WxAny::String(b)) if a == b));
            }
        }
    }
    if let (AnyValue::Scalar(a), AnyValue::Scalar(b)) = (a, b) {
        // cmp<int> precedes long/long long and cmp<float> precedes double. wxAny shares
        // each value-type class, so these narrower comparisons are the observable result.
        return Ok(match (a, b) {
            (WxAny::Bool(a), WxAny::Bool(b)) => a == b,
            (WxAny::Int(a), WxAny::Int(b)) => *a as i32 == *b as i32,
            (WxAny::Uint(a), WxAny::Uint(b)) => *a as u32 == *b as u32,
            (WxAny::Double(a), WxAny::Double(b)) => *a as f32 == *b as f32,
            (WxAny::String(a), WxAny::String(b)) => a == b,
            (WxAny::OptionalInt(a), WxAny::OptionalInt(b)) => a == b,
            (WxAny::OptionalDouble(a), WxAny::OptionalDouble(b)) => a == b,
            (WxAny::EdaAngle(a), WxAny::EdaAngle(b)) => a == b,
            (WxAny::Color4D(a), WxAny::Color4D(b)) => Color4D::equals(&a.0, &b.0),
            // A generic enum is unsupported. PCB_LAYER_ID has its own exact class below.
            _ => false,
        });
    }
    // A scalar class mismatch returns false before later generic classes are inspected.
    Ok(match (a, b) {
        (AnyValue::StdString(a), AnyValue::StdString(b)) => a == b,
        (AnyValue::Vector2I(a), AnyValue::Vector2I(b)) => a == b,
        (AnyValue::Box2I(a), AnyValue::Box2I(b)) => {
            a.equals(b).map_err(|_| PropertiesError::Undefined {
                upstream: "BOX2I::operator==",
            })?
        }
        (AnyValue::Kiid(a), AnyValue::Kiid(b)) => a == b,
        (AnyValue::PcbLayerId(a), AnyValue::PcbLayerId(b)) => a == b,
        _ => false,
    })
}
