// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/pth_hole_size.h`: plated through hole sizing.
//!
//! - `PTH_LEAD_SHAPE` and `PTH_HOLE_ROUNDING` are scoped enumerations ([`PthLeadShape`],
//!   [`PthHoleRounding`]).
//! - `PTH_LEAD_DEF` and `PTH_HOLE_SIZE_RESULT` are aggregates with default member initializers
//!   ([`PthLeadDef`], [`PthHoleSizeResult`]); sizes are integer nanometres.
//! - `PTH_HOLE_SIZE_STANDARD` is an abstract class with a defaulted virtual destructor
//!   ([`PthHoleSizeStandard`]: a trait object is dropped through the trait, as `delete` through
//!   a base pointer runs the derived destructor).
//! - `ComputeRecommendedPthHoleSize`, `FindPthHoleSizeStandard` and `GetPthHoleSizeStandards`
//!   are defined in `common/pth_hole_size.cpp`, owned by [`COMMON_UI_P031`].

use crate::{scoped_enum, unported, Result, COMMON_UI_P031};
use alloc::vec::Vec;
use kicad_map_helpers::WxString;

scoped_enum! {
    /// `enum class PTH_LEAD_SHAPE`.
    PthLeadShape: i32 {
        /// `ROUND`.
        ROUND = 0,
        /// `SQUARE`.
        SQUARE = 1,
        /// `RECTANGULAR`.
        RECTANGULAR = 2,
    }
}

scoped_enum! {
    /// `enum class PTH_HOLE_ROUNDING`: how a recommended hole size is chosen from the allowable
    /// range.
    PthHoleRounding: i32 {
        /// `NEAREST`: the nearest multiple of the rounding step.
        NEAREST = 0,
        /// `UP`: the next multiple of the rounding step.
        UP = 1,
    }
}

/// `struct PTH_LEAD_DEF`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PthLeadDef {
    /// `m_shape = PTH_LEAD_SHAPE::ROUND`: the lead cross-section shape.
    pub shape: PthLeadShape,
    /// `m_minX = 0`: the smallest X dimension of the lead.
    pub min_x: i32,
    /// `m_maxX = 0`: the largest X dimension of the lead.
    pub max_x: i32,
    /// `m_minY = 0`: the smallest Y dimension of the lead (rectangular leads only).
    pub min_y: i32,
    /// `m_maxY = 0`: the largest Y dimension of the lead (rectangular leads only).
    pub max_y: i32,
}

impl Default for PthLeadDef {
    /// The default member initializers.
    fn default() -> Self {
        Self {
            shape: PthLeadShape::ROUND,
            min_x: 0,
            max_x: 0,
            min_y: 0,
            max_y: 0,
        }
    }
}

/// `struct PTH_HOLE_SIZE_RESULT`: the allowable hole size range a standard computes for a lead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PthHoleSizeResult {
    /// `m_leadMin = 0`: the effective smallest lead size.
    pub lead_min: i32,
    /// `m_leadMax = 0`: the effective largest lead size.
    pub lead_max: i32,
    /// `m_holeMin = 0`: the smallest allowable finished hole.
    pub hole_min: i32,
    /// `m_holeMax = 0`: the largest allowable finished hole.
    pub hole_max: i32,
}

/// `class PTH_HOLE_SIZE_STANDARD`: a source of hole size rules.
pub trait PthHoleSizeStandard {
    /// `virtual const wxString& GetID() const = 0`.
    fn get_id(&self) -> &WxString;
    /// `virtual const wxString& GetDisplayName() const = 0`.
    fn get_display_name(&self) -> &WxString;
    /// `virtual int GetLevelCount() const = 0`.
    fn get_level_count(&self) -> i32;
    /// `virtual wxString GetLevelName( int aLevel ) const = 0`.
    fn get_level_name(&self, level: i32) -> Result<WxString>;
    /// `virtual int GetMinHoleAddend( int aLevel ) const = 0`.
    fn get_min_hole_addend(&self, level: i32) -> Result<i32>;
    /// `virtual int GetMaxHoleAddend( int aLevel ) const = 0`.
    fn get_max_hole_addend(&self, level: i32) -> Result<i32>;
    /// `virtual PTH_HOLE_SIZE_RESULT ComputeHoleSize( int aLevel, const PTH_LEAD_DEF& aLead )
    /// const = 0`.
    fn compute_hole_size(&self, level: i32, lead: &PthLeadDef) -> Result<PthHoleSizeResult>;
}

/// `int ComputeRecommendedPthHoleSize( const PTH_HOLE_SIZE_RESULT& aRange, int aRoundingStep,
/// PTH_HOLE_ROUNDING aRounding )`.
pub fn compute_recommended_pth_hole_size(
    _range: &PthHoleSizeResult,
    _rounding_step: i32,
    _rounding: PthHoleRounding,
) -> Result<i32> {
    // UNPORTED(common.application.ui.p031): ComputeRecommendedPthHoleSize(const PTH_HOLE_SIZE_RESULT&, int, PTH_HOLE_ROUNDING)
    unported(
        "ComputeRecommendedPthHoleSize(const PTH_HOLE_SIZE_RESULT&, int, PTH_HOLE_ROUNDING)",
        COMMON_UI_P031,
    )
}

/// `const PTH_HOLE_SIZE_STANDARD* FindPthHoleSizeStandard( const wxString& aId )`.
pub fn find_pth_hole_size_standard(
    _id: &WxString,
) -> Result<Option<&'static dyn PthHoleSizeStandard>> {
    // UNPORTED(common.application.ui.p031): FindPthHoleSizeStandard(const wxString&)
    unported("FindPthHoleSizeStandard(const wxString&)", COMMON_UI_P031)
}

/// `const std::vector<const PTH_HOLE_SIZE_STANDARD*>& GetPthHoleSizeStandards()`.
pub fn get_pth_hole_size_standards() -> Result<Vec<&'static dyn PthHoleSizeStandard>> {
    // UNPORTED(common.application.ui.p031): GetPthHoleSizeStandards()
    unported("GetPthHoleSizeStandards()", COMMON_UI_P031)
}
