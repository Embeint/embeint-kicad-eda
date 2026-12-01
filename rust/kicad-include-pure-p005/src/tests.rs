// SPDX-License-Identifier: GPL-3.0-or-later
use crate::origin_transforms::{
    from_display_abs_value, from_display_rel_value, to_display_abs, to_display_abs_value,
    to_display_rel_value, CoordTypes, OriginTransforms, OriginTransformsBase,
};
use crate::property_holder::{PropertyHolder, PropertyMixin};
use crate::r_divider_solver::{RDivider, RDividerLeg};
use crate::std_any::{StdAny, StdString, TypeInfo, Void};
use crate::std_hashtable::{PrimeRehashPolicy, UnorderedMap};
use crate::{Error, Result, COMMON_UI_P029};
use alloc::vec::Vec;
use kicad_math::eda_angle::EdaAngle;
use kicad_math::Vector2;

#[test]
fn rehash_policy_follows_libstdcxx() {
    let mut policy = PrimeRehashPolicy::new();
    // The first insertion into a one-bucket map: max( 1, 11 ) buckets, then _M_next_bkt( 12 ).
    assert_eq!(policy.need_rehash(1, 0, 1), (true, 13));
    assert_eq!(policy.next_resize(), 13);
    assert_eq!(policy.need_rehash(13, 12, 1), (false, 0));
    // The 14th element: max( floor( 14 ) + 1, 26 ) = 26 -> 29.
    assert_eq!(policy.need_rehash(13, 13, 1), (true, 29));
    assert_eq!(policy.next_resize(), 29);
    let mut policy = PrimeRehashPolicy::new();
    assert_eq!(policy.next_bkt(0), 1);
    assert_eq!(policy.next_resize(), 0);
    assert_eq!(policy.next_bkt(14), 17);
    assert_eq!(policy.next_bkt(u64::MAX), 18_446_744_073_709_551_557);
    assert_eq!(policy.next_resize(), u64::MAX);
}

fn keys(map: &UnorderedMap<StdAny>) -> Result<Vec<Vec<u8>>> {
    Ok(map
        .entries()?
        .into_iter()
        .map(|(k, _)| k.to_vec())
        .collect())
}

#[test]
fn map_keeps_one_bucket_until_the_first_insertion() -> Result<()> {
    let mut map = UnorderedMap::<StdAny>::new();
    assert_eq!(map.bucket_count(), 1);
    map.index_or_insert(b"a")?;
    assert_eq!(map.bucket_count(), 13);
    for i in 0..40u8 {
        map.index_or_insert(&[b'k', i])?;
    }
    assert_eq!(map.len(), 41);
    let before = keys(&map)?;
    let copy = map.try_clone()?;
    assert_eq!(keys(&copy)?, before);
    assert_eq!(copy.bucket_count(), map.bucket_count());
    for i in (0..40u8).step_by(3) {
        assert_eq!(map.erase(&[b'k', i])?, 1);
        assert_eq!(map.erase(&[b'k', i])?, 0);
    }
    assert_eq!(map.len(), 41 - 14);
    let moved = map.take();
    assert_eq!(map.bucket_count(), 1);
    assert!(map.is_empty());
    assert_eq!(moved.len(), 27);
    Ok(())
}

#[test]
fn holder_stores_decayed_values_and_anys() -> Result<()> {
    let mut props = PropertyHolder::new();
    assert!(props.is_valid());
    assert!(props.set_property(b"persist", true)?);
    assert_eq!(props.get_property::<bool>(b"persist")?, Some(true));
    assert_eq!(props.get_property::<i32>(b"persist")?, None);
    assert!(!props.get_property_or(b"missing", false)?);
    assert!(props.set_property(b"empty", StdAny::new())?);
    let empty = props.get_property_type(b"empty")?.map(|t| t.name());
    assert_eq!(empty, Some(&b"v"[..]));
    assert!(props.has_property_of_type::<Void>(b"empty")?);
    assert!(props.set_property(b"label", StdString::from_bytes(b"x")?)?);
    assert_eq!(
        props.get_property::<StdString>(b"label")?,
        Some(StdString::from_bytes(b"x")?)
    );
    assert_eq!(props.size(), 3);
    assert!(props.remove_property(b"label")?);
    assert!(!props.remove_property(b"label")?);
    assert!(props.clear());
    assert!(props.empty());
    assert_eq!(props.bucket_count(), 13);
    assert!(TypeInfo::of::<i32>() != TypeInfo::of::<u32>());
    Ok(())
}

#[test]
fn holder_moves_reset_the_source_map() -> Result<()> {
    let mut a = PropertyHolder::new();
    a.set_property(b"x", 1_i32)?;
    let b = PropertyHolder::take_from(&mut a);
    assert!(a.is_valid());
    assert_eq!(a.size(), 0);
    assert_eq!(a.bucket_count(), 1);
    assert_eq!(b.get_property::<i32>(b"x")?, Some(1));
    assert!(PropertyHolder::safe_cast(Some(&b)).is_some());
    assert!(PropertyHolder::safe_cast(None).is_none());
    assert!(PropertyHolder::safe_delete_void(Some(
        alloc::boxed::Box::new(b)
    )));
    assert!(!PropertyHolder::safe_delete(None));
    let mut mixin = PropertyMixin::new();
    mixin.set_property(b"w", 200_i32)?;
    assert_eq!(mixin.get_property_or(b"w", 0_i32)?, 200);
    assert!(mixin.get_property_holder().is_valid());
    Ok(())
}

