// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/r_divider_solver.h`: resistor divider search.
//!
//! - `R_DIVIDER_IMPEDANCE` and `R_DIVIDER_TARGET` are scoped enumerations
//!   ([`RDividerImpedance`], [`RDividerTarget`]).
//! - `R_DIVIDER_LEG` and `R_DIVIDER` are aggregates with default member initializers and a
//!   defaulted `operator==` ([`RDividerLeg::eq`], [`RDivider::eq`]): every member compared with
//!   its own `==` in declaration order, so the `double`s compare as IEEE values (`-0.0 == 0.0`,
//!   a NaN equals nothing).
//! - `FindResistorDividers` is defined in `common/r_divider_solver.cpp`, owned by
//!   [`crate::COMMON_PURE_P034`].

use crate::{scoped_enum, Error, Result};
use alloc::vec::Vec;

scoped_enum! {
    /// `enum class R_DIVIDER_IMPEDANCE`: what the impedance target of a divider applies to.
    RDividerImpedance: i32 {
        /// `SERIES`: R1 + R2, the load the divider puts on its source.
        SERIES = 0,
        /// `PARALLEL`: R1 || R2, the output impedance of the divider.
        PARALLEL = 1,
    }
}

scoped_enum! {
    /// `enum class R_DIVIDER_TARGET`: the quantity the error of a divider is measured on.
    RDividerTarget: i32 {
        /// `VOLTAGE`: Vout / Vin = R2 / ( R1 + R2 ).
        VOLTAGE = 0,
        /// `RESISTOR_RATIO`: R1 / R2.
        RESISTOR_RATIO = 1,
    }
}

/// `struct R_DIVIDER_LEG`: one side of a divider. Values in ohms.
#[derive(Clone, Copy, Debug, Default)]
pub struct RDividerLeg {
    /// `Value = 0`: resistance of the whole leg.
    pub value: f64,
    /// `A = 0`: the resistor, or the larger of the two.
    pub a: f64,
    /// `B = 0`: the smaller of the two, 0 for a single resistor.
    pub b: f64,
    /// `Parallel = false`.
    pub parallel: bool,
}

impl RDividerLeg {
    /// `bool operator==( const R_DIVIDER_LEG& aOther ) const = default`.
    #[allow(clippy::should_implement_trait)]
    pub fn eq(&self, other: &Self) -> bool {
        self.value == other.value
            && self.a == other.a
            && self.b == other.b
            && self.parallel == other.parallel
    }
}

impl PartialEq for RDividerLeg {
    fn eq(&self, other: &Self) -> bool {
        RDividerLeg::eq(self, other)
    }
}

/// `struct R_DIVIDER`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RDivider {
    /// `Top`: R1, between the input and the output.
    pub top: RDividerLeg,
    /// `Bottom`: R2, between the output and ground.
    pub bottom: RDividerLeg,
    /// `Impedance = 0`: R1 + R2 or R1 || R2, whichever the target applies to.
    pub impedance: f64,
    /// `TargetError = 0`: signed relative error of Vout / Vin or of R1 / R2.
    pub target_error: f64,
    /// `ImpedanceError = 0`: signed relative error of the impedance.
    pub impedance_error: f64,
}

impl RDivider {
    /// `bool operator==( const R_DIVIDER& aOther ) const = default`: `Top` and `Bottom` through
    /// `R_DIVIDER_LEG::operator==`, then the three `double`s.
    #[allow(clippy::should_implement_trait)]
    pub fn eq(&self, other: &Self) -> bool {
        self.top.eq(&other.top)
            && self.bottom.eq(&other.bottom)
            && self.impedance == other.impedance
            && self.target_error == other.target_error
            && self.impedance_error == other.impedance_error
    }
}

impl PartialEq for RDivider {
    fn eq(&self, other: &Self) -> bool {
        RDivider::eq(self, other)
    }
}

