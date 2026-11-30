// SPDX-License-Identifier: GPL-3.0-or-later
//! Behaviour checks of the ported bodies. Exact parity with the reference is the job of the
//! oracle comparison (`rust/kicad-properties-shim`); these pin the shapes and branches.

use alloc::vec::Vec;

use crate::property_mgr::{PropertyListenerSubscription, PropertyManagerSlot};
use crate::property_validators::{
    positive_int_validator_with, positive_ratio_validator_with, range_int_validator_with,
    EdaDataType, ValidationError, ValidationErrorMsg, ValidationErrorTooLarge,
    ValidationErrorTooSmall, WxAssert, ASSERT_POSITIVE_RATIO, ASSERT_RANGE_INT,
};
use crate::std_optional_variants::{StdOptionalDoubleVariantData, StdOptionalIntVariantData};
use crate::type_id::{
    global_class_name, hash_bytes, hash_code, type_hash, type_info_name, TYPE_INFO_HASH_SEED,
};
use crate::wx_any::WxAny;
use crate::{literal, PropertiesError, PropertiesResult, PROPERTIES_CPP_UNIT, UNITS_PROVIDER_UNIT};

type Recorded = Vec<WxAssert>;

fn recorder(calls: &mut Recorded) -> impl FnMut(&WxAssert) -> PropertiesResult<()> + '_ {
    |at| {
        calls.push(*at);
        Ok(())
    }
}

#[test]
fn hash_bytes_handles_every_tail_length_and_the_seed() {
    let data: Vec<u8> = (0u8..40).collect();
    let mut seen = Vec::new();
    for len in 0..=data.len() {
        let slice = data.get(..len).unwrap_or(&[]);
        let h = hash_bytes(slice, TYPE_INFO_HASH_SEED);
        assert!(!seen.contains(&h), "collision at {len}");
        seen.push(h);
    }
    assert_ne!(
        hash_bytes(b"8EDA_ITEM", 0),
        hash_bytes(b"8EDA_ITEM", TYPE_INFO_HASH_SEED)
    );
}

#[test]
fn hash_code_skips_the_internal_linkage_mark() {
    assert_eq!(
        type_info_name("*N12_GLOBAL__N_14TYPEE"),
        "N12_GLOBAL__N_14TYPEE"
    );
    assert_eq!(hash_code("*8EDA_ITEM"), hash_code("8EDA_ITEM"));
    assert_eq!(global_class_name("EDA_ITEM").as_deref(), Some("8EDA_ITEM"));
    assert_eq!(
        type_hash::<crate::property_mgr::PropertyManager>(),
        hash_code("16PROPERTY_MANAGER")
    );
}

#[test]
fn instance_constructs_once_with_the_private_constructor_state() {
    let mut slot = PropertyManagerSlot::new();
    assert!(!slot.is_constructed());
    let first: *const _ = slot.instance();
    let manager = slot.instance();
    assert!(core::ptr::eq(first, manager));
    assert!(!manager.is_dirty());
    assert_eq!(manager.managed_commit(), None);
    assert_eq!(manager.next_listener_handle(), 0);
    assert_eq!(manager.class_name_count(), 0);
    assert_eq!(manager.class_count(), 0);
    assert_eq!(manager.listener_type_count(), 0);
    let cast = manager.type_cast_mut(None, 1, 2);
    assert!(
        matches!(cast, Err(PropertiesError::Unported { unit, .. }) if unit == PROPERTIES_CPP_UNIT)
    );
}

#[test]
fn subscription_move_clears_only_the_handle() {
    let mut a = PropertyListenerSubscription::with_handle(7, 9);
    let b = PropertyListenerSubscription::move_from(&mut a);
    assert_eq!((a.type_id(), a.handle()), (7, 0));
    assert_eq!((b.type_id(), b.handle()), (7, 9));
    let d = PropertyListenerSubscription::new();
    assert_eq!((d.type_id(), d.handle()), (0, 0));
    let mut slot = PropertyManagerSlot::new();
    assert!(b.destroy(slot.instance()).is_err());
}

