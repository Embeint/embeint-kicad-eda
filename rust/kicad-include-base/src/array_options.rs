// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/array_options.h`: the options that govern an array of items.
//!
//! `ARRAY_OPTIONS` keeps its protected members as public fields (a derived class reads and
//! writes them); its pure virtual members are the [`ArrayOptionsApi`] trait. The constructors
//! of `ARRAY_GRID_OPTIONS` and `ARRAY_CIRCULAR_OPTIONS` are inline, but construct their
//! `ARRAY_AXIS` members with the constructor `common/array_axis.cpp` defines, so the
//! production constructors now use the canonical implemented axes; [`ArrayGridOptions::construct_with`] and
//! [`ArrayCircularOptions::construct_with`] run the same member initialisation with the axis
//! constructor supplied by the caller. Their overrides are defined in `common/array_options.cpp`
//! (unit [`ARRAY_OPTIONS_UNIT`]) and are deferred.

use crate::array_axis::ArrayAxis;
use crate::{unported, unscoped_enum, Result, ARRAY_OPTIONS_UNIT};
use kicad_map_helpers::wx_string::WxString;
use kicad_math::eda_angle::{EdaAngle, ANGLE_0};
use kicad_math::Vector2I;

unscoped_enum! {
    /// `ARRAY_OPTIONS::ARRAY_TYPE_T` (unscoped, no fixed underlying type: values `0..=1`).
    ArrayTypeT (0, 1) {
        /// A grid (x*y) array.
        ARRAY_GRID = 0,
        /// A circular array.
        ARRAY_CIRCULAR = 1,
    }
}

/// `ARRAY_OPTIONS::TRANSFORM`: transform applied to an object by this array. The implicit
/// default constructor default-constructs both members (`VECTOR2I` is `(0, 0)` and
/// `EDA_ANGLE` is `0`), as `Default` does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transform {
    pub offset: Vector2I,
    pub rotation: EdaAngle,
}

/// The data members of `ARRAY_OPTIONS` (all protected).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrayOptions {
    pub array_type: ArrayTypeT,
    /// True if this array numbers the new items.
    pub should_number: bool,
    /// True if this array should arrange the selected items instead of creating an array of
    /// copies of the selection.
    pub arrange_selection: bool,
    /// True if this array will rename any footprints to be unique.
    pub reannotate_footprints: bool,
    /// True if this array's number starts from the preset point; false if the array numbering
    /// starts from some externally provided point.
    pub numbering_start_is_specified: bool,
}

impl ArrayOptions {
    /// `ARRAY_OPTIONS( ARRAY_TYPE_T aType )`.
    pub fn new(array_type: ArrayTypeT) -> Self {
        Self {
            array_type,
            should_number: false,
            arrange_selection: false,
            reannotate_footprints: false,
            numbering_start_is_specified: false,
        }
    }

    /// `bool ShouldNumberItems() const`.
    pub fn should_number_items(&self) -> bool {
        self.should_number
    }

    /// `void SetShouldNumber( bool aShouldNumber )`.
    pub fn set_should_number(&mut self, should_number: bool) {
        self.should_number = should_number;
    }

    /// `bool ShouldArrangeSelection() const`.
    pub fn should_arrange_selection(&self) -> bool {
        self.arrange_selection
    }

    /// `void SetShouldArrangeSelection( bool aShouldArrange )`.
    pub fn set_should_arrange_selection(&mut self, should_arrange: bool) {
        self.arrange_selection = should_arrange;
    }

    /// `bool ShouldReannotateFootprints() const`.
    pub fn should_reannotate_footprints(&self) -> bool {
        self.reannotate_footprints
    }

    /// `void SetSShouldReannotateFootprints( bool aShouldReannotate )` (sic).
    pub fn set_s_should_reannotate_footprints(&mut self, should_reannotate: bool) {
        self.reannotate_footprints = should_reannotate;
    }

    /// `bool GetNumberingStartIsSpecified() const`: `m_shouldNumber &&
    /// m_numberingStartIsSpecified`.
    pub fn get_numbering_start_is_specified(&self) -> bool {
        self.should_number && self.numbering_start_is_specified
    }

