// SPDX-License-Identifier: GPL-3.0-or-later
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use crate::array_axis::{ArrayAxis, NumberingType};
use crate::array_options::{
    ArrayCircularOptions, ArrayGridOptions, ArrayOptions, ArrayOptionsApi, ArrayTypeT,
};
use crate::base_set::{and, or, xor, BaseSet, SetBitsReverseIterator};
use crate::base_units::{EdaIuScale, PCB_IU_SCALE, SCH_IU_SCALE};
use crate::common::{CommonApi, Deferred, ResolutionContext};
use crate::config_map::{get_config_for_val, get_val_from_config};
use crate::Error;
use alloc::vec::Vec;
use core::cmp::Ordering;

fn set_of(size: u64, bits: &[u64]) -> BaseSet {
    let mut s = BaseSet::new(size).unwrap();
    for &b in bits {
        s.set(b).unwrap();
    }
    s
}

#[test]
fn single_bit_writes_grow_the_set() {
    let mut s = BaseSet::new(3).unwrap();
    s.set(70).unwrap();
    assert_eq!(s.size(), 71);
    assert_eq!(s.blocks(), &[0, 1 << 6]);
    s.reset(80).unwrap();
    assert_eq!(s.size(), 81);
    s.flip(1).unwrap();
    assert_eq!(s.fmt_hex().unwrap(), "00040_00000000_00000002");
}

#[test]
fn set_of_size_max_wraps_and_is_refused() {
    let mut s = BaseSet::new(5).unwrap();
    assert!(matches!(s.set(u64::MAX), Err(Error::Undefined { .. })));
    // resize( pos + 1 ) ran first: the set is empty.
    assert_eq!(s.size(), 0);
}

#[test]
fn reads_past_the_count_inside_the_blocks_are_defined() {
    let s = BaseSet::new(3).unwrap();
    assert_eq!(s.get(63), Ok(false));
    assert!(matches!(s.get(64), Err(Error::Undefined { .. })));
}

#[test]
fn compound_operators_resize_like_the_header() {
    let a = set_of(4, &[0, 3]);
    let b = set_of(70, &[3, 69]);
    let r = and(&a, &b).unwrap();
    assert_eq!(r.size(), 70);
    assert_eq!(r.blocks(), &[8, 0]);
    let r = or(&b, &a).unwrap();
    assert_eq!(r.size(), 70);
    assert_eq!(r.blocks(), &[9, 32]);
    let r = xor(&b, &a).unwrap();
    assert_eq!(r.blocks(), &[1, 32]);
    let n = a.not().unwrap();
    assert_eq!(n.blocks(), &[6]);
}

#[test]
fn compare_is_lexicographic_from_bit_zero() {
    let a = set_of(4, &[1]);
    let b = set_of(4, &[0]);
    assert_eq!(a.compare(&b), -1);
    assert!(a.lt(&b));
    assert_eq!(b.compare(&a), 1);
    let c = set_of(5, &[1]);
    assert_eq!(a.compare(&c), -1);
    assert_eq!(c.compare(&a), 1);
    assert_eq!(a.compare(&a.try_clone().unwrap()), 0);
}

#[test]
fn formatting_and_parsing() {
    let s = set_of(10, &[0, 4, 9]);
    assert_eq!(s.fmt_bin().unwrap(), "10|0001_0001");
    assert_eq!(s.fmt_hex().unwrap(), "211");
    // aStart inside a larger array (one byte before it, which is never read).
    let mut t = BaseSet::new(10).unwrap();
    assert_eq!(t.parse_hex_at(b"f2_11", 1, 4).unwrap(), 4);
    assert_eq!(t, s);
    // The terminating non-hex byte is consumed.
    let mut u = BaseSet::new(10).unwrap();
    assert_eq!(u.parse_hex_at(b"1zz1", 1, 3).unwrap(), 2);
    assert_eq!(u.blocks(), &[1]);
    // Nothing consumed leaves the set unchanged.
    let mut v = set_of(10, &[3]);
    assert_eq!(v.parse_hex_at(b"1", 1, 0).unwrap(), 0);
    assert_eq!(v.blocks(), &[8]);
    // A negative count reaching no further back than aStart - 1's array start is defined.
    assert_eq!(v.parse_hex_at(b"111", 2, -1).unwrap(), 0);
    assert!(v.parse_hex_at(b"111", 2, -2).is_err());
    // Reading beyond the buffer, or aStart beyond it.
    assert!(v.parse_hex_at(b"111", 2, 2).is_err());
    assert!(v.parse_hex_at(b"111", 4, 0).is_err());
    // aStart at the start of the buffer: every call forms aStart - 1 before it.
    let before = Error::Undefined {
        operation: crate::base_set::PARSE_HEX_BEFORE_BUFFER,
    };
    assert_eq!(v.parse_hex_str(b"2_11"), Err(before));
    assert_eq!(v.parse_hex_str(b""), Err(before));
    assert_eq!(v.parse_hex(b"12", 1), Err(before));
    assert_ne!(v.parse_hex(b"12", 3), Err(before));
    assert!(v.parse_hex(b"12", 3).is_err());
    assert!(v.parse_hex(b"12", -1).is_err());
    assert_eq!(v.blocks(), &[8]);
}