#[test]
fn range_int_validator_branches() -> PropertiesResult<()> {
    let mut calls = Recorded::new();
    let r = range_int_validator_with::<0, 10>(&WxAny::Int(11), None, &mut recorder(&mut calls))?;
    let e = r
        .as_deref()
        .and_then(|e| e.as_any().downcast_ref::<ValidationErrorTooLarge<i32>>());
    assert_eq!(e, Some(&ValidationErrorTooLarge::new(11, 10)));
    let r = range_int_validator_with::<0, 10>(&WxAny::Int(-1), None, &mut recorder(&mut calls))?;
    let e = r
        .as_deref()
        .and_then(|e| e.as_any().downcast_ref::<ValidationErrorTooSmall<i32>>());
    assert_eq!(e, Some(&ValidationErrorTooSmall::new(-1, 0)));
    // A wider signed integer passes CheckType<int>() and is truncated by As<int>().
    let r = range_int_validator_with::<0, 10>(
        &WxAny::Int((1 << 32) + 5),
        None,
        &mut recorder(&mut calls),
    )?;
    assert!(r.is_none());
    assert!(range_int_validator_with::<0, 10>(
        &WxAny::OptionalInt(None),
        None,
        &mut recorder(&mut calls)
    )?
    .is_none());
    assert!(calls.is_empty());
    // Anything else asserts and validates 0.
    let r = range_int_validator_with::<1, 10>(&WxAny::Bool(true), None, &mut recorder(&mut calls))?;
    let e = r
        .as_deref()
        .and_then(|e| e.as_any().downcast_ref::<ValidationErrorTooSmall<i32>>());
    assert_eq!(e, Some(&ValidationErrorTooSmall::new(0, 1)));
    assert_eq!(calls, [ASSERT_RANGE_INT]);
    Ok(())
}

#[test]
fn positive_validators() -> PropertiesResult<()> {
    let mut calls = Recorded::new();
    assert!(positive_int_validator_with(
        &WxAny::OptionalInt(Some(0)),
        None,
        &mut recorder(&mut calls)
    )?
    .is_none());
    assert!(
        positive_int_validator_with(&WxAny::Uint(5), None, &mut recorder(&mut calls))?.is_none()
    );
    assert_eq!(calls.len(), 1);
    let r = positive_ratio_validator_with(&WxAny::Double(1.5), None, &mut recorder(&mut calls))?;
    let e = r
        .as_deref()
        .and_then(|e| e.as_any().downcast_ref::<ValidationErrorTooLarge<f64>>());
    assert_eq!(
        e,
        Some(&ValidationErrorTooLarge::with_type(
            1.5,
            1.0,
            EdaDataType::Unitless
        ))
    );
    assert!(positive_ratio_validator_with(
        &WxAny::Double(f64::NAN),
        None,
        &mut recorder(&mut calls)
    )?
    .is_none());
    assert!(
        positive_ratio_validator_with(&WxAny::from_f32(0.5), None, &mut recorder(&mut calls))?
            .is_none()
    );
    let refused = positive_ratio_validator_with(&WxAny::Int(1), None, &mut recorder(&mut calls));
    assert!(matches!(refused, Err(PropertiesError::Undefined { .. })));
    assert_eq!(calls.last(), Some(&ASSERT_POSITIVE_RATIO));
    Ok(())
}

#[test]
fn float_nan_widening_keeps_sign_and_payload() {
    let signalling = f32::from_bits(0xff80_0001);
    assert!(matches!(
        WxAny::from_f32(signalling),
        WxAny::Double(d) if d.to_bits() == 0xfff8_0000_2000_0000
    ));
}

#[test]
fn error_formats() -> PropertiesResult<()> {
    let message = literal("bad", "test")?;
    let msg = ValidationErrorMsg::new(&message)?;
    assert_eq!(msg.format(None)?, message);
    let large = ValidationErrorTooLarge::new(3, 2);
    assert_eq!(large.data_type, EdaDataType::Distance);
    assert!(matches!(
        large.format(None),
        Err(PropertiesError::Undefined { .. })
    ));
    let provider = crate::property_validators::UnitsProvider::new();
    assert!(
        matches!(provider, Err(PropertiesError::Unported { unit, .. }) if unit == UNITS_PROVIDER_UNIT)
    );
    Ok(())
}

#[test]
fn optional_variant_bodies() -> PropertiesResult<()> {
    assert!(StdOptionalIntVariantData::new().is_err());
    assert!(StdOptionalIntVariantData::variant_data_factory(&WxAny::OptionalInt(Some(1))).is_err());
    assert!(matches!(
        StdOptionalDoubleVariantData::variant_data_factory(&WxAny::OptionalInt(Some(1))),
        Err(PropertiesError::Undefined { .. })
    ));
    Ok(())
}