    /// `void SetNumberingStartIsSpecified( bool aIsSpecified )`.
    pub fn set_numbering_start_is_specified(&mut self, is_specified: bool) {
        self.numbering_start_is_specified = is_specified;
    }
}

/// The virtual interface of `ARRAY_OPTIONS`: the three pure virtual members. The virtual
/// destructor `~ARRAY_OPTIONS(){}` is empty and needs no counterpart.
pub trait ArrayOptionsApi {
    /// The `ARRAY_OPTIONS` base subobject.
    fn base(&self) -> &ArrayOptions;

    /// The `ARRAY_OPTIONS` base subobject, mutable.
    fn base_mut(&mut self) -> &mut ArrayOptions;

    /// `virtual TRANSFORM GetTransform( int aN, const VECTOR2I& aPos ) const = 0`.
    fn get_transform(&self, n: i32, pos: &Vector2I) -> Result<Transform>;

    /// `virtual int GetArraySize() const = 0`.
    fn get_array_size(&self) -> Result<i32>;

    /// `virtual wxString GetItemNumber( int n ) const = 0`.
    fn get_item_number(&self, n: i32) -> Result<WxString>;
}

/// `ARRAY_GRID_OPTIONS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrayGridOptions {
    pub base: ArrayOptions,
    /// Are the grid positions relative to item (0, 0), or the grid center?
    pub centred: bool,
    /// `long m_nx` (`long` is 64-bit on the LP64 oracle).
    pub nx: i64,
    pub ny: i64,
    pub horizontal_then_vertical: bool,
    pub reverse_numbering_alternate: bool,
    pub delta: Vector2I,
    pub offset: Vector2I,
    pub stagger: i64,
    pub stagger_rows: bool,
    pub two_d_array_numbering: bool,
    pub pri_axis: ArrayAxis,
    pub sec_axis: ArrayAxis,
}

impl ArrayGridOptions {
    /// `ARRAY_GRID_OPTIONS()`, constructing its axes with the implemented `ARRAY_AXIS()`.
    pub fn new() -> Result<Self> {
        Self::construct_with(&mut ArrayAxis::new)
    }

    /// The constructor's member initialisation in declaration order, `ARRAY_AXIS()` being
    /// `new_axis` (called for `m_pri_axis`, then `m_sec_axis`, after every other member).
    pub fn construct_with(new_axis: &mut dyn FnMut() -> Result<ArrayAxis>) -> Result<Self> {
        let base = ArrayOptions::new(ArrayTypeT::ARRAY_GRID);
        let centred = false;
        let nx = 0;
        let ny = 0;
        let horizontal_then_vertical = true;
        let reverse_numbering_alternate = false;
        let delta = Vector2I::default();
        let offset = Vector2I::default();
        let stagger = 0;
        let stagger_rows = true;
        let two_d_array_numbering = false;
        let pri_axis = new_axis()?;
        let sec_axis = new_axis()?;
        Ok(Self {
            base,
            centred,
            nx,
            ny,
            horizontal_then_vertical,
            reverse_numbering_alternate,
            delta,
            offset,
            stagger,
            stagger_rows,
            two_d_array_numbering,
            pri_axis,
            sec_axis,
        })
    }

    /// `VECTOR2I gtItemPosRelativeToItem0( int n ) const` (private, sic).
    #[allow(dead_code)]
    fn gt_item_pos_relative_to_item0(&self, _n: i32) -> Result<Vector2I> {
        // UNPORTED(common.application.ui.p001): ARRAY_GRID_OPTIONS::gtItemPosRelativeToItem0
        unported(
            "ARRAY_GRID_OPTIONS::gtItemPosRelativeToItem0",
            ARRAY_OPTIONS_UNIT,
        )
    }

    /// `VECTOR2I getGridCoords( int n ) const` (private).
    #[allow(dead_code)]
    fn get_grid_coords(&self, _n: i32) -> Result<Vector2I> {
        // UNPORTED(common.application.ui.p001): ARRAY_GRID_OPTIONS::getGridCoords
        unported("ARRAY_GRID_OPTIONS::getGridCoords", ARRAY_OPTIONS_UNIT)
    }
}

