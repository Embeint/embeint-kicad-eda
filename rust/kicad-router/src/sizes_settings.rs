// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad pns_sizes_settings.{h,cpp}; copyright (C) 2014 CERN / KiCad Developers.
//! All 46 definitions at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
use kicad_common::layer_ids::PcbLayerId;
use kicad_common::pcb_track_types::ViaType;
use kicad_map_helpers::wx_string::{WxError, WxString};

pub const UNIT: &str = "pcbnew.router.application.thin.replacement.p001";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizesError {
    Allocation,
    Undefined,
    String(WxError),
}
impl From<WxError> for SizesError {
    fn from(e: WxError) -> Self {
        Self::String(e)
    }
}
pub type SizesResult<T> = Result<T, SizesError>;

/// PNS::SIZES_SETTINGS, with canonical wide strings and a signed-key ordered map.
/// Copying/clearing strings and map storage uses their real portable owners.
pub struct SizesSettings {
    clearance: i32,
    min_clearance: i32,
    track_width: i32,
    track_width_is_explicit: bool,
    board_min_track_width: i32,
    via_type: ViaType,
    via_diameter: i32,
    via_drill: i32,
    diff_pair_width: i32,
    diff_pair_gap: i32,
    diff_pair_via_gap: i32,
    diff_pair_via_gap_same_as_trace_gap: bool,
    hole_to_hole: i32,
    diff_pair_hole_to_hole: i32,
    diff_pair_copper_to_hole: i32,
    layer_pairs: Vec<(i32, i32)>,
    clearance_source: WxString,
    width_source: WxString,
    diff_pair_width_source: WxString,
    diff_pair_gap_source: WxString,
}
macro_rules! scalar {
    ($get:ident,$set:ident,$field:ident,$ty:ty) => {
        pub const fn $get(&self) -> $ty {
            self.$field
        }
        pub fn $set(&mut self, value: $ty) {
            self.$field = value;
        }
    };
}
macro_rules! string {
    ($get:ident,$set:ident,$field:ident) => {
        pub fn $get(&self) -> SizesResult<WxString> {
            Ok(self.$field.try_clone()?)
        }
        pub fn $set(&mut self, value: &WxString) -> SizesResult<()> {
            self.$field = value.try_clone()?;
            Ok(())
        }
    };
}
impl Default for SizesSettings {
    fn default() -> Self {
        Self::new()
    }
}
impl SizesSettings {
    pub fn new() -> Self {
        Self {
            clearance: 0,
            min_clearance: 0,
            track_width: 155000,
            track_width_is_explicit: true,
            board_min_track_width: 0,
            via_type: ViaType::THROUGH,
            via_diameter: 600000,
            via_drill: 250000,
            diff_pair_width: 125000,
            diff_pair_gap: 180000,
            diff_pair_via_gap: 180000,
            diff_pair_via_gap_same_as_trace_gap: true,
            hole_to_hole: 0,
            diff_pair_hole_to_hole: 0,
            diff_pair_copper_to_hole: 0,
            layer_pairs: Vec::new(),
            clearance_source: WxString::new(),
            width_source: WxString::new(),
            diff_pair_width_source: WxString::new(),
            diff_pair_gap_source: WxString::new(),
        }
    }
    scalar!(clearance, set_clearance, clearance, i32);
    scalar!(min_clearance, set_min_clearance, min_clearance, i32);
    scalar!(track_width, set_track_width, track_width, i32);
    scalar!(
        track_width_is_explicit,
        set_track_width_is_explicit,
        track_width_is_explicit,
        bool
    );
    scalar!(
        board_min_track_width,
        set_board_min_track_width,
        board_min_track_width,
        i32
    );
    scalar!(via_type, set_via_type, via_type, ViaType);
    scalar!(via_diameter, set_via_diameter, via_diameter, i32);
    scalar!(via_drill, set_via_drill, via_drill, i32);
    scalar!(diff_pair_width, set_diff_pair_width, diff_pair_width, i32);
    scalar!(diff_pair_gap, set_diff_pair_gap, diff_pair_gap, i32);
    scalar!(
        diff_pair_via_gap_same_as_trace_gap,
        set_diff_pair_via_gap_same_as_trace_gap,
        diff_pair_via_gap_same_as_trace_gap,
        bool
    );
    scalar!(hole_to_hole, set_hole_to_hole, hole_to_hole, i32);
    scalar!(
        diff_pair_hole_to_hole,
        set_diff_pair_hole_to_hole,
        diff_pair_hole_to_hole,
        i32
    );
    scalar!(
        diff_pair_copper_to_hole,
        set_diff_pair_copper_to_hole,
        diff_pair_copper_to_hole,
        i32
    );
    string!(clearance_source, set_clearance_source, clearance_source);
    string!(width_source, set_width_source, width_source);
    string!(
        diff_pair_width_source,
        set_diff_pair_width_source,
        diff_pair_width_source
    );
    string!(
        diff_pair_gap_source,
        set_diff_pair_gap_source,
        diff_pair_gap_source
    );

