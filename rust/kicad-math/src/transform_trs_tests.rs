// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::math_util::{overflow_message, LogEvent, RecordingLog, UNIT as LOG_UNIT};

/// The production host's deferral at util.cpp's `wxOnAssert`.
const DEFERRED: TrsError = TrsError::Unported {
    upstream: "wxOnAssert",
    unit: LOG_UNIT,
};

/// The overflow messages a returning host recorded, in call order.
fn logged(log: &RecordingLog) -> Vec<String> {
    log.events()
        .into_iter()
        .map(|event| match event {
            LogEvent::Assert(call) => call.message,
            LogEvent::Log(call) => call.message,
        })
        .collect()
}

const NAN_A: u64 = 0x7ff8_0000_0000_00aa;
const NAN_B: u64 = 0xfff8_0000_0000_00bb;

fn trs(t: (i32, i32), degrees: f64, sx: f64, sy: f64) -> TransformTrs {
    TransformTrs::new(Vector2::new(t.0, t.1), EdaAngle::degrees(degrees), sx, sy)
}

#[test]
fn apply_scales_rotates_then_translates() {
    let t = trs((10, 20), 90.0, 2.0, 3.0);
    // (1, 1) -> (2, 3) -> rotated 90 degrees (x, y) -> (y, -x) = (3, -2) -> + (10, 20).
    assert_eq!(t.apply_d(Vector2::new(1.0, 1.0)), Vector2::new(13.0, 18.0));
    assert_eq!(t.apply_i(Vector2::new(1, 1)), Ok(Vector2::new(13, 18)));
    assert_eq!(
        t.inverse_apply_d(Vector2::new(13.0, 18.0)),
        Vector2::new(1.0, 1.0)
    );
    assert_eq!(
        t.inverse_apply_i(Vector2::new(13, 18)),
        Ok(Vector2::new(1, 1))
    );
}

#[test]
fn rounding_overflow_logs_on_the_selected_host() {
    let t = trs((0, 0), 0.0, 1e10, -1e10);
    // The production host defers at the first wxOnAssert.
    assert_eq!(t.apply_i(Vector2::new(1, 0)), Err(DEFERRED));
    // A returning host gets the saturated value; y (-1e10) is rounded and logged before x.
    let log = RecordingLog::default();
    assert_eq!(
        t.apply_i_with(Vector2::new(1, 1), &log),
        Ok(Vector2::new(i32::MAX, i32::MIN))
    );
    assert_eq!(
        logged(&log),
        [overflow_message(-1e10, "i"), overflow_message(1e10, "i")]
    );
    let log = RecordingLog::default();
    assert_eq!(
        t.inverse_apply_i_with(Vector2::new(0, 1), &log),
        Ok(Vector2::new(0, 0))
    );
    assert!(logged(&log).is_empty());
    let shrink = trs((0, 0), 0.0, 1e-10, 1.0);
    let log = RecordingLog::default();
    assert_eq!(
        shrink.inverse_apply_i_with(Vector2::new(-1, 2), &log),
        Ok(Vector2::new(i32::MIN, 2))
    );
    // -1 / 1e-10, the quotient InverseApply computes.
    assert_eq!(logged(&log), [overflow_message(-1.0 / 1e-10, "i")]);
    assert_eq!(shrink.inverse_apply_i(Vector2::new(-1, 2)), Err(DEFERRED));
}

#[test]
fn rescale_around_keeps_the_fixed_point() {
    let t = trs((10, 0), 0.0, 1.0, 1.0);
    let r = t.rescale_around(Vector2::new(0, 0), 2.0, 3.0);
    assert_eq!(
        r.map(|r| (r.translate(), r.scale_x(), r.scale_y())),
        Ok((Vector2::new(20, 0), 2.0, 3.0))
    );
    // The int difference of the translation and the fixed point is undefined on overflow.
    let far = trs((i32::MAX, 0), 0.0, 1.0, 1.0);
    assert_eq!(
        far.rescale_around(Vector2::new(-1, 0), 1.0, 1.0),
        Err(TrsError::Undefined)
    );
    // A NaN aSx makes the offset NaN, and KiROUND of the new position logs its overflow: the
    // production host defers, a returning host gets KiROUND's 0 with the scales multiplied.
    let nan = f64::from_bits(NAN_B);
    assert_eq!(
        t.rescale_around(Vector2::new(0, 0), nan, 1.0)
            .map(|r| r.translate()),
        Err(DEFERRED)
    );
    let log = RecordingLog::default();
    let r = t.rescale_around_with(Vector2::new(0, 0), nan, 1.0, &log);
    assert_eq!(
        r.map(|r| (r.translate(), r.scale_x().to_bits(), r.scale_y())),
        Ok((Vector2::new(0, 0), NAN_B, 1.0))
    );
    assert_eq!(logged(&log), [overflow_message(nan, "i")]);
}

#[test]
fn scale_predicates_ignore_rounding() {
    assert!(TransformTrs::default().is_identity());
    assert!(trs((0, 0), 0.0, 1.0 + 1e-10, 1.0).has_unit_scale());
    assert!(!trs((0, 0), 0.0, 1.0 + 2e-9, 1.0).has_unit_scale());
    assert!(trs((0, 0), 0.0, 2.0, 2.0 * (1.0 + 1e-10)).is_uniform_scale());
    assert!(!trs((0, 0), 0.0, f64::NAN, f64::NAN).is_uniform_scale());
    assert!(!trs((1, 0), 0.0, 1.0, 1.0).is_identity());
    assert!(!trs((0, 0), 360.0, 1.0, 1.0).is_identity());
}

#[test]
fn linear_scale_keeps_the_scale_nan_over_the_length_nan() {
    let t = trs((0, 0), 0.0, 2.0, 4.0);
    assert_eq!(t.apply_linear_scale(10.0), 30.0);
    assert_eq!(t.inverse_apply_linear_scale(30.0), 10.0);
    let nan = trs((0, 0), 0.0, f64::from_bits(NAN_A), 1.0);
    let length = f64::from_bits(NAN_B);
    assert_eq!(nan.apply_linear_scale(length).to_bits(), NAN_A);
    assert_eq!(nan.inverse_apply_linear_scale(length).to_bits(), NAN_B);
}

#[test]
fn equality_compares_every_member() {
    assert_eq!(trs((1, 2), 3.0, 0.0, 1.0), trs((1, 2), 3.0, -0.0, 1.0));
    assert_ne!(trs((1, 2), 3.0, 1.0, 1.0), trs((1, 2), 363.0, 1.0, 1.0));
    assert_ne!(
        trs((1, 2), 3.0, f64::NAN, 1.0),
        trs((1, 2), 3.0, f64::NAN, 1.0)
    );
}
