// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad teardrop_parameters.{h,cpp} and teardrop_types.h.
// Copyright (C) 2021 Jean-Pierre Charras and The KiCad Developers.
//! Complete parameter unit at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
use kicad_math::base_units::{BaseUnitsError, PCB_IU_SCALE};

pub const UNIT: &str = "pcbnew.teardrop.application.pure.p001";

/// Unscoped `TARGET_TD`: enumerators -1..3 give the signed three-bit range -4..3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetTd(i8);
impl TargetTd {
    pub const UNKNOWN: Self = Self(-1);
    pub const ROUND: Self = Self(0);
    pub const RECT: Self = Self(1);
    pub const TRACK: Self = Self(2);
    pub const COUNT: Self = Self(3);
    pub const fn from_value(value: i32) -> Option<Self> {
        if value >= -4 && value <= 3 {
            Some(Self(value as i8))
        } else {
            None
        }
    }
    pub const fn value(self) -> i32 {
        self.0 as i32
    }
}

/// `enum class TEARDROP_TYPE` has a fixed `int` underlying type; retain unknown values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TeardropType(pub i32);
impl TeardropType {
    pub const NONE: Self = Self(0);
    pub const UNSPECIFIED: Self = Self(1);
    pub const VIAPAD: Self = Self(2);
    pub const TRACKEND: Self = Self(3);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeardropError {
    BaseUnits(BaseUnitsError),
    Allocation,
    /// libstdc++'s vector::at argument after conversion to the reference's 64-bit size_t.
    OutOfRange {
        index: u64,
        size: u64,
    },
}
impl From<BaseUnitsError> for TeardropError {
    fn from(e: BaseUnitsError) -> Self {
        Self::BaseUnits(e)
    }
}
pub type TeardropResult<T> = Result<T, TeardropError>;

/// All public `TEARDROP_PARAMETERS` fields; signed sizes <= 0 disable a constraint.
#[derive(Clone, Copy, Debug)]
pub struct TeardropParameters {
    pub max_len: i32,
    pub max_width: i32,
    pub best_length_ratio: f64,
    pub best_width_ratio: f64,
    pub width_to_size_filter_ratio: f64,
    pub curved_edges: bool,
    pub enabled: bool,
    pub allow_use_two_tracks: bool,
    pub on_pads_in_zones: bool,
}
impl TeardropParameters {
    /// Genuine header constructor, using the accepted canonical PCB scale.
    pub fn new() -> TeardropResult<Self> {
        Ok(Self {
            max_len: PCB_IU_SCALE.mm_to_iu(1.0)?,
            max_width: PCB_IU_SCALE.mm_to_iu(2.0)?,
            best_length_ratio: 0.5,
            best_width_ratio: 1.0,
            width_to_size_filter_ratio: 0.9,
            curved_edges: false,
            enabled: false,
            allow_use_two_tracks: true,
            on_pads_in_zones: false,
        })
    }
    pub fn set_teardrop_max_size(&mut self, max_len: i32, max_height: i32) {
        self.max_len = max_len;
        self.max_width = max_height;
    }
    /// Both C++ default arguments are bound at the call site: (0.5, 1.0).
    pub fn set_teardrop_size_ratio(&mut self, length: f64, height: f64) {
        self.best_length_ratio = length;
        self.best_width_ratio = height;
    }
}
impl PartialEq for TeardropParameters {
    /// The source's short-circuit order, including NaN inequality and signed-zero equality.
    fn eq(&self, other: &Self) -> bool {
        self.enabled == other.enabled
            && self.allow_use_two_tracks == other.allow_use_two_tracks
            && self.max_len == other.max_len
            && self.max_width == other.max_width
            && self.best_length_ratio == other.best_length_ratio
            && self.best_width_ratio == other.best_width_ratio
            && self.curved_edges == other.curved_edges
            && self.width_to_size_filter_ratio == other.width_to_size_filter_ratio
            && self.on_pads_in_zones == other.on_pads_in_zones
    }
    // PartialEq::ne is exactly the source's !( *this == other ).
}

/// The vector has exactly three elements and no resizing API. Inline storage preserves
/// ownership and live borrowed references without input-sized allocation or global state.
#[derive(Clone, Debug)]
pub struct TeardropParametersList {
    parameters: [TeardropParameters; 3],
    pub target_vias: bool,
    pub target_pth_pads: bool,
    pub target_smd_pads: bool,
    pub target_track_to_track: bool,
    pub use_round_shapes_only: bool,
}
impl TeardropParametersList {
    pub fn new() -> TeardropResult<Self> {
        Ok(Self {
            parameters: [
                TeardropParameters::new()?,
                TeardropParameters::new()?,
                TeardropParameters::new()?,
            ],
            target_vias: true,
            target_pth_pads: true,
            target_smd_pads: true,
            target_track_to_track: false,
            use_round_shapes_only: false,
        })
    }
    /// Explicit reference size_t conversion keeps negative indices identical on native/wasm.
    fn index(target: TargetTd) -> TeardropResult<usize> {
        let index = i64::from(target.value()) as u64;
        if index < 3 {
            Ok(index as usize)
        } else {
            Err(TeardropError::OutOfRange { index, size: 3 })
        }
    }
    pub fn get_parameters(&self, target: TargetTd) -> TeardropResult<&TeardropParameters> {
        let i = Self::index(target)?;
        self.parameters.get(i).ok_or(TeardropError::OutOfRange {
            index: i as u64,
            size: 3,
        })
    }
    pub fn get_parameters_mut(
        &mut self,
        target: TargetTd,
    ) -> TeardropResult<&mut TeardropParameters> {
        let i = Self::index(target)?;
        self.parameters.get_mut(i).ok_or(TeardropError::OutOfRange {
            index: i as u64,
            size: 3,
        })
    }
    pub const fn get_parameters_count(&self) -> u64 {
        3
    }
}

/// `GetTeardropTargetCanonicalName`: unhandled defined enum values return an empty string.
pub fn get_target_canonical_name(target: TargetTd) -> TeardropResult<String> {
    let name = match target {
        TargetTd::ROUND => "td_round_shape",
        TargetTd::RECT => "td_rect_shape",
        TargetTd::TRACK => "td_track_end",
        _ => "",
    };
    let mut result = String::new();
    result
        .try_reserve_exact(name.len())
        .map_err(|_| TeardropError::Allocation)?;
    result.push_str(name);
    Ok(result)
}

/// `std::string` is bytes, including embedded NUL and non-UTF8; only the three exact names match.
pub fn get_target_type_from_canonical_name(name: &[u8]) -> TargetTd {
    match name {
        b"td_round_shape" => TargetTd::ROUND,
        b"td_rect_shape" => TargetTd::RECT,
        b"td_track_end" => TargetTd::TRACK,
        _ => TargetTd::UNKNOWN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_live_list_mutation() -> TeardropResult<()> {
        let mut list = TeardropParametersList::new()?;
        assert_eq!(list.get_parameters_count(), 3);
        let params = list.get_parameters_mut(TargetTd::RECT)?;
        assert_eq!((params.max_len, params.max_width), (1_000_000, 2_000_000));
        params.set_teardrop_max_size(-1, 0);
        params.set_teardrop_size_ratio(-0.0, f64::INFINITY);
        let same = list.get_parameters(TargetTd::RECT)?;
        assert_eq!((same.max_len, same.max_width), (-1, 0));
        assert_eq!(same.best_length_ratio.to_bits(), (-0.0_f64).to_bits());
        assert_eq!(list.get_parameters(TargetTd::ROUND)?.max_len, 1_000_000);
        assert_eq!(
            list.get_parameters(TargetTd::UNKNOWN),
            Err(TeardropError::OutOfRange {
                index: u64::MAX,
                size: 3
            })
        );
        Ok(())
    }
    #[test]
    fn equality_preserves_nan_and_signed_zero() -> TeardropResult<()> {
        let a = TeardropParameters::new()?;
        let mut b = a;
        b.best_length_ratio = f64::from_bits(0x7ff0_0000_0000_0001);
        assert!(b != b);
        b.best_length_ratio = 0.0;
        let mut c = b;
        c.best_length_ratio = -0.0;
        assert_eq!(b, c);
        assert_ne!(a, b);
        Ok(())
    }
}
