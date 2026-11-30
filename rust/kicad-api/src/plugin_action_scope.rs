// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/api/plugin_action_scope.h`.

/// `enum class PLUGIN_ACTION_SCOPE`. Its underlying type is the implicit `int`, so every `int`
/// is a value of the type; a value that is no enumerator is [`PluginActionScope::Other`], built
/// only by [`PluginActionScope::from_int`], so each `int` has exactly one representation and the
/// derived `PartialEq`, `Eq` and `Hash` agree with the underlying value. The built-in relational
/// operators of a scoped enumeration compare the underlying values, so `PartialOrd` and `Ord`
/// order by [`PluginActionScope::to_int`]: `from_int(-1) < Invalid`, as in C++.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PluginActionScope {
    /// `INVALID` (0).
    Invalid,
    /// `PCB` (1).
    Pcb,
    /// `SCHEMATIC` (2).
    Schematic,
    /// `FOOTPRINT` (3).
    Footprint,
    /// `SYMBOL` (4).
    Symbol,
    /// `PROJECT_MANAGER` (5).
    ProjectManager,
    /// `FOOTPRINT_WIZARD` (6).
    FootprintWizard,
    /// Any other `int`.
    Other(NonEnumerator),
}

/// A `PLUGIN_ACTION_SCOPE` value that is no enumerator (never 0 to 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NonEnumerator(i32);

impl NonEnumerator {
    /// The underlying `int`.
    pub const fn value(self) -> i32 {
        self.0
    }
}

impl PartialOrd for PluginActionScope {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PluginActionScope {
    /// `aLeft <=> aRight`: the underlying `int` values compared.
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.to_int().cmp(&other.to_int())
    }
}

impl PluginActionScope {
    /// The enumerators in declaration order.
    pub const ENUMERATORS: [Self; 7] = [
        Self::Invalid,
        Self::Pcb,
        Self::Schematic,
        Self::Footprint,
        Self::Symbol,
        Self::ProjectManager,
        Self::FootprintWizard,
    ];

    /// `static_cast<PLUGIN_ACTION_SCOPE>( aValue )`.
    pub const fn from_int(value: i32) -> Self {
        match value {
            0 => Self::Invalid,
            1 => Self::Pcb,
            2 => Self::Schematic,
            3 => Self::Footprint,
            4 => Self::Symbol,
            5 => Self::ProjectManager,
            6 => Self::FootprintWizard,
            _ => Self::Other(NonEnumerator(value)),
        }
    }

    /// `static_cast<int>( aScope )`.
    pub const fn to_int(self) -> i32 {
        match self {
            Self::Invalid => 0,
            Self::Pcb => 1,
            Self::Schematic => 2,
            Self::Footprint => 3,
            Self::Symbol => 4,
            Self::ProjectManager => 5,
            Self::FootprintWizard => 6,
            Self::Other(value) => value.0,
        }
    }

    /// The enumerator's C++ name, or `None` for a non-enumerator.
    pub const fn name(self) -> Option<&'static str> {
        match self {
            Self::Invalid => Some("INVALID"),
            Self::Pcb => Some("PCB"),
            Self::Schematic => Some("SCHEMATIC"),
            Self::Footprint => Some("FOOTPRINT"),
            Self::Symbol => Some("SYMBOL"),
            Self::ProjectManager => Some("PROJECT_MANAGER"),
            Self::FootprintWizard => Some("FOOTPRINT_WIZARD"),
            Self::Other(_) => None,
        }
    }
}
