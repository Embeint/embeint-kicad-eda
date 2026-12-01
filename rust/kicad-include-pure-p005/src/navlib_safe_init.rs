// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/navlib_safe_init.h`: the safe initialization wrapper for the 3Dconnexion navlib SDK.
//!
//! The header only declares the two functions; both bodies (the macOS `SIGABRT` handler with
//! `siglongjmp`, the `try`/`catch` of other platforms and the crash latch) are in
//! `common/navlib_safe_init.cpp`, owned by [`COMMON_UI_P029`].

use crate::{unported, Result, COMMON_UI_P029};

/// `KICOMMON_API bool SafeNavlibInit( const std::function<void()>& aInitFunc )`: run
/// `aInitFunc`, recovering from exceptions (and on macOS from `abort()`); `true` if it
/// completed without error.
pub fn safe_navlib_init(_init_func: &mut dyn FnMut()) -> Result<bool> {
    // UNPORTED(common.application.ui.p029): SafeNavlibInit(const std::function<void()>&)
    unported(
        "SafeNavlibInit(const std::function<void()>&)",
        COMMON_UI_P029,
    )
}

/// `KICOMMON_API bool NavlibDriverCrashed()`: whether an earlier `SafeNavlibInit` detected a
/// driver crash.
pub fn navlib_driver_crashed() -> Result<bool> {
    // UNPORTED(common.application.ui.p029): NavlibDriverCrashed()
    unported("NavlibDriverCrashed()", COMMON_UI_P029)
}
