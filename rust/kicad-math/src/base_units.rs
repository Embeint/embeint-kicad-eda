// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/base_units.h` (unit `include.application.pure.p001`, pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7): the internal-unit scales and the arc
//! approximation constants.
//!
//! The header belongs to `include.application.pure.p001`, whose other headers are ported in
//! the `kicad-include-base` crate (which re-exports this module as
//! `kicad_include_base::base_units`). It lives here, in the lowest crate that reads it, so
//! that [`crate::shape_arc`]'s `ARC_HIGH_DEF` and the scales have one implementation without a
//! dependency cycle.
//!
//! The arithmetic is IEEE-754 binary64 in the header's operand order (the oracle compiles with
//! `-ffp-contract=off` and no fast-math, and GCC treats `double` division by zero and overflow
//! as IEC 60559 operations, so they are not refused). The conversions of a `double` to `int`
//! or `int64_t` (`(int)`, `int( ... )`, `static_cast`) are undefined when the truncated value
//! is not representable, NaN included ([conv.fpint]); the `int64_t` product of `IUToNm` is
//! undefined on overflow. Those evaluations are refused with [`BaseUnitsError`].

use core::fmt;

/// An evaluation of these bodies whose C++ result is undefined; it is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BaseUnitsError {
    /// What would have been evaluated.
    pub operation: &'static str,
}

impl fmt::Display for BaseUnitsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "undefined {}", self.operation)
    }
}

/// `GERB_IU_PER_MM`: Gerbview IU is 10 nanometers.
pub const GERB_IU_PER_MM: f64 = 1e5;
/// `PCB_IU_PER_MM`: Pcbnew IU is 1 nanometer.
pub const PCB_IU_PER_MM: f64 = 1e6;
/// `PL_IU_PER_MM`: internal units in micron (should be enough).
pub const PL_IU_PER_MM: f64 = 1e3;
/// `SCH_IU_PER_MM`: schematic internal units 1=100nm.
pub const SCH_IU_PER_MM: f64 = 1e4;

/// `(int)( aValue )`: truncation toward zero, refused where the truncated value is not an
/// `int` (or `aValue` is NaN).
pub const fn double_to_int(value: f64, operation: &'static str) -> Result<i32, BaseUnitsError> {
    // The truncation is representable exactly when -2^31 - 1 < value < 2^31.
    if value > -2_147_483_649.0 && value < 2_147_483_648.0 {
        Ok(value as i32)
    } else {
        Err(BaseUnitsError { operation })
    }
}

/// `static_cast<int64_t>( aValue )`, refused where the truncated value is not an `int64_t`.
pub const fn double_to_int64(value: f64, operation: &'static str) -> Result<i64, BaseUnitsError> {
    // -2^63 is exact; every double below 2^63 truncates into range.
    if value >= -9_223_372_036_854_775_808.0 && value < 9_223_372_036_854_775_808.0 {
        Ok(value as i64)
    } else {
        Err(BaseUnitsError { operation })
    }
}

/// `EDA_IU_SCALE`. Every member is `const`, so the fields are read through accessors only.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdaIuScale {
    iu_per_mm: f64,
    iu_per_mils: f64,
    iu_per_ps: f64,
    iu_per_ps_per_mm: f64,
    mm_per_iu: f64,
    mils_per_iu: f64,
}

impl EdaIuScale {
    /// `constexpr EDA_IU_SCALE( double aIUPerMM )`: the members in declaration order,
    /// `IU_PER_PS` and `IU_PER_PS_PER_MM` from their default member initialisers (`1e6`).
    pub const fn new(iu_per_mm: f64) -> Self {
        let iu_per_mils = iu_per_mm * 0.0254;
        Self {
            iu_per_mm,
            iu_per_mils,
            iu_per_ps: 1e6,
            iu_per_ps_per_mm: 1e6,
            // MM_PER_IU( 1 / IU_PER_MM ), MILS_PER_IU( 1 / IU_PER_MILS ).
            mm_per_iu: 1.0 / iu_per_mm,
            mils_per_iu: 1.0 / iu_per_mils,
        }
    }

    /// `IU_PER_MM`.
    pub const fn iu_per_mm(&self) -> f64 {
        self.iu_per_mm
    }

    /// `IU_PER_MILS`.
    pub const fn iu_per_mils(&self) -> f64 {
        self.iu_per_mils
    }

    /// `IU_PER_PS`: internal time units are attoseconds.
    pub const fn iu_per_ps(&self) -> f64 {
        self.iu_per_ps
    }

    /// `IU_PER_PS_PER_MM`: internal delay units are attoseconds/mm.
    pub const fn iu_per_ps_per_mm(&self) -> f64 {
        self.iu_per_ps_per_mm
    }

    /// `MM_PER_IU`.
    pub const fn mm_per_iu(&self) -> f64 {
        self.mm_per_iu
    }

    /// `MILS_PER_IU`.
    pub const fn mils_per_iu(&self) -> f64 {
        self.mils_per_iu
    }

    /// `IUTomm( int iu )`: `iu / IU_PER_MM`.
    pub const fn iu_to_mm(&self, iu: i32) -> f64 {
        iu as f64 / self.iu_per_mm
    }