    pub const fn diff_pair_via_gap(&self) -> i32 {
        if self.diff_pair_via_gap_same_as_trace_gap {
            self.diff_pair_gap
        } else {
            self.diff_pair_via_gap
        }
    }
    pub fn set_diff_pair_via_gap(&mut self, value: i32) {
        self.diff_pair_via_gap = value;
    }
    pub fn clear_layer_pairs(&mut self) {
        self.layer_pairs.clear();
    }
    fn set_pair_key(&mut self, key: i32, value: i32) -> SizesResult<()> {
        match self.layer_pairs.binary_search_by_key(&key, |p| p.0) {
            Ok(i) => self.layer_pairs.get_mut(i).ok_or(SizesError::Undefined)?.1 = value,
            Err(i) => {
                self.layer_pairs
                    .try_reserve(1)
                    .map_err(|_| SizesError::Allocation)?;
                self.layer_pairs.insert(i, (key, value));
            }
        }
        Ok(())
    }
    /// Insert bottom->top, then top->bottom. Existing partners are not removed.
    /// A second insertion's allocation failure retains the first completed mutation.
    pub fn add_layer_pair(&mut self, a: i32, b: i32) -> SizesResult<()> {
        let top = a.min(b);
        let bottom = a.max(b);
        self.set_pair_key(bottom, top)?;
        self.set_pair_key(top, bottom)
    }
    pub fn paired_layer(&self, layer: i32) -> Option<i32> {
        self.layer_pairs
            .binary_search_by_key(&layer, |p| p.0)
            .ok()
            .and_then(|i| self.layer_pairs.get(i).map(|p| p.1))
    }
    pub fn layer_top(&self) -> i32 {
        self.layer_pairs.first().map_or(PcbLayerId::F_CU.0, |p| p.0)
    }
    /// The value at the *first key*, not the largest key or value.
    pub fn layer_bottom(&self) -> i32 {
        self.layer_pairs.first().map_or(PcbLayerId::B_CU.0, |p| p.1)
    }
    pub fn effective_diff_pair_via_gap(&self) -> SizesResult<i32> {
        let ring = self
            .via_diameter()
            .checked_sub(self.via_drill())
            .ok_or(SizesError::Undefined)?
            / 2;
        let ordinary = self.diff_pair_via_gap();
        let holes = self
            .diff_pair_hole_to_hole()
            .checked_sub(ring.checked_mul(2).ok_or(SizesError::Undefined)?)
            .ok_or(SizesError::Undefined)?;
        let copper = self
            .diff_pair_copper_to_hole()
            .checked_sub(ring)
            .ok_or(SizesError::Undefined)?;
        Ok(ordinary.max(holes).max(copper))
    }
    // The source's empty destructor has no custom effect. Rust drops the owned map/strings.
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pairing_retains_overwritten_partners_and_first_entry_bottom() -> SizesResult<()> {
        let mut s = SizesSettings::new();
        assert_eq!((s.layer_top(), s.layer_bottom()), (0, 2));
        s.add_layer_pair(5, 2)?;
        s.add_layer_pair(2, 9)?;
        assert_eq!(s.paired_layer(5), Some(2));
        assert_eq!((s.layer_top(), s.layer_bottom()), (2, 9));
        s.add_layer_pair(-1, -1)?;
        assert_eq!((s.layer_top(), s.layer_bottom()), (-1, -1));
        s.clear_layer_pairs();
        assert_eq!(s.paired_layer(5), None);
        Ok(())
    }
    #[test]
    fn gap_switch_and_source_ordered_overflow() -> SizesResult<()> {
        let mut s = SizesSettings::new();
        s.set_diff_pair_gap(19);
        s.set_diff_pair_via_gap(23);
        assert_eq!(s.diff_pair_via_gap(), 19);
        s.set_diff_pair_via_gap_same_as_trace_gap(false);
        assert_eq!(s.effective_diff_pair_via_gap()?, 23);
        s.set_via_diameter(0);
        s.set_via_drill(5);
        s.set_diff_pair_hole_to_hole(7);
        assert_eq!(s.effective_diff_pair_via_gap()?, 23);
        s.set_diff_pair_via_gap(0);
        assert_eq!(s.effective_diff_pair_via_gap()?, 11);
        s.set_via_diameter(i32::MIN);
        s.set_via_drill(1);
        assert_eq!(s.effective_diff_pair_via_gap(), Err(SizesError::Undefined));
        Ok(())
    }
}
