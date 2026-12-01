// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2013-2017  Cirilo Bernardo
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.

//! The `IDF3` namespace of `idf_common.h` (lines 57-231): its enumerations and free functions.
//!
//! Every enumeration is an `enum class` without a stated underlying type, so its underlying
//! type is `int` and it holds every `int`, named or not ([dcl.enum]/5 and /8). Each is a
//! newtype over `i32` with its enumerators as associated constants.

use crate::common::{IdfOutline, IdfPoint, IdfSegment};
use crate::{unported, IdfError, IDF_COMMON_UNIT};

/// Defines a scoped enumeration as a newtype over its underlying `int`.
macro_rules! scoped_enum {
    ($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $variant:ident = $value:expr),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub struct $name(pub i32);

        impl $name {
            $($(#[$vdoc])* pub const $variant: Self = Self($value);)+

            /// Every enumerator with its name, in declaration order.
            pub const ENUMERATORS: &'static [(&'static str, Self)] =
                &[$((stringify!($variant), Self::$variant)),+];

            /// The enumerator this value equals, if any.
            pub fn name(self) -> Option<&'static str> {
                Self::ENUMERATORS.iter().find(|(_, v)| *v == self).map(|(n, _)| *n)
            }
        }
    };
}

scoped_enum! {
    /// `IDF3::FILE_STATE`: state values for the IDF parser's input.
    FileState {
        /// No data has been read; expecting `.HEADER`.
        FILE_START = 0,
        /// The header has been read; expecting `.BOARD_OUTLINE`.
        FILE_HEADER = 1,
        /// The board outline has been read; most sections can be accepted.
        FILE_OUTLINE = 2,
        /// Placement has been read; no further sections can be accepted.
        FILE_PLACEMENT = 3,
        /// The file is invalid.
        FILE_INVALID = 4,
        /// Other errors while processing the file.
        FILE_ERROR = 5,
    }
}

scoped_enum! {
    /// `IDF3::IDF_VERSION`: the supported IDF versions (3.0 and 2.0 only).
    IdfVersion {
        /// Version 2 has read support only; files are written as IDFv3.
        IDF_V2 = 0,
        /// Version 3 has full read/write support.
        IDF_V3 = 1,
    }
}

scoped_enum! {
    /// `IDF3::KEY_OWNER`: the type of CAD which owns an object.
    KeyOwner {
        /// Either MCAD or ECAD may modify a feature.
        UNOWNED = 0,
        /// Only MCAD may modify a feature.
        MCAD = 1,
        /// Only ECAD may modify a feature.
        ECAD = 2,
    }
}

scoped_enum! {
    /// `IDF3::KEY_HOLETYPE`: the purpose of an IDF hole.
    KeyHoletype {
        /// The drill hole is for a pin.
        PIN = 0,
        /// The drill hole is for a via.
        VIA = 1,
        /// The drill hole is for mounting.
        MTG = 2,
        /// The drill hole is for tooling.
        TOOL = 3,
        /// The user has specified a custom type.
        OTHER = 4,
    }
}

scoped_enum! {
    /// `IDF3::KEY_PLATING`: the plating condition of a hole.
    KeyPlating {
        /// Plate-through hole.
        PTH = 0,
        /// Non-plate-through hole.
        NPTH = 1,
    }
}

scoped_enum! {
    /// `IDF3::KEY_REFDES`: a component's reference designator class.
    KeyRefdes {
        /// The feature is associated with the board.
        BOARD = 0,
        /// The feature is associated with a component with no RefDes.
        NOREFDES = 1,
        /// The feature is associated with an IDF panel.
        PANEL = 2,
        /// A reference designator as assigned by the CAD software.
        REFDES = 3,
    }
}

scoped_enum! {
    /// `IDF3::CAD_TYPE`: the class of CAD program opening or modifying a file.
    CadType {
        /// An electrical CAD is opening/modifying the file.
        CAD_ELEC = 0,
        /// A mechanical CAD is opening/modifying the file.
        CAD_MECH = 1,
        /// Invalid.
        CAD_INVALID = 2,
    }
}

scoped_enum! {
    /// `IDF3::IDF_LAYER`: the IDF layer classes and groupings.
    IdfLayer {
        /// Top.
        LYR_TOP = 0,
        /// Bottom.
        LYR_BOTTOM = 1,
        /// Both.
        LYR_BOTH = 2,
        /// Inner.
        LYR_INNER = 3,
        /// All.
        LYR_ALL = 4,
        /// Invalid.
        LYR_INVALID = 5,
    }
}