    /// `mmToIU( double mm )`: `(int) ( mm < 0 ? ( mm * IU_PER_MM - 0.5 ) : ( mm * IU_PER_MM +
    /// 0.5 ) )`.
    pub const fn mm_to_iu(&self, mm: f64) -> Result<i32, BaseUnitsError> {
        let x = if mm < 0.0 {
            mm * self.iu_per_mm - 0.5
        } else {
            mm * self.iu_per_mm + 0.5
        };
        double_to_int(x, "EDA_IU_SCALE::mmToIU (int) conversion")
    }

    /// `MilsToIU( int mils )`: `double x = mils * IU_PER_MILS; return int( x < 0 ? x - 0.5 :
    /// x + 0.5 );`.
    pub const fn mils_to_iu(&self, mils: i32) -> Result<i32, BaseUnitsError> {
        let x = mils as f64 * self.iu_per_mils;
        double_to_int(
            if x < 0.0 { x - 0.5 } else { x + 0.5 },
            "EDA_IU_SCALE::MilsToIU int conversion",
        )
    }

    /// `IUToMils( int iu )`: `double mils = iu / IU_PER_MILS; return static_cast<int>( mils <
    /// 0 ? mils - 0.5 : mils + 0.5 );`.
    pub const fn iu_to_mils(&self, iu: i32) -> Result<i32, BaseUnitsError> {
        let mils = iu as f64 / self.iu_per_mils;
        double_to_int(
            if mils < 0.0 { mils - 0.5 } else { mils + 0.5 },
            "EDA_IU_SCALE::IUToMils static_cast<int>",
        )
    }

    /// `IUToNm( int iu )`: `static_cast<int64_t>( iu ) * static_cast<int64_t>( 1000000.0 /
    /// IU_PER_MM )`. The factor's conversion and the signed product are refused where
    /// undefined.
    pub const fn iu_to_nm(&self, iu: i32) -> Result<i64, BaseUnitsError> {
        let factor = match double_to_int64(
            1000000.0 / self.iu_per_mm,
            "EDA_IU_SCALE::IUToNm static_cast<int64_t>",
        ) {
            Ok(factor) => factor,
            Err(e) => return Err(e),
        };
        match (iu as i64).checked_mul(factor) {
            Some(nm) => Ok(nm),
            None => Err(BaseUnitsError {
                operation: "EDA_IU_SCALE::IUToNm int64_t overflow",
            }),
        }
    }

    /// `NmToIU( int64_t nm )`: `double iu = static_cast<double>( nm ) * IU_PER_MM / 1000000.0;
    /// return static_cast<int>( iu < 0 ? iu - 0.5 : iu + 0.5 );`.
    pub const fn nm_to_iu(&self, nm: i64) -> Result<i32, BaseUnitsError> {
        let iu = nm as f64 * self.iu_per_mm / 1000000.0;
        double_to_int(
            if iu < 0.0 { iu - 0.5 } else { iu + 0.5 },
            "EDA_IU_SCALE::NmToIU static_cast<int>",
        )
    }

    /// `NmToIUD( int64_t nm )`: `static_cast<double>( nm ) * IU_PER_MM / 1000000.0`.
    pub const fn nm_to_iud(&self, nm: i64) -> f64 {
        nm as f64 * self.iu_per_mm / 1000000.0
    }
}

/// `gerbIUScale`.
pub const GERB_IU_SCALE: EdaIuScale = EdaIuScale::new(GERB_IU_PER_MM);
/// `pcbIUScale`.
pub const PCB_IU_SCALE: EdaIuScale = EdaIuScale::new(PCB_IU_PER_MM);
/// `drawSheetIUScale`.
pub const DRAW_SHEET_IU_SCALE: EdaIuScale = EdaIuScale::new(PL_IU_PER_MM);
/// `schIUScale`.
pub const SCH_IU_SCALE: EdaIuScale = EdaIuScale::new(SCH_IU_PER_MM);
/// `unityScale`: `EDA_IU_SCALE( 1 )`.
pub const UNITY_SCALE: EdaIuScale = EdaIuScale::new(1.0);

/// `ARC_LOW_DEF_MM`: allowed error to approximate an arc by segments, in millimeters.
pub const ARC_LOW_DEF_MM: f64 = 0.02;
/// `ARC_HIGH_DEF_MM`.
pub const ARC_HIGH_DEF_MM: f64 = 0.005;

/// A constant expression's `mmToIU` result. The header's operands are in range, so the
/// refusal arm is never taken; the assertions below check the values at compile time.
const fn constant_iu(value: Result<i32, BaseUnitsError>) -> i32 {
    match value {
        Ok(iu) => iu,
        Err(_) => i32::MIN,
    }
}

/// `ARC_LOW_DEF = pcbIUScale.mmToIU( ARC_LOW_DEF_MM )`: 20000.
pub const ARC_LOW_DEF: i32 = constant_iu(PCB_IU_SCALE.mm_to_iu(ARC_LOW_DEF_MM));
/// `ARC_HIGH_DEF = pcbIUScale.mmToIU( ARC_HIGH_DEF_MM )`: 5000.
pub const ARC_HIGH_DEF: i32 = constant_iu(PCB_IU_SCALE.mm_to_iu(ARC_HIGH_DEF_MM));

const _: () = assert!(ARC_LOW_DEF == 20000);
const _: () = assert!(ARC_HIGH_DEF == 5000);
