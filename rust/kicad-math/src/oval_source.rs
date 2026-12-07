// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad oval.cpp; copyright (C) 2014 CERN and The KiCad Developers.
//! Both oval.cpp definitions at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
use crate::eda_angle::{ANGLE_180, ANGLE_90};
use crate::math_util::{KimathLog, PINNED_LOG};
use crate::oval::*;
use crate::point_types::{TypedPoint2I, PT_CENTER, PT_END, PT_MID, PT_QUADRANT};
use crate::shape::{Shape, ShapeError, ShapeResult};
use crate::shape_arc::ShapeArc;
use crate::shape_line_chain::ShapeLineChain;
use crate::shape_line_chain_source_p001::{ProductionHost, SlcHost};
use crate::shape_segment::ShapeSegment;
use crate::trigo_header::{get_rotated, rotate_point_with};
use crate::Vector2;

pub const UNIT: &str = "libs.kimath.src.geometry.oval.application.ui.p001";

/// `KIGEOM::ConvertToChain`: two straight sides joined by two semicircular caps.
pub fn convert_to_chain(oval: &ShapeSegment) -> ShapeResult<ShapeLineChain> {
    convert_to_chain_with(oval, &mut ProductionHost)
}

/// The same complete body with the chain's assertion host supplied by the caller.
pub fn convert_to_chain_with(
    oval: &ShapeSegment,
    host: &mut dyn SlcHost,
) -> ShapeResult<ShapeLineChain> {
    let seg = oval.get_seg();
    let perp = get_rotated(seg.b.try_sub(seg.a)?, ANGLE_90)?.resize(oval.get_width() / 2)?;
    let mut chain = ShapeLineChain::new();
    chain.append(seg.a.try_sub(perp)?, false)?;
    chain.append_arc_with(
        &ShapeArc::from_center_start_angle(seg.a, seg.a.try_sub(perp)?, ANGLE_180, 0)?,
        host,
    )?;
    chain.append(seg.b.try_add(perp)?, false)?;
    chain.append_arc_with(
        &ShapeArc::from_center_start_angle(seg.b, seg.b.try_add(perp)?, ANGLE_180, 0)?,
        host,
    )?;
    chain.set_closed_with(true, host)?;
    Ok(chain)
}

/// `KIGEOM::GetOvalKeyPoints`: preserve flag tests, insertion order, integer halves and types.
/// Flags are the header's unsigned int, including unknown bits.
pub fn get_oval_key_points(
    oval: &ShapeSegment,
    flags: OvalKeyPointFlags,
) -> ShapeResult<Vec<TypedPoint2I>> {
    get_oval_key_points_with(oval, flags, &PINNED_LOG)
}

