// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad router headers and time_limit.cpp, Copyright (C) 2013-2020
// CERN, Tomasz Wlostowski and The KiCad Developers.
//! Router value types and a timer whose clock is supplied by the host.
use kicad_common::layer_ids::PcbLayerId;
use kicad_math::direction45::Direction45;

pub const PURE_UNIT: &str = "pcbnew.router.application.pure.p001";
pub const TIMER_UNIT: &str = "pcbnew.router.application.ui.p030";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Undefined(&'static str),
    ClockExhausted,
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}
pub type Result<T> = core::result::Result<T, Error>;

/// A layer interval. Only the two-argument constructor sorts its endpoints;
/// Intersection deliberately preserves an empty/reversed pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerRange {
    start: i32,
    end: i32,
}
impl Default for LayerRange {
    fn default() -> Self {
        Self::new()
    }
}
impl LayerRange {
    pub const fn new() -> Self {
        Self { start: -1, end: -1 }
    }
    pub fn between(mut start: i32, mut end: i32) -> Self {
        if start > end {
            core::mem::swap(&mut start, &mut end);
        }
        Self { start, end }
    }
    pub const fn single(layer: i32) -> Self {
        Self {
            start: layer,
            end: layer,
        }
    }
    pub const fn start(self) -> i32 {
        self.start
    }
    pub const fn end(self) -> i32 {
        self.end
    }
    pub const fn is_multilayer(self) -> bool {
        self.start != self.end
    }
    pub const fn all() -> Self {
        Self { start: 0, end: 256 }
    }
    pub fn assign(&mut self, other: &Self) -> &mut Self {
        *self = *other;
        self
    }
    pub fn overlaps(self, other: Self) -> bool {
        self.start >= 0
            && self.end >= 0
            && other.start >= 0
            && other.end >= 0
            && self.end >= other.start
            && self.start <= other.end
    }
    pub fn overlaps_layer(self, layer: i32) -> bool {
        self.start >= 0 && self.end >= 0 && layer >= 0 && layer >= self.start && layer <= self.end
    }
    pub fn merge(&mut self, other: Self) {
        if self.start < 0 || self.end < 0 {
            *self = other;
            return;
        }
        if other.start < self.start {
            self.start = other.start;
        }
        if other.end > self.end {
            self.end = other.end;
        }
    }
    pub fn intersection(self, other: Self) -> Self {
        Self {
            start: self.start.max(other.start),
            end: if self.end < 0 {
                other.end
            } else if other.end < 0 {
                self.end
            } else {
                self.end.min(other.end)
            },
        }
    }
}

/// Scalar RANGE<T>. Default bounds remain indeterminate until Grow; undefined
/// ranges nevertheless accept Inside and Overlaps without reading those bounds.
#[derive(Clone, Copy, Debug)]
pub struct Range<T> {
    bounds: Option<(T, T)>,
}
impl<T> Default for Range<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T> Range<T> {
    pub const fn new() -> Self {
        Self { bounds: None }
    }
    pub fn between(min: T, max: T) -> Self {
        Self {
            bounds: Some((min, max)),
        }
    }
    pub fn defined(&self) -> bool {
        self.bounds.is_some()
    }
}
impl<T: Copy + PartialOrd> Range<T> {
    pub fn min(&self) -> Result<T> {
        self.bounds
            .map(|p| p.0)
            .ok_or(Error::Undefined("indeterminate range bound"))
    }
    pub fn max(&self) -> Result<T> {
        self.bounds
            .map(|p| p.1)
            .ok_or(Error::Undefined("indeterminate range bound"))
    }
    pub fn grow(&mut self, value: T) {
        match self.bounds {
            None => self.bounds = Some((value, value)),
            Some((min, max)) => {
                self.bounds = Some((
                    if value < min { value } else { min },
                    if max < value { value } else { max },
                ))
            }
        }
    }
    pub fn inside(&self, value: &T) -> bool {
        self.bounds
            .is_none_or(|(min, max)| *value >= min && *value <= max)
    }
    pub fn overlaps(&self, other: &Self) -> bool {
        match (self.bounds, other.bounds) {
            (Some((min, max)), Some((a, b))) => max >= a && min <= b,
            _ => true,
        }
    }
    // RANGE<T>::Set is const but writes non-mutable members. It cannot instantiate
    // for these scalar T. No invented mutable setter or runtime result is exposed;
    // the missing generic const-assignable domain is recorded in the unit finding.
}

