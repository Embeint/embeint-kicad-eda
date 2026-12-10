// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_gerber_values::*;
#[test]
fn cpp_enum_domains_include_unnamed_values() -> Result<(), UndefinedEnum> {
    for x in 0..=15 {
        assert_eq!(ParmType::try_from(x)?.value(), x);
    }
    for x in [-2147483648, -1, 16, 2147483647] {
        assert!(ParmType::try_from(x).is_err());
    }
    for x in -32..=31 {
        assert_eq!(PrimitiveId::try_from(x)?.value(), x);
    }
    for x in [-2147483648, -33, 32, 2147483647] {
        assert!(PrimitiveId::try_from(x).is_err());
    }
    Ok(())
}
#[test]
fn evaluation_and_parameter_entries_have_different_operator_contracts() -> Result<(), UndefinedEnum>
{
    let priorities = [0, 0, 0, 1, 1, 2, 2, 3, 3, 0, 0, 0, 0, 0, 0, 0];
    for (i, p) in priorities.into_iter().enumerate() {
        let k = ParmType::try_from(i as i32)?;
        let eval = AmParamEval::operator(k);
        let item = AmParamItem::indexed(k, -1);
        assert_eq!(eval.is_operator(), i != 0);
        assert_eq!(eval.priority(), p);
        assert_eq!(AmParamEval::priority_of(k), p);
        assert_eq!(item.is_operator(), (3..=6).contains(&i));
        assert_eq!(item.is_operand(), i == 1 || i == 2);
        assert_eq!(item.is_deferred(), i == 2);
    }
    Ok(())
}
#[test]
fn exact_number_words_are_not_quieted_or_normalized() -> Result<(), UndefinedEnum> {
    for word in [
        0,
        0x8000000000000000,
        1,
        0x7ff123456789abcd,
        0xfff854321abcdef0,
    ] {
        let x = f64::from_bits(word);
        let k = ParmType::try_from(2)?;
        assert_eq!(AmParamEval::number(x).value().to_bits(), word);
        assert_eq!(AmParamItem::number(k, x).value().to_bits(), word);
        let mut item = AmParamItem::indexed(k, i32::MIN);
        item.set_value(x);
        assert_eq!(item.kind(), k);
        assert_eq!(item.index(), 0x80000000);
        assert_eq!(item.value().to_bits(), word);
    }
    Ok(())
}
#[test]
fn index_cast_and_default_constructor_preserve_unsigned_contract() {
    let mut p = AmParam::new();
    assert_eq!(p.index(), u32::MAX);
    assert!(p.items().is_empty());
    for x in [i32::MIN, -1, 0, 1, i32::MAX] {
        p.set_index(x);
        assert_eq!(p.index(), x as u32);
    }
}
#[test]
fn primitive_defaults_and_owned_parameters_are_independent() {
    let mut primitive = AmPrimitive::with_default_id(true);
    assert_eq!(primitive.id, PrimitiveId::UNKNOWN);
    assert_eq!(primitive.local_param_level, 0);
    assert!(primitive.metric);
    assert!(primitive.params.is_empty());
    let mut p = AmParam::new();
    p.set_index(-7);
    primitive.params.push(p.clone());
    p.set_index(4);
    assert_eq!(primitive.params[0].index(), (-7i32) as u32);
    drop(primitive);
    assert_eq!(p.index(), 4);
}
#[test]
fn drill_reset_restores_both_unit_formats() {
    let mut v = ExcellonDefaults {
        units_mm: true,
        leading_zero: false,
        mm_integer: i32::MIN,
        mm_mantissa: -1,
        inch_integer: i32::MAX,
        inch_mantissa: 0,
    };
    v.reset();
    assert!(!v.units_mm);
    assert!(v.leading_zero);
    assert_eq!(
        [v.mm_integer, v.mm_mantissa, v.inch_integer, v.inch_mantissa],
        [3, 3, 2, 4]
    );
    v.reset();
    assert_eq!(v.inch_mantissa, 4);
}
#[test]
fn diff_result_reuses_three_independent_canonical_polygon_sets() {
    let mut v = GerberDiffResult::default();
    for x in [
        v.reference_area,
        v.comparison_area,
        v.overlap_area,
        v.additions_area,
        v.removals_area,
        v.additions_percent,
        v.removals_percent,
        v.net_change_percent,
    ] {
        assert_eq!(x.to_bits(), 0);
    }
    assert_eq!(
        [
            v.overlap.outline_count(),
            v.additions.outline_count(),
            v.removals.outline_count()
        ],
        [0; 3]
    );
    v.overlap.harness_polys_mut().push(Vec::new());
    assert_eq!(
        [
            v.overlap.outline_count(),
            v.additions.outline_count(),
            v.removals.outline_count()
        ],
        [1, 0, 0]
    );
    assert_eq!(GerberDiffResult::default().overlap.outline_count(), 0);
}
