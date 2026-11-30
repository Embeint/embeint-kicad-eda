// SPDX-License-Identifier: GPL-3.0-or-later
//! What the `libs/core/include/core` UI-class header bodies share (unit
//! [`UI_HEADER_UNIT`]): their error type and the wx assertion host.
//!
//! # Assertions
//!
//! `wxCHECK_MSG( cond, ret, msg )` and `wxFAIL_MSG( msg )` expand (wx 3.2.4, `wxDEBUG_LEVEL` 1)
//! to `if( wxTheAssertHandler && ( wxOnAssert( __FILE__, __LINE__, __WXFUNCTION__, cond, msg ),
//! wxTrapInAssert ) ) { wxTrapInAssert = false; wxTrap(); }`, `wxCHECK_MSG` passing `#cond` and
//! `wxFAIL_MSG` the already quoted `"Assert failure"`; `wxCHECK_MSG`'s `#cond` is stringified once
//! more on the way, so it arrives quoted too (observed in the oracle). The assertion handler is a host effect no
//! unit ports, so the bodies take it as `on_assert`, called with that `wxOnAssert` call's
//! arguments ([`WxAssert`]): `Ok` continues as the reference does when the handler returns (wx's
//! default handler does without a `wxApp`), an error stops the body there. A host without a
//! handler is a callee that returns `Ok` without effect. The production callee is
//! [`deferred_assert`].

use core::fmt;

/// This unit: `json_serializers.h`, `kicad_algo.h`, `multivector.h`, `raii.h` and `utf8.h`.
pub const UI_HEADER_UNIT: &str = "libs.core.include.core.application.ui.p001";

/// The unit owning `libs/core/utf8.cpp`, where `utf8.h`'s out-of-line members are defined
/// ([`crate::utf8_source`] and the crate `kicad_core_utf8`).
pub const UTF8_SOURCE_UNIT: &str = "libs.core.application.ui.p001";

/// The upstream symbol of the host assertion effect.
pub const WX_ON_ASSERT: &str = "wxOnAssert";

/// Port-imposed bound on the iterations of one floating-point wrap loop of
/// `alg::within_wrapped_range` (see [`crate::kicad_algo`]). The reference has none.
pub const WRAP_LOOP_LIMIT: u64 = 1 << 28;

/// Why a body did not complete.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiHeaderError {
    /// The body reached a callee no accepted unit implements.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
    /// The pinned C++ evaluation is undefined for this input (a float-to-int conversion out of
    /// range, a dereferenced end or null position, a non-terminating loop). No result exists to
    /// reproduce.
    Undefined {
        upstream: &'static str,
        reason: &'static str,
    },
    /// The port could not allocate what the reference allocates (the reference would throw
    /// `std::bad_alloc`).
    Alloc { upstream: &'static str },
    /// A floating-point wrap loop of `alg::within_wrapped_range` would run more than
    /// [`WRAP_LOOP_LIMIT`] iterations: a port limit, not a reference behaviour.
    IterationLimit { upstream: &'static str, limit: u64 },
    /// The pinned C++ evaluation is defined but its result is unspecified, and the reference's
    /// value depends on the process (the relative addresses of two objects): the port has no
    /// deterministic result to reproduce.
    Unspecified {
        upstream: &'static str,
        reason: &'static str,
    },
}

impl fmt::Display for UiHeaderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unported { upstream, unit } => {
                write!(formatter, "{upstream} is unported ({unit})")
            }
            Self::Undefined { upstream, reason } => {
                write!(formatter, "{upstream} is undefined here: {reason}")
            }
            Self::Alloc { upstream } => write!(formatter, "{upstream} could not allocate"),
            Self::IterationLimit { upstream, limit } => {
                write!(formatter, "{upstream} would exceed {limit} loop iterations")
            }
            Self::Unspecified { upstream, reason } => {
                write!(formatter, "{upstream} is unspecified here: {reason}")
            }
        }
    }
}

/// Result of the bodies of this unit.
pub type UiResult<T> = Result<T, UiHeaderError>;

/// The arguments of one `wxOnAssert( __FILE__, __LINE__, __WXFUNCTION__, cond, msg )` call.
/// `__FILE__` is the compiler's spelling of the header path and is left to the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WxAssert {
    /// The pinned file the assertion is in: a header relative to `libs/core/include/core`,
    /// `utf8.cpp` for `libs/core/utf8.cpp`, or `strconv.cpp` for wxWidgets 3.2.4's
    /// `src/common/strconv.cpp` (reached through the `utf8.cpp` conversions).
    pub header: &'static str,
    /// `__LINE__` in that header.
    pub line: u32,
    /// `__WXFUNCTION__` (GCC's `__FUNCTION__`: the unqualified function name).
    pub function: &'static str,
    /// The condition argument (`#cond`, or `"Assert failure"` with its quotes for `wxFAIL_MSG`).
    pub condition: &'static str,
    /// The `wxT( ... )` message.
    pub message: &'static str,
}

/// The host's `wxOnAssert`: `Ok` when it returns (and did not request `wxTrap()`), an error to
/// stop the body there.
pub type OnAssert<'a> = dyn FnMut(&WxAssert) -> UiResult<()> + 'a;

/// The production `wxOnAssert`: deferred. No unit ports the wx assertion handler; the call is
/// reached from this unit's own bodies, so the deferral names this unit.
pub fn deferred_assert(_assert: &WxAssert) -> UiResult<()> {
    // UNPORTED(libs.core.include.core.application.ui.p001): wxOnAssert
    Err(UiHeaderError::Unported {
        upstream: WX_ON_ASSERT,
        unit: UI_HEADER_UNIT,
    })
}

/// `wxFAIL_MSG( msg )`'s condition argument.
pub const FAIL_CONDITION: &str = "\"Assert failure\"";