scoped_enum! {
    /// `IDF3::OUTLINE_TYPE`: the class of outline.
    OutlineType {
        /// Board.
        OTLN_BOARD = 0,
        /// Other.
        OTLN_OTHER = 1,
        /// Placement.
        OTLN_PLACE = 2,
        /// Route.
        OTLN_ROUTE = 3,
        /// Placement keepout.
        OTLN_PLACE_KEEPOUT = 4,
        /// Route keepout.
        OTLN_ROUTE_KEEPOUT = 5,
        /// Via keepout.
        OTLN_VIA_KEEPOUT = 6,
        /// Placement group.
        OTLN_GROUP_PLACE = 7,
        /// Component.
        OTLN_COMPONENT = 8,
        /// Invalid.
        OTLN_INVALID = 9,
    }
}

scoped_enum! {
    /// `IDF3::COMP_TYPE`: whether a component is a mechanical or electrical part.
    CompType {
        /// The component library object is an electrical part.
        COMP_ELEC = 0,
        /// The component library object is a mechanical part.
        COMP_MECH = 1,
        /// Invalid.
        COMP_INVALID = 2,
    }
}

scoped_enum! {
    /// `IDF3::IDF_UNIT`: the native unit of the board and of component outlines.
    IdfUnit {
        /// Units in the file are in millimetres.
        UNIT_MM = 0,
        /// Units in the file are in mils (thou).
        UNIT_THOU = 1,
        /// Deprecated ten-nanometre units from IDFv2.
        UNIT_TNM = 2,
        /// Invalid.
        UNIT_INVALID = 3,
    }
}

scoped_enum! {
    /// `IDF3::IDF_PLACEMENT`: the placement status of a component.
    IdfPlacement {
        /// The component location on the board has not been specified.
        PS_UNPLACED = 0,
        /// The location has been specified and may be modified by ECAD or MCAD.
        PS_PLACED = 1,
        /// The location has been specified and may only be modified by MCAD.
        PS_MCAD = 2,
        /// The location has been specified and may only be modified by ECAD.
        PS_ECAD = 3,
        /// Invalid.
        PS_INVALID = 4,
    }
}

/// The enumerators of one enumeration as `(name, value)`.
fn values<T: Copy>(list: &[(&'static str, T)], value: fn(T) -> i32) -> Vec<(&'static str, i32)> {
    list.iter().map(|(n, v)| (*n, value(*v))).collect()
}

/// Every enumeration of the namespace with its enumerators, in declaration order.
pub fn enumerations() -> Vec<(&'static str, Vec<(&'static str, i32)>)> {
    vec![
        ("FILE_STATE", values(FileState::ENUMERATORS, |v| v.0)),
        ("IDF_VERSION", values(IdfVersion::ENUMERATORS, |v| v.0)),
        ("KEY_OWNER", values(KeyOwner::ENUMERATORS, |v| v.0)),
        ("KEY_HOLETYPE", values(KeyHoletype::ENUMERATORS, |v| v.0)),
        ("KEY_PLATING", values(KeyPlating::ENUMERATORS, |v| v.0)),
        ("KEY_REFDES", values(KeyRefdes::ENUMERATORS, |v| v.0)),
        ("CAD_TYPE", values(CadType::ENUMERATORS, |v| v.0)),
        ("IDF_LAYER", values(IdfLayer::ENUMERATORS, |v| v.0)),
        ("OUTLINE_TYPE", values(OutlineType::ENUMERATORS, |v| v.0)),
        ("COMP_TYPE", values(CompType::ENUMERATORS, |v| v.0)),
        ("IDF_UNIT", values(IdfUnit::ENUMERATORS, |v| v.0)),
        ("IDF_PLACEMENT", values(IdfPlacement::ENUMERATORS, |v| v.0)),
    ]
}

/// `double CalcAngleRad( const IDF_POINT& aStartPoint, const IDF_POINT& aEndPoint )`.
pub fn calc_angle_rad(_start_point: &IdfPoint, _end_point: &IdfPoint) -> Result<f64, IdfError> {
    // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF3::CalcAngleRad
    unported("IDF3::CalcAngleRad", IDF_COMMON_UNIT)
}

/// `double CalcAngleDeg( const IDF_POINT& aStartPoint, const IDF_POINT& aEndPoint )`.
pub fn calc_angle_deg(_start_point: &IdfPoint, _end_point: &IdfPoint) -> Result<f64, IdfError> {
    // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF3::CalcAngleDeg
    unported("IDF3::CalcAngleDeg", IDF_COMMON_UNIT)
}

/// `void GetOutline( std::list<IDF_SEGMENT*>& aLines, IDF_OUTLINE& aOutline )`: moves the
/// contiguous segments of `lines` holding the leftmost point into `outline`.
pub fn get_outline(
    _lines: &mut Vec<Box<IdfSegment>>,
    _outline: &mut IdfOutline,
) -> Result<(), IdfError> {
    // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF3::GetOutline
    unported("IDF3::GetOutline", IDF_COMMON_UNIT)
}