#[test]
fn iterators_and_hash() {
    let s = set_of(70, &[2, 65]);
    let bits: Vec<u64> = {
        let mut out = Vec::new();
        let mut it = s.set_bits_begin();
        let end = s.set_bits_end();
        while it != end {
            out.push(it.deref());
            it.inc();
        }
        out
    };
    assert_eq!(bits, [2, 65]);
    let mut rit = s.set_bits_rbegin().unwrap();
    assert_eq!(rit.deref(), 65);
    rit.inc().unwrap();
    assert_eq!(rit.deref(), 2);
    rit.inc().unwrap();
    assert!(rit == s.set_bits_rend().unwrap());
    let mut lowest = SetBitsReverseIterator::new(&s, -1).unwrap();
    assert_eq!(lowest.deref(), -1);
    lowest.inc().unwrap();
    assert_eq!(lowest.deref(), -2);
    assert!(SetBitsReverseIterator::new(&s, 128).is_err());

    let b = s.begin();
    let e = s.end();
    assert_eq!(e.sub(&b), Ok(70));
    assert_eq!(b.add(2).deref(), Ok(true));
    assert_eq!(b.partial_cmp(&e), Some(Ordering::Less));
    let other = BaseSet::new(70).unwrap();
    assert_eq!(b.partial_cmp(&other.begin()), None);
    assert!(b != other.begin());

    let h = set_of(3, &[0, 2]);
    assert_eq!(h.std_hash(), 31 * 31 + 1);
}

#[test]
fn unallocatable_sizes_are_resource_refusals() {
    // Optimized builds can eliminate allocations of otherwise unobserved state.
    // Keep the request and receiver opaque so this exercises the allocator path.
    assert!(matches!(
        BaseSet::new(core::hint::black_box(u64::MAX)),
        Err(Error::ResourceLimit { .. })
    ));
    let mut s = BaseSet::new(1).unwrap();
    let result = core::hint::black_box(&mut s)
        .set(core::hint::black_box(u64::MAX - 1))
        .map(|_| ());
    assert!(matches!(result, Err(Error::ResourceLimit { .. })));
    assert_eq!(s.size(), 1);
    assert_eq!(s.blocks(), &[0]);
}

#[test]
fn scales_and_conversions() {
    assert_eq!(PCB_IU_SCALE.mm_to_iu(1.5), Ok(1_500_000));
    assert_eq!(PCB_IU_SCALE.mm_to_iu(-1.5), Ok(-1_500_000));
    assert!(PCB_IU_SCALE.mm_to_iu(3000.0).is_err());
    assert!(PCB_IU_SCALE.mm_to_iu(f64::NAN).is_err());
    assert_eq!(SCH_IU_SCALE.mils_to_iu(100), Ok(25400));
    assert_eq!(PCB_IU_SCALE.iu_to_nm(7), Ok(7));
    assert!(EdaIuScale::new(1e-13).iu_to_nm(1).is_err());
    assert!(EdaIuScale::new(1e-3).iu_to_nm(i32::MAX).is_ok());
    assert!(EdaIuScale::new(1e-6).iu_to_nm(i32::MAX).is_err());
}

#[test]
fn array_options_members() {
    let mut o = ArrayOptions::new(ArrayTypeT::ARRAY_CIRCULAR);
    assert!(!o.get_numbering_start_is_specified());
    o.set_numbering_start_is_specified(true);
    assert!(!o.get_numbering_start_is_specified());
    o.set_should_number(true);
    assert!(o.get_numbering_start_is_specified());
    assert!(ArrayAxis::type_is_numeric(NumberingType::NUMBERING_HEX));
    assert!(!ArrayAxis::type_is_numeric(
        NumberingType::NUMBERING_ALPHA_FULL
    ));
    let actual = ArrayGridOptions::new().unwrap();
    assert_eq!(
        actual.pri_axis.state(),
        (NumberingType::NUMBERING_NUMERIC, 0, 1, false)
    );
    assert_eq!(actual.sec_axis.state(), actual.pri_axis.state());
    assert_eq!(
        ArrayCircularOptions::new().unwrap().axis.state(),
        actual.pri_axis.state()
    );
    let mut calls = 0;
    let grid = ArrayGridOptions::construct_with(&mut || {
        calls += 1;
        Ok(ArrayAxis::from_state((
            NumberingType::NUMBERING_NUMERIC,
            calls,
            1,
            false,
        )))
    })
    .unwrap();
    assert_eq!(grid.pri_axis.state().1, 1);
    assert_eq!(grid.sec_axis.state().1, 2);
    assert!(grid.horizontal_then_vertical && grid.stagger_rows);
    assert!(grid.get_array_size().is_err());
    assert!(NumberingType::try_new(4).is_err());
}

#[test]
fn config_maps_and_defaults() {
    let map = [(3, 30i64), (4, 40), (3, 50)];
    assert_eq!(get_config_for_val(&map, &3), Ok(30));
    assert_eq!(get_config_for_val(&map, &9), Ok(30));
    assert_eq!(get_val_from_config(&map, 50), Ok(3));
    assert_eq!(get_val_from_config(&map, 40), Ok(4));
    let empty: [(i32, i64); 0] = [];
    assert!(get_config_for_val(&empty, &1).is_err());
    assert!(get_val_from_config(&empty, 1).is_err());
    let s = kicad_map_helpers::wx_string::WxString::default();
    assert!(matches!(
        Deferred.expand_text_vars_resolver(&s, None, ResolutionContext::FOR_URI),
        Err(Error::Unported { .. })
    ));
}