#[test]
fn origin_values_refuse_signed_overflow() {
    assert_eq!(to_display_rel_value(5_i32, true), Ok(-5));
    assert_eq!(to_display_rel_value(0_i32, true), Ok(0));
    assert!(matches!(
        to_display_rel_value(i32::MIN, true),
        Err(Error::Undefined { .. })
    ));
    assert_eq!(to_display_rel_value(i32::MIN, false), Ok(i32::MIN));
    assert!(matches!(
        to_display_abs_value(i32::MIN, 1, false),
        Err(Error::Undefined { .. })
    ));
    assert_eq!(to_display_abs_value(10_i64, 3, true), Ok(-7));
    assert_eq!(from_display_abs_value(10_i64, 3, true), Ok(-7));
    assert_eq!(
        from_display_rel_value(-0.0_f64, true).map(f64::to_bits),
        Ok((-0.0_f64).to_bits())
    );
    assert_eq!(
        to_display_abs_value(f64::NAN, 0, true).map(|v| v.is_sign_negative()),
        Ok(!f64::NAN.is_sign_negative())
    );
    assert!(CoordTypes::try_new(8).is_err());
    assert_eq!(CoordTypes::try_new(7).map(CoordTypes::value), Ok(7));
}

#[test]
fn base_transforms_defer_to_their_unit() {
    let base = OriginTransformsBase;
    let deferred = to_display_abs(&base, &Vector2::new(1_i32, 2));
    assert!(matches!(
        deferred,
        Err(Error::Unported { unit, .. }) if unit == COMMON_UI_P029
    ));
    let angle = EdaAngle::new(1.0, kicad_math::eda_angle::AngleUnit::Degrees);
    assert!(base
        .to_display_angle(&angle, CoordTypes::NOT_A_COORD)
        .is_err());
}

#[test]
fn divider_equality_is_memberwise_ieee() {
    let leg = RDividerLeg {
        value: -0.0,
        ..RDividerLeg::default()
    };
    assert!(leg.eq(&RDividerLeg::default()));
    let nan = RDividerLeg {
        a: f64::NAN,
        ..RDividerLeg::default()
    };
    assert!(!nan.eq(&nan));
    assert!(RDivider::default().eq(&RDivider::default()));
}

/// A value whose copy constructor counts its calls: `T( const T& )` increments the counter.
struct Counted(i32, alloc::rc::Rc<core::cell::Cell<u32>>);

impl crate::std_any::StdType for Counted {
    const TYPE_NAME: &'static [u8] = b"7Counted";
}

impl crate::std_any::CopyConstructible for Counted {
    fn copy(&self) -> Result<Self> {
        self.1.set(self.1.get() + 1);
        Ok(Self(self.0, self.1.clone()))
    }
}

impl crate::std_any::AnyValue for Counted {}

impl crate::std_any::AnyAssign for Counted {
    fn assign_to(self, target: &mut StdAny) -> Result<()> {
        *target = StdAny::from_value(self);
        Ok(())
    }
}

#[test]
fn property_reads_copy_as_the_reference_does() -> Result<()> {
    let copies = alloc::rc::Rc::new(core::cell::Cell::new(0));
    let mut holder = PropertyHolder::new();
    // An rvalue argument is moved into the std::any: no copy.
    holder.set_property(b"k", Counted(7, copies.clone()))?;
    assert_eq!(copies.get(), 0);
    // any_cast<T>( const any& ) copies once; the optional is move-constructed from it.
    assert_eq!(holder.get_property::<Counted>(b"k")?.map(|c| c.0), Some(7));
    assert_eq!(copies.replace(0), 1);
    // GetPropertyOr's `return *aValue;` copies a second time.
    assert_eq!(
        holder.get_property_or(b"k", Counted(1, copies.clone()))?.0,
        7
    );
    assert_eq!(copies.replace(0), 2);
    // The default is forwarded (moved): no copy, found or mismatched.
    assert_eq!(
        holder.get_property_or(b"x", Counted(3, copies.clone()))?.0,
        3
    );
    holder.set_property(b"i", 5_i32)?;
    assert_eq!(
        holder.get_property_or(b"i", Counted(4, copies.clone()))?.0,
        4
    );
    assert_eq!(holder.get_property::<i32>(b"k")?, None);
    assert_eq!(copies.get(), 0);
    // The holder's copy constructor copies each stored value once.
    let copy = holder.try_clone()?;
    assert_eq!(copies.replace(0), 1);

    let mut mixin = PropertyMixin::new();
    mixin.set_property(b"k", Counted(9, copies.clone()))?;
    assert_eq!(mixin.get_property::<Counted>(b"k")?.map(|c| c.0), Some(9));
    assert_eq!(copies.replace(0), 1);
    assert_eq!(
        mixin.get_property_or(b"k", Counted(1, copies.clone()))?.0,
        9
    );
    assert_eq!(copies.replace(0), 2);
    assert_eq!(
        mixin.get_property_or(b"x", Counted(2, copies.clone()))?.0,
        2
    );
    assert_eq!(copies.get(), 0);
    drop(copy);
    Ok(())
}
