// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/import_export.h`: the macros that export symbols from a DLL/DSO.
//!
//! They expand to compiler attributes that have no portable counterpart; the port records the
//! token sequence each macro expands to (as the preprocessor's `#` operator spells it) for the
//! configuration the preprocessor selects, so the expansion can be compared with the oracle's.

/// The preprocessor configuration the header's conditionals read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    /// `defined(_WIN32)`.
    pub win32: bool,
    /// `__GNUC__` when defined.
    pub gnuc: Option<u32>,
    /// `defined(__clang__)`.
    pub clang: bool,
    /// `defined(COMPILING_DLL)`.
    pub compiling_dll: bool,
}

impl Target {
    /// The pinned oracle's configuration: Linux, GCC 13, `COMPILING_DLL` as given.
    pub const fn linux_gcc13(compiling_dll: bool) -> Self {
        Self {
            win32: false,
            gnuc: Some(13),
            clang: false,
            compiling_dll,
        }
    }
}

/// The expansion of every macro of the header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Macros {
    /// `APIEXPORT`.
    pub apiexport: &'static str,
    /// `APIIMPORT`.
    pub apiimport: &'static str,
    /// `APILOCAL`.
    pub apilocal: &'static str,
    /// `APIVISIBLE`.
    pub apivisible: &'static str,
    /// `KIFACE_API`.
    pub kiface_api: &'static str,
    /// `KIFACE_LOCAL`.
    pub kiface_local: &'static str,
    /// Whether the header's `#pragma message ( "warning: a supported C++ compiler is
    /// required" )` is emitted (neither `_WIN32` nor GCC 4 or later).
    pub unsupported_compiler_message: bool,
}

const VISIBILITY_DEFAULT: &str = "__attribute__ ((visibility(\"default\")))";
const VISIBILITY_HIDDEN: &str = "__attribute__ ((visibility(\"hidden\")))";

/// The macros as the header defines them for `target`, branch for branch.
pub const fn macros(target: Target) -> Macros {
    let gnu4 = match target.gnuc {
        Some(major) => major >= 4,
        None => false,
    };
    let (apiexport, apiimport, apilocal, unsupported) = if target.win32 {
        ("__declspec(dllexport)", "__declspec(dllimport)", "", false)
    } else if gnu4 {
        (
            VISIBILITY_DEFAULT,
            VISIBILITY_DEFAULT,
            VISIBILITY_HIDDEN,
            false,
        )
    } else {
        ("", "", "", true)
    };
    let apivisible = if target.gnuc.is_some() || target.clang {
        VISIBILITY_DEFAULT
    } else {
        ""
    };
    Macros {
        apiexport,
        apiimport,
        apilocal,
        apivisible,
        kiface_api: if target.compiling_dll {
            apiexport
        } else {
            apiimport
        },
        kiface_local: apilocal,
        unsupported_compiler_message: unsupported,
    }
}