impl ArrayOptionsApi for ArrayGridOptions {
    fn base(&self) -> &ArrayOptions {
        &self.base
    }

    fn base_mut(&mut self) -> &mut ArrayOptions {
        &mut self.base
    }

    fn get_transform(&self, _n: i32, _pos: &Vector2I) -> Result<Transform> {
        // UNPORTED(common.application.ui.p001): ARRAY_GRID_OPTIONS::GetTransform
        unported("ARRAY_GRID_OPTIONS::GetTransform", ARRAY_OPTIONS_UNIT)
    }

    fn get_array_size(&self) -> Result<i32> {
        // UNPORTED(common.application.ui.p001): ARRAY_GRID_OPTIONS::GetArraySize
        unported("ARRAY_GRID_OPTIONS::GetArraySize", ARRAY_OPTIONS_UNIT)
    }

    fn get_item_number(&self, _n: i32) -> Result<WxString> {
        // UNPORTED(common.application.ui.p001): ARRAY_GRID_OPTIONS::GetItemNumber
        unported("ARRAY_GRID_OPTIONS::GetItemNumber", ARRAY_OPTIONS_UNIT)
    }
}

/// `ARRAY_CIRCULAR_OPTIONS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrayCircularOptions {
    pub base: ArrayOptions,
    /// Number of point in the array (`long`).
    pub n_pts: i64,
    /// Angle between points, or 0 for each point separated by this value (decideg).
    pub angle: EdaAngle,
    pub angle_offset: EdaAngle,
    pub clockwise: bool,
    pub centre: Vector2I,
    pub rotate_items: bool,
    pub axis: ArrayAxis,
}

impl ArrayCircularOptions {
    /// `ARRAY_CIRCULAR_OPTIONS()`, constructing its axis with the implemented `ARRAY_AXIS()`.
    pub fn new() -> Result<Self> {
        Self::construct_with(&mut ArrayAxis::new)
    }

    /// The constructor's member initialisation in declaration order, `ARRAY_AXIS()` being
    /// `new_axis` (called for `m_axis`, the last member).
    pub fn construct_with(new_axis: &mut dyn FnMut() -> Result<ArrayAxis>) -> Result<Self> {
        let base = ArrayOptions::new(ArrayTypeT::ARRAY_CIRCULAR);
        let n_pts = 0;
        let angle = ANGLE_0;
        let angle_offset = ANGLE_0;
        let clockwise = false;
        let centre = Vector2I::default();
        let rotate_items = false;
        let axis = new_axis()?;
        Ok(Self {
            base,
            n_pts,
            angle,
            angle_offset,
            clockwise,
            centre,
            rotate_items,
            axis,
        })
    }
}

impl ArrayOptionsApi for ArrayCircularOptions {
    fn base(&self) -> &ArrayOptions {
        &self.base
    }

    fn base_mut(&mut self) -> &mut ArrayOptions {
        &mut self.base
    }

    fn get_transform(&self, _n: i32, _pos: &Vector2I) -> Result<Transform> {
        // UNPORTED(common.application.ui.p001): ARRAY_CIRCULAR_OPTIONS::GetTransform
        unported("ARRAY_CIRCULAR_OPTIONS::GetTransform", ARRAY_OPTIONS_UNIT)
    }

    fn get_array_size(&self) -> Result<i32> {
        // UNPORTED(common.application.ui.p001): ARRAY_CIRCULAR_OPTIONS::GetArraySize
        unported("ARRAY_CIRCULAR_OPTIONS::GetArraySize", ARRAY_OPTIONS_UNIT)
    }

    fn get_item_number(&self, _n: i32) -> Result<WxString> {
        // UNPORTED(common.application.ui.p001): ARRAY_CIRCULAR_OPTIONS::GetItemNumber
        unported("ARRAY_CIRCULAR_OPTIONS::GetItemNumber", ARRAY_OPTIONS_UNIT)
    }
}