/// `std::vector<R_DIVIDER> FindResistorDividers( double aRatio, double aImpedance,
/// R_DIVIDER_IMPEDANCE aImpedanceType, const std::vector<double>& aResistors,
/// R_DIVIDER_TARGET aTarget )`.
pub fn find_resistor_dividers(
    ratio: f64,
    impedance: f64,
    impedance_type: RDividerImpedance,
    resistors: &[f64],
    target: RDividerTarget,
) -> Result<Vec<RDivider>> {
    let mut results = Vec::new();
    if !(1.0 / 1e6..=1e6).contains(&ratio)
        || !(impedance > 0.0 && impedance.is_finite())
        || resistors.is_empty()
    {
        return Ok(results);
    }
    let parallel = impedance_type == RDividerImpedance::PARALLEL;
    let ideal_bottom = if parallel {
        impedance * (1.0 + ratio) / ratio
    } else {
        impedance / (1.0 + ratio)
    };
    let ideal_top = ideal_bottom * ratio;
    let first = *resistors.first().ok_or(Error::Invariant)?;
    let last = *resistors.last().ok_or(Error::Invariant)?;
    for ideal in [ideal_top, ideal_bottom] {
        if ideal < first || ideal > last {
            return Ok(results);
        }
    }
    // Ascending input satisfies every lower_bound precondition, but some other
    // inputs do too (including singleton NaNs, whose prefix is empty). Refuse
    // only an actual true/false/true partition violation, after native early
    // returns and before legsNear's first binary search. Both pair searches use
    // these same prefixes/keys; the add predicate excludes NaNs from sorted legs.
    for (i, a) in resistors.iter().enumerate() {
        let key = a / 19.0;
        let mut false_seen = false;
        for b in resistors.get(..i).ok_or(Error::Invariant)? {
            if *b < key {
                if false_seen {
                    return Err(Error::Undefined {
                        operation: "resistor lower_bound range is not partitioned",
                    });
                }
            } else {
                false_seen = true;
            }
        }
    }
    let top_singles = legs_near(resistors, ideal_top, false)?;
    let top_pairs = legs_near(resistors, ideal_top, true)?;
    let bottom_singles = legs_near(resistors, ideal_bottom, false)?;
    let bottom_pairs = legs_near(resistors, ideal_bottom, true)?;
    let mut step = 1.0;
    for pair in resistors.windows(2) {
        if let [a, b] = pair {
            step = cpp_max(step, b / a);
        }
    }
    for (tolerance, steps) in [(f64::INFINITY, 0), (0.3, 3), (0.1, 2), (0.01, 0)] {
        let reach = cpp_max(
            tolerance,
            kicad_math::reference_libm::pow(step, steps as f64) - 1.0,
        ) + 1e-12;
        let mut candidates = Vec::new();
        let mut add_nearest =
            |single: &RDividerLeg, legs: &[RDividerLeg], on_top: bool| -> Result<()> {
                let ideal = if on_top {
                    single.value / ratio
                } else {
                    single.value * ratio
                };
                let lowest = partner_for(single.value, impedance * (1.0 - reach), parallel);
                let highest = partner_for(single.value, impedance * (1.0 + reach), parallel);
                let clamped = cpp_min(cpp_max(ideal, lowest), highest);
                for leg in nearest(legs, clamped)? {
                    let (top, bottom) = if on_top {
                        (*single, *leg)
                    } else {
                        (*leg, *single)
                    };
                    let z = if parallel {
                        top.value * bottom.value / (top.value + bottom.value)
                    } else {
                        top.value + bottom.value
                    };
                    let error = if target == RDividerTarget::RESISTOR_RATIO {
                        top.value / bottom.value / ratio - 1.0
                    } else {
                        bottom.value * (1.0 + ratio) / (top.value + bottom.value) - 1.0
                    };
                    push(
                        &mut candidates,
                        RDivider {
                            top,
                            bottom,
                            impedance: z,
                            target_error: error,
                            impedance_error: z / impedance - 1.0,
                        },
                    )?;
                }
                Ok(())
            };
        for top in &top_singles {
            add_nearest(top, &bottom_singles, true)?;
            add_nearest(top, &bottom_pairs, true)?;
        }
        for bottom in &bottom_singles {
            add_nearest(bottom, &top_pairs, false)?;
        }
        for only_two in [true, false] {
            let mut best: Option<RDivider> = None;
            for &divider in candidates
                .iter()
                .filter(|d| d.impedance_error.abs() <= reach && (!only_two || two_resistors(d)))
            {
                if best.as_ref().is_none_or(|old| better(&divider, old)) {
                    best = Some(divider);
                }
            }
            if let Some(best) = best {
                if !results.contains(&best) {
                    push(&mut results, best)?;
                }
            }
        }
    }
    // stable_partition: preserve each group's native encounter order.
    let mut partitioned = Vec::new();
    partitioned
        .try_reserve(results.len())
        .map_err(|_| Error::BadAlloc)?;
    partitioned.extend(results.iter().filter(|d| two_resistors(d)).copied());
    partitioned.extend(results.iter().filter(|d| !two_resistors(d)).copied());
    Ok(partitioned)
}

