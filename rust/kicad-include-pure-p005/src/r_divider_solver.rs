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
//!   [`COMMON_PURE_P034`].

use crate::{scoped_enum, unported, Result, COMMON_PURE_P034};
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
    _ratio: f64,
    _impedance: f64,
    _impedance_type: RDividerImpedance,
    _resistors: &[f64],
    _target: RDividerTarget,
) -> Result<Vec<RDivider>> {
    // UNPORTED(common.application.pure.p034): FindResistorDividers(double, double, R_DIVIDER_IMPEDANCE, const std::vector<double>&, R_DIVIDER_TARGET)
    unported(
        "FindResistorDividers(double, double, R_DIVIDER_IMPEDANCE, const std::vector<double>&, R_DIVIDER_TARGET)",
        COMMON_PURE_P034,
    )
}
