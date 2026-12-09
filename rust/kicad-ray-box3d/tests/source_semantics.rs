// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_ray_box3d::{Axis, BoundingBox, Classification, Error, Field, Ray, Vec3};
fn ray() -> Ray {
    Ray {
        origin: Vec3::default(),
        direction: Vec3 {
            x: 1.,
            y: 1.,
            z: 1.,
        },
        inverse: Vec3 {
            x: 1.,
            y: 1.,
            z: 1.,
        },
        classification: Classification(7),
        ray_id: 0,
        negative: [0; 3],
        slopes: [0.; 6],
        offsets: [0.; 6],
    }
}
fn bounds() -> BoundingBox {
    BoundingBox::from_fixture(
        Vec3 {
            x: -1.,
            y: -2.,
            z: -3.,
        },
        Vec3 {
            x: 1.,
            y: 2.,
            z: 3.,
        },
    )
}

#[test]
fn inside_start_preserves_negative_entry_instead_of_clamping() -> Result<(), Error> {
    let mut out = 100.;
    assert!(bounds().intersect_distance(&ray(), Some(&mut out))?);
    assert_eq!(out, -1.);
    Ok(())
}
#[test]
fn null_is_undefined_only_when_the_source_writes() -> Result<(), Error> {
    assert_eq!(
        bounds().intersect_distance(&ray(), None),
        Err(Error::UndefinedNullOutput)
    );
    let mut ray = ray();
    ray.origin.x = 2.;
    assert!(!bounds().intersect_distance(&ray, None)?);
    Ok(())
}
#[test]
fn rejected_call_keeps_even_a_signaling_nan_output_bit_pattern() -> Result<(), Error> {
    let mut ray = ray();
    ray.origin.x = 2.;
    let mut out = f32::from_bits(0x7f80_1234);
    assert!(!bounds().intersect_distance(&ray, Some(&mut out))?);
    assert_eq!(out.to_bits(), 0x7f80_1234);
    Ok(())
}
#[test]
fn ordered_comparisons_retain_first_nan_and_ignore_later_nan() -> Result<(), Error> {
    let mut ray = ray();
    ray.inverse.x = f32::from_bits(0x7f80_1234);
    let mut out = 0.;
    assert!(bounds().intersect_distance(&ray, Some(&mut out))?);
    assert_eq!(out.to_bits(), 0x7fc0_1234);
    ray.inverse.x = 1.;
    ray.inverse.y = f32::from_bits(0xffc0_4321);
    assert!(bounds().intersect_distance(&ray, Some(&mut out))?);
    assert_eq!(out, -1.);
    Ok(())
}
#[test]
fn equal_signed_zeros_do_not_replace_the_first_entry() -> Result<(), Error> {
    let box_ = BoundingBox::from_fixture(
        Vec3 {
            x: -0.,
            y: 0.,
            z: 0.,
        },
        Vec3 {
            x: 1.,
            y: 1.,
            z: 1.,
        },
    );
    let mut out = 1.;
    assert!(box_.intersect_distance(&ray(), Some(&mut out))?);
    assert_eq!(out.to_bits(), 0x8000_0000);
    Ok(())
}
#[test]
fn unknown_fixed_underlying_classifications_fall_through_without_a_write() -> Result<(), Error> {
    for class in [i32::MIN, -1, 26, i32::MAX] {
        let mut ray = ray();
        ray.classification = Classification(class);
        let mut out = 17.;
        assert!(!bounds().intersect(&ray));
        assert!(!bounds().intersect_distance(&ray, Some(&mut out))?);
        assert_eq!(out, 17.);
        assert!(!bounds().intersect_distance(&ray, None)?);
    }
    Ok(())
}

#[test]
fn output_alias_into_inverse_changes_the_next_distance_expression() -> Result<(), Error> {
    let mut bounds = bounds();
    let mut ray = ray();
    let (hit, out) = bounds.intersect_distance_aliased(&mut ray, Field::Inverse(Axis::Y))?;
    assert!(hit);
    assert_eq!(out, 2.);
    assert_eq!(ray.inverse.y, 2.);
    Ok(())
}
#[test]
fn output_alias_into_bounds_reads_the_updated_bound_before_the_next_write() -> Result<(), Error> {
    let mut bounds = BoundingBox::from_fixture(
        Vec3 {
            x: -5.,
            y: -2.,
            z: -10.,
        },
        Vec3 {
            x: 1.,
            y: 2.,
            z: 3.,
        },
    );
    let mut ray = ray();
    let (hit, out) = bounds.intersect_distance_aliased(&mut ray, Field::Min(Axis::Y))?;
    assert!(hit);
    assert_eq!(out, -5.);
    assert_eq!(bounds.min().y, -5.);
    Ok(())
}