pub trait NativeNumber: Copy + PartialOrd {
    const ZERO: Self;
    fn native_add(self, rhs: Self) -> Result<Self>;
    fn native_sub(self, rhs: Self) -> Result<Self>;
}
macro_rules! signed {
    ($($t:ty),*) => {$(impl NativeNumber for $t {
        const ZERO:Self=0;
        fn native_add(self,rhs:Self)->Result<Self>{self.checked_add(rhs).ok_or(Error::Undefined("signed tolerance overflow"))}
        fn native_sub(self,rhs:Self)->Result<Self>{self.checked_sub(rhs).ok_or(Error::Undefined("signed tolerance overflow"))}
    })*};
}
macro_rules! unsigned {
    ($($t:ty),*) => {$(impl NativeNumber for $t {
        const ZERO:Self=0;
        fn native_add(self,rhs:Self)->Result<Self>{Ok(self.wrapping_add(rhs))}
        fn native_sub(self,rhs:Self)->Result<Self>{Ok(self.wrapping_sub(rhs))}
    })*};
}
macro_rules! floating {
    ($($t:ty),*) => {$(impl NativeNumber for $t {
        const ZERO:Self=0.0;
        fn native_add(self,rhs:Self)->Result<Self>{Ok(self+rhs)}
        fn native_sub(self,rhs:Self)->Result<Self>{Ok(self-rhs)}
    })*};
}
signed!(i32, i64);
unsigned!(u32, u64);
floating!(f32, f64);
#[derive(Clone, Copy, Debug)]
pub struct RangedNum<T> {
    value: T,
    plus: T,
    minus: T,
}
impl<T: NativeNumber> Default for RangedNum<T> {
    fn default() -> Self {
        Self::new(T::ZERO, T::ZERO, T::ZERO)
    }
}
impl<T: NativeNumber> RangedNum<T> {
    pub fn new(value: T, plus: T, minus: T) -> Self {
        Self { value, plus, minus }
    }
    pub fn from_value(value: T) -> Self {
        Self::new(value, T::ZERO, T::ZERO)
    }
    pub fn value(&self) -> T {
        self.value
    }
    pub fn assign(&mut self, value: T) -> &mut Self {
        self.value = value;
        self
    }
    pub fn matches(&self, other: &T) -> Result<bool> {
        let lower = self.value.native_sub(self.minus)?;
        // Preserve &&: do not evaluate an overflowing upper bound if the lower
        // comparison is false. NaN likewise prevents evaluation of the RHS.
        if *other >= lower {
            Ok(*other <= self.value.native_add(self.plus)?)
        } else {
            Ok(false)
        }
    }
}

pub trait LocalTimeMillis {
    fn local_time_millis(&mut self) -> Result<i64>;
}
#[derive(Clone, Copy, Debug)]
pub struct TimeLimit {
    limit_ms: i32,
    start_ticks: i64,
}
impl TimeLimit {
    pub fn new(limit_ms: i32, clock: &mut impl LocalTimeMillis) -> Result<Self> {
        let mut timer = Self {
            limit_ms,
            start_ticks: 0,
        };
        timer.restart(clock)?;
        Ok(timer)
    }
    pub fn get(&self) -> i32 {
        self.limit_ms
    }
    pub fn set(&mut self, limit_ms: i32) {
        self.limit_ms = limit_ms;
    }
    pub fn restart(&mut self, clock: &mut impl LocalTimeMillis) -> Result<()> {
        self.start_ticks = clock.local_time_millis()?;
        Ok(())
    }
    pub fn expired(&self, clock: &mut impl LocalTimeMillis) -> Result<bool> {
        let elapsed = clock
            .local_time_millis()?
            .checked_sub(self.start_ticks)
            .ok_or(Error::Undefined("signed clock difference overflow"))?;
        Ok(elapsed >= i64::from(self.limit_ms))
    }
}