fn push<T>(values: &mut Vec<T>, value: T) -> Result<()> {
    values.try_reserve(1).map_err(|_| Error::BadAlloc)?;
    values.push(value);
    Ok(())
}

// std::min/max retain their first argument on equality or unordered comparisons.
fn cpp_max(a: f64, b: f64) -> f64 {
    if a < b {
        b
    } else {
        a
    }
}
fn cpp_min(a: f64, b: f64) -> f64 {
    if b < a {
        b
    } else {
        a
    }
}

fn legs_near(resistors: &[f64], ideal: f64, pairs: bool) -> Result<Vec<RDividerLeg>> {
    let mut legs = Vec::new();
    let mut add = |leg: RDividerLeg| -> Result<()> {
        if leg.value >= ideal / 10.0 && leg.value <= ideal * 10.0 {
            push(&mut legs, leg)?;
        }
        Ok(())
    };
    for (i, &a) in resistors.iter().enumerate() {
        if !pairs {
            add(RDividerLeg {
                value: a,
                a,
                ..RDividerLeg::default()
            })?;
            continue;
        }
        let before = resistors.get(..i).ok_or(Error::Invariant)?;
        let start = before.partition_point(|b| *b < a / 19.0);
        for &b in resistors.get(start..=i).ok_or(Error::Invariant)? {
            add(RDividerLeg {
                value: a + b,
                a,
                b,
                parallel: false,
            })?;
            add(RDividerLeg {
                value: a * b / (a + b),
                a,
                b,
                parallel: true,
            })?;
        }
    }
    // The source filter excludes NaNs; the ordinary < comparator is therefore
    // a strict weak order. Equal legs must follow GCC13's introsort, not Rust's.
    kicad_math::shape_line_chain_source::stl_sort(&mut legs, |a, b| a.value < b.value);
    Ok(legs)
}

fn nearest(legs: &[RDividerLeg], value: f64) -> Result<&[RDividerLeg]> {
    let above = legs.partition_point(|leg| leg.value < value);
    let below = above.saturating_sub(1);
    let end = if above == legs.len() {
        above
    } else {
        above + 1
    };
    legs.get(below..end).ok_or(Error::Invariant)
}

fn partner_for(fixed: f64, z: f64, parallel: bool) -> f64 {
    if z <= 0.0 {
        return 0.0;
    }
    if !parallel {
        return cpp_max(z - fixed, 0.0);
    }
    if z < fixed {
        fixed * z / (fixed - z)
    } else {
        f64::INFINITY
    }
}

fn better(first: &RDivider, second: &RDivider) -> bool {
    let a = first.target_error.abs();
    let b = second.target_error.abs();
    if (a - b).abs() > 1e-12 {
        a < b
    } else {
        first.impedance_error.abs() < second.impedance_error.abs() - 1e-12
    }
}

fn two_resistors(divider: &RDivider) -> bool {
    divider.top.b == 0.0 && divider.bottom.b == 0.0
}
