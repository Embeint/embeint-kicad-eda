// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad pcbnew/pcb_track_types.h; copyright The KiCad Developers.
//! Parent-coordinated minimum co-port for router size settings. The owner is
//! `pcbnew.application.pure.p001`; that unit adopts this one canonical VIATYPE.
//! Other declarations of pcb_track_types.h are not claimed here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViaType(pub i32);
impl ViaType {
    pub const THROUGH: Self = Self(4);
    pub const BURIED: Self = Self(3);
    pub const BLIND: Self = Self(2);
    pub const MICROVIA: Self = Self(1);
    pub const NOT_DEFINED: Self = Self(0);
}