/// Same body with an explicit wx overflow-log host for rotation continuations.
pub fn get_oval_key_points_with(
    oval: &ShapeSegment,
    flags: OvalKeyPointFlags,
    log: &dyn KimathLog,
) -> ShapeResult<Vec<TypedPoint2I>> {
    let half_width = oval.get_width() / 2;
    let half_len = oval.get_total_length()? / 2;
    let rotation = oval.get_angle()? - ANGLE_90;
    let mut points = Vec::new();
    // At most 15 points; reserve fallibly before bounded pushes.
    points
        .try_reserve_exact(15)
        .map_err(|_| ShapeError::Allocation)?;
    let enabled = |flag| flags & flag as u32 != 0;
    if enabled(OVAL_CENTER) {
        points.push(TypedPoint2I::new(Vector2::new(0, 0), PT_CENTER));
    }
    if enabled(OVAL_SIDE_MIDPOINTS) {
        points.push(TypedPoint2I::new(Vector2::new(half_width, 0), PT_MID));
        points.push(TypedPoint2I::new(Vector2::new(-half_width, 0), PT_MID));
    }
    if enabled(OVAL_CAP_TIPS) {
        let kind = if rotation.is_cardinal() {
            PT_QUADRANT
        } else {
            PT_END
        };
        points.push(TypedPoint2I::new(Vector2::new(0, half_len), kind));
        points.push(TypedPoint2I::new(Vector2::new(0, -half_len), kind));
    }
    let distance = half_len
        .checked_sub(half_width)
        .ok_or(ShapeError::Undefined)?;
    if enabled(OVAL_CAP_CENTERS) {
        points.push(TypedPoint2I::new(Vector2::new(0, distance), PT_CENTER));
        points.push(TypedPoint2I::new(
            Vector2::new(0, distance.checked_neg().ok_or(ShapeError::Undefined)?),
            PT_CENTER,
        ));
    }
    if enabled(OVAL_SIDE_ENDS) {
        let neg_distance = distance.checked_neg().ok_or(ShapeError::Undefined)?;
        for point in [
            Vector2::new(half_width, distance),
            Vector2::new(half_width, neg_distance),
            Vector2::new(-half_width, distance),
            Vector2::new(-half_width, neg_distance),
        ] {
            points.push(TypedPoint2I::new(point, PT_END));
        }
    }
    if enabled(OVAL_CARDINAL_EXTREMES) && !rotation.is_cardinal() {
        let radial = Vector2::new(0, half_width);
        let mut radial_rotation = rotation;
        radial_rotation.normalize90();
        let mut to_x = radial;
        rotate_point_with(&mut to_x, radial_rotation, log)?;
        radial_rotation -= ANGLE_90;
        radial_rotation.normalize90();
        let mut to_y = radial;
        rotate_point_with(&mut to_y, radial_rotation, log)?;
        let top = Vector2::new(0, distance);
        let bottom = Vector2::new(0, distance.checked_neg().ok_or(ShapeError::Undefined)?);
        for point in [
            top.try_add(to_y)?,
            top.try_add(to_x)?,
            bottom.try_sub(to_y)?,
            bottom.try_sub(to_x)?,
        ] {
            points.push(TypedPoint2I::new(point, PT_QUADRANT));
        }
    }
    for point in &mut points {
        rotate_point_with(&mut point.point, -rotation, log)?;
        point.point.add_assign(oval.get_center()?)?;
    }
    Ok(points)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::ShapeLineChainBase;
    fn backend(_: &mut dyn FnMut() -> ShapeResult<ShapeSegment>) -> ShapeResult<Box<dyn Shape>> {
        Err(ShapeError::Allocation)
    }
    #[test]
    fn odd_halves_and_cap_types_preserve_the_source_order() -> ShapeResult<()> {
        let oval = ShapeSegment::from_points(Vector2::new(0, 0), Vector2::new(5, 0), 3, backend);
        let pts = get_oval_key_points(&oval, (OVAL_CENTER | OVAL_CAP_TIPS) as u32)?;
        assert_eq!(
            pts,
            vec![
                TypedPoint2I::new(Vector2::new(3, 0), PT_CENTER),
                TypedPoint2I::new(Vector2::new(7, 0), PT_QUADRANT),
                TypedPoint2I::new(Vector2::new(-1, 0), PT_QUADRANT),
            ]
        );
        let diagonal =
            ShapeSegment::from_points(Vector2::new(0, 0), Vector2::new(50, 50), 20, backend);
        let pts = get_oval_key_points(&diagonal, (OVAL_CAP_TIPS | OVAL_CARDINAL_EXTREMES) as u32)?;
        assert_eq!(pts.len(), 6);
        assert_eq!(
            pts.iter().map(|p| p.types).collect::<Vec<_>>(),
            vec![
                PT_END,
                PT_END,
                PT_QUADRANT,
                PT_QUADRANT,
                PT_QUADRANT,
                PT_QUADRANT
            ]
        );
        Ok(())
    }
    #[test]
    fn ignored_flags_still_evaluate_the_unconditional_total_length() {
        let oval =
            ShapeSegment::from_points(Vector2::new(0, 0), Vector2::new(1, 0), i32::MAX, backend);
        assert_eq!(
            get_oval_key_points(&oval, 0x8000_0000),
            Err(ShapeError::Undefined)
        );
    }
    #[test]
    fn zero_width_chain_reaches_the_successful_closed_continuation() -> ShapeResult<()> {
        let oval = ShapeSegment::from_points(Vector2::new(0, 0), Vector2::new(10, 0), 0, backend);
        let chain = convert_to_chain(&oval)?;
        assert!(chain.is_closed());
        assert_eq!(chain.cpoints(), &[Vector2::new(0, 0), Vector2::new(10, 0)]);
        assert!(chain.carcs().is_empty());
        Ok(())
    }
}
