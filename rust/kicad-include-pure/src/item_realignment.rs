// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/item_realignment.h`: the best-fit realignment interface. `ITEM_REALIGNER_BASE` is
//! a trait; `ORTHO_ITEM_REALIGNER::GetTransform` is defined in `common/item_realignment.cpp`
//! ([`REALIGNMENT_JSON_UNIT`]).

use kicad_math::eda_angle::EdaAngle;
use kicad_math::Vector2I;

use crate::{unported, Result, REALIGNMENT_JSON_UNIT};

/// `ITEM_REALIGNER_BASE::TRANSFORM`: an aggregate of a rotation and a translation.
///
/// `Default` is the implicit default constructor, which default-constructs both members
/// (`EDA_ANGLE()` is 0 degrees, `VECTOR2I()` is (0, 0)); value-initialisation (`TRANSFORM{}`)
/// gives the same. `Clone`/`Copy` are the implicit copy operations.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transform {
    /// `m_Rotation`.
    pub m_rotation: EdaAngle,
    /// `m_Translation`.
    pub m_translation: Vector2I,
}

/// `ITEM_REALIGNER_BASE`: computes the best-fit transform aligning two lists of matching
/// points. Its only member is the pure virtual `GetTransform`; it declares no destructor (the
/// implicit one is public and non-virtual).
pub trait ItemRealignerBase {
    /// `virtual std::optional<TRANSFORM> GetTransform( const std::vector<VECTOR2I>& aPtsA,
    /// const std::vector<VECTOR2I>& aPtsB ) const = 0`: the transform to apply to the new
    /// points (`aPtsB`) to best align them to the old ones (`aPtsA`).
    fn get_transform(&self, pts_a: &[Vector2I], pts_b: &[Vector2I]) -> Result<Option<Transform>>;
}

/// `ORTHO_ITEM_REALIGNER`: the realigner snapping the baseline rotation to multiples of 90
/// degrees.
#[derive(Clone, Copy, Debug, Default)]
pub struct OrthoItemRealigner;

impl ItemRealignerBase for OrthoItemRealigner {
    fn get_transform(&self, _pts_a: &[Vector2I], _pts_b: &[Vector2I]) -> Result<Option<Transform>> {
        // UNPORTED(common.application.ui.p024): ORTHO_ITEM_REALIGNER::GetTransform
        unported("ORTHO_ITEM_REALIGNER::GetTransform", REALIGNMENT_JSON_UNIT)
    }
}