/// Header bodies retained without fabricating source-owned trail construction.
pub struct MouseTrailTracer<Trail> {
    _trail: Trail,
    tolerance: i32,
    direction: Direction45,
    last_segment_direction: Direction45,
    disable_mouse: bool,
    manually_forced: bool,
}
impl<Trail> MouseTrailTracer<Trail> {
    pub fn new() -> Result<Self> {
        // UNPORTED(pcbnew.router.application.ui.p015): PNS::MOUSE_TRAIL_TRACER::MOUSE_TRAIL_TRACER
        Err(Error::Unported {
            upstream: "PNS::MOUSE_TRAIL_TRACER::MOUSE_TRAIL_TRACER",
            unit: "pcbnew.router.application.ui.p015",
        })
    }
    pub fn set_tolerance(&mut self, value: i32) {
        self.tolerance = value;
    }
    pub fn set_default_directions(&mut self, initial: Direction45, last: Direction45) {
        self.direction = initial;
        self.last_segment_direction = last;
    }
    pub fn set_mouse_disabled(&mut self, disabled: bool) {
        self.disable_mouse = disabled;
    }
    pub fn disable_mouse(&mut self) {
        self.set_mouse_disabled(true);
    }
    pub fn is_manually_forced(&self) -> bool {
        self.manually_forced
    }
}
pub struct RouterTool {
    via_stack_resume_layer: PcbLayerId,
}
impl RouterTool {
    pub fn new() -> Result<Self> {
        // UNPORTED(pcbnew.router.application.ui.p028): ROUTER_TOOL::ROUTER_TOOL
        Err(Error::Unported {
            upstream: "ROUTER_TOOL::ROUTER_TOOL",
            unit: "pcbnew.router.application.ui.p028",
        })
    }
    pub fn set_via_stack_resume_layer(&mut self, layer: PcbLayerId) {
        self.via_stack_resume_layer = layer;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layer_intersection_keeps_reversed_bounds_and_merge_keeps_invalid_input() {
        let a = LayerRange::between(2, 1);
        let b = LayerRange::between(5, 4);
        let c = a.intersection(b);
        assert_eq!((c.start(), c.end()), (4, 2));
        assert!(c.is_multilayer());
        assert!(!c.overlaps_layer(4));
        let mut a = a;
        a.merge(LayerRange::new());
        assert_eq!((a.start(), a.end()), (-1, 2));
        a.merge(b);
        assert_eq!(a, b);
        let mut d = LayerRange::new();
        let pointer = core::ptr::from_ref(&d);
        assert!(core::ptr::eq(pointer, d.assign(&LayerRange::all())));
        assert!(d.overlaps_layer(256));
        assert!(!d.overlaps_layer(257));
    }
    #[test]
    fn undefined_range_is_unrestricted_and_float_min_preserves_first_operand() -> Result<()> {
        let mut a = Range::<f64>::new();
        assert!(a.inside(&f64::NAN));
        assert!(a.overlaps(&Range::between(3.0, 1.0)));
        assert!(a.min().is_err());
        a.grow(-0.0);
        a.grow(0.0);
        assert_eq!(a.min()?.to_bits(), 0x8000000000000000);
        assert_eq!(a.max()?.to_bits(), 0x8000000000000000);
        let n = f64::from_bits(0x7ff8000000000001);
        let mut b = Range::between(n, n);
        b.grow(1.0);
        assert_eq!(b.min()?.to_bits(), n.to_bits());
        assert!(!b.inside(&1.0));
        Ok(())
    }
    #[test]
    fn tolerance_overflow_is_checked_only_when_reached_and_assignment_keeps_tolerance() -> Result<()>
    {
        let a = RangedNum::new(i32::MAX, 1, 0);
        assert!(!a.matches(&(i32::MAX - 1))?);
        assert!(a.matches(&i32::MAX).is_err());
        let mut b = RangedNum::new(10, 3, 2);
        let ptr = core::ptr::from_ref(&b);
        assert!(core::ptr::eq(ptr, b.assign(20)));
        assert!(b.matches(&18)?);
        assert!(b.matches(&23)?);
        assert!(!b.matches(&24)?);
        assert!(!RangedNum::new(0_u32, 0, 1).matches(&0)?);
        Ok(())
    }
    struct Clock<'a> {
        times: &'a [i64],
        used: usize,
    }
    impl LocalTimeMillis for Clock<'_> {
        fn local_time_millis(&mut self) -> Result<i64> {
            let t = self
                .times
                .get(self.used)
                .copied()
                .ok_or(Error::ClockExhausted)?;
            self.used += 1;
            Ok(t)
        }
    }
    #[test]
    fn timer_set_does_not_read_or_reset_clock_and_restart_does() -> Result<()> {
        let mut c = Clock {
            times: &[100, 106, 107, 200, 199, 200],
            used: 0,
        };
        let mut t = TimeLimit::new(7, &mut c)?;
        assert_eq!(c.used, 1);
        assert!(!t.expired(&mut c)?);
        assert!(t.expired(&mut c)?);
        t.set(0);
        assert_eq!(c.used, 3);
        t.restart(&mut c)?;
        assert_eq!(c.used, 4);
        assert!(!t.expired(&mut c)?);
        assert!(t.expired(&mut c)?);
        Ok(())
    }
    #[test]
    fn unavailable_constructors_do_not_fabricate_header_state() {
        assert!(matches!(
            MouseTrailTracer::<()>::new(),
            Err(Error::Unported {
                unit: "pcbnew.router.application.ui.p015",
                ..
            })
        ));
        assert!(matches!(
            RouterTool::new(),
            Err(Error::Unported {
                unit: "pcbnew.router.application.ui.p028",
                ..
            })
        ));
        let _: fn(&mut RouterTool, PcbLayerId) = RouterTool::set_via_stack_resume_layer;
        let _: fn(&mut MouseTrailTracer<()>, Direction45, Direction45) =
            MouseTrailTracer::<()>::set_default_directions;
        let _: fn(&mut MouseTrailTracer<()>, bool) = MouseTrailTracer::<()>::set_mouse_disabled;
        let _: fn(&MouseTrailTracer<()>) -> bool = MouseTrailTracer::<()>::is_manually_forced;
    }
}
