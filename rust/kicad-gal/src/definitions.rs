// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/gal/definitions.h` (unit `include.gal.application.pure.p001`): the rendering
//! targets and the view's layer limit.

use crate::headers::{HeaderError, HeaderResult};

/// `MAX_LAYERS_FOR_VIEW`: the number of layers a view may hold. Used in `view.h` to
/// initialize `VIEW_MAX_LAYERS` and in `graphics_abstraction_layer.cpp`.
pub const MAX_LAYERS_FOR_VIEW: i32 = 2048;

/// `KIGFX::RENDER_TARGET`: the possible rendering targets.
///
/// The unscoped enumeration has no fixed underlying type and its enumerators span `0..=4`, so
/// its values are `0..=7` (those of the smallest bit-field holding every enumerator). Forming
/// any other value with `static_cast` is undefined, so [`RenderTarget::new`] refuses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RenderTarget(i32);

impl RenderTarget {
    /// `TARGET_CACHED`: main rendering target (cached).
    pub const CACHED: Self = Self(0);
    /// `TARGET_NONCACHED`: auxiliary rendering target (noncached).
    pub const NONCACHED: Self = Self(1);
    /// `TARGET_OVERLAY`: items that may change while the view stays the same (noncached).
    pub const OVERLAY: Self = Self(2);
    /// `TARGET_TEMP`: temporary target for drawing in separate layer.
    pub const TEMP: Self = Self(3);
    /// `TARGETS_NUMBER`: number of available rendering targets.
    pub const TARGETS_NUMBER: Self = Self(4);

    /// The enumerators in declaration order, with their names.
    pub const NAMED: [(&'static str, Self); 5] = [
        ("TARGET_CACHED", Self::CACHED),
        ("TARGET_NONCACHED", Self::NONCACHED),
        ("TARGET_OVERLAY", Self::OVERLAY),
        ("TARGET_TEMP", Self::TEMP),
        ("TARGETS_NUMBER", Self::TARGETS_NUMBER),
    ];

    /// `static_cast<RENDER_TARGET>( aValue )`.
    ///
    /// # Errors
    /// [`HeaderError::Undefined`] for a value outside `0..=7`.
    pub fn new(value: i32) -> HeaderResult<Self> {
        if (0..=7).contains(&value) {
            Ok(Self(value))
        } else {
            Err(HeaderError::Undefined {
                operation: "RENDER_TARGET conversion",
            })
        }
    }

    /// The integral value (the implicit conversion to `int`).
    pub const fn value(self) -> i32 {
        self.0
    }
}
