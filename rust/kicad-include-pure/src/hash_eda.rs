// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/hash_eda.h`: `HASH_FLAGS` and `hash_fp_item`, which is defined in
//! `common/hash_eda.cpp` ([`HASH_HOTKEYS_INCREMENT_UNIT`]).

use crate::{unported, unscoped_enum, Result, HASH_HOTKEYS_INCREMENT_UNIT};

unscoped_enum! {
    /// `enum HASH_FLAGS`: unscoped, no fixed underlying type. The enumerators span 1..=255,
    /// so its values are 0..=255 (the flags are combined with `|` as `int`s).
    HashFlags(0, 255) {
        HASH_POS = 0x01,
        /// Use coordinates relative to the parent object (footprint).
        RELATIVE_TO_PARENT_COORDS = 0x02,
        /// Use coordinates relative to the shape position.
        RELATIVE_TO_SHAPE_POS = 0x04,
        HASH_ROT = 0x08,
        HASH_LAYER = 0x10,
        HASH_NET = 0x20,
        HASH_REF = 0x40,
        HASH_VALUE = 0x80,
        /// `0xff & ~( RELATIVE_TO_PARENT_COORDS | RELATIVE_TO_SHAPE_POS )`, evaluated in `int`.
        HASH_ALL = 0xff & !(Self::RELATIVE_TO_PARENT_COORDS.0 | Self::RELATIVE_TO_SHAPE_POS.0),
    }
}

/// `std::size_t hash_fp_item( const EDA_ITEM* aItem, int aFlags )` (`size_t` is the 64-bit
/// type of the pinned LP64 build). The item is the caller's (`None` is the null pointer).
pub fn hash_fp_item<I: ?Sized>(_item: Option<&I>, _flags: i32) -> Result<u64> {
    // UNPORTED(common.application.ui.p023): hash_fp_item
    unported("hash_fp_item", HASH_HOTKEYS_INCREMENT_UNIT)
}
