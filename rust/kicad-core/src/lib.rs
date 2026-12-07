// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]

//! Portable port of KiCad `libs/core` at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7:
//!
//! * unit `libs.core.application.pure.p001`: `base64.cpp`, `observable.cpp`,
//!   `profile.cpp` and `version_compare.cpp`;
//! * unit `libs.core.include.core.application.pure.p001`: the `libs/core/include/core`
//!   header bodies (`OBSERVABLE<T>`, the `profile.h` timers, counters and latency
//!   probe members, `KI_UNION_FIND`, `KI_MST::FilterKruskal`, `MINOPTMAX<T>`,
//!   `KISPINLOCK`, `SYNC_QUEUE<T>`, `arrayDim`, `ignore_unused`, `to_underlying`);
//! * unit `include.core.application.pure.p001`: the application `include/core` header
//!   bodies (`INPLACE_FUNCTION`, `LEAK_AT_EXIT<T>`, `THROTTLE`, `KICAD_T` with its
//!   predicates, `IsA` and `dyn_cast`); its `mirror.h` bodies are in `kicad_math::mirror`;
//! * unit `libs.core.include.core.application.ui.p001`: the UI-class `libs/core/include/core`
//!   header bodies (`kicad_algo.h`'s `alg` templates, `MULTIVECTOR` with its iterators, the
//!   `raii.h` guards over a host `wxWindow`, and `UTF8`'s inline members); its
//!   `json_serializers.h` bodies need the accepted wx UTF-8 encoder and are in `kicad_core_json`,
//!   so this crate stays free of the `kicad-math` closure the geometry sources that use `alg`
//!   live in;
//! * unit `libs.core.application.ui.p001`: `libs/core/utf8.cpp`'s `UTF8::uni_forward` and
//!   `IsUTF8` ([`utf8_source`]); its members that convert through wxWidgets or write to a
//!   `std::ostream` are in `kicad_core_utf8`, for the same reason.
//!
//! The crate has no filesystem, clock, thread or global state. Time is supplied by
//! the host through [`profile::RunningClock`] and [`profile::ChronoClock`]; observable
//! subscription lists live in an explicit [`observable::ObservableArena`] instead of
//! shared pointers; the atomics and locks of the headers have one owner at a time.

pub mod base64;
pub mod filter_kruskal;
pub mod helpers;
pub mod inplace_function;
pub mod kicad_algo;
pub mod kiid;
pub mod leak_at_exit;
pub mod minoptmax;
pub mod multivector;
pub mod observable;
pub mod observable_template;
pub mod profile;
pub mod raii;
pub mod spinlock;
pub mod stdalgo;
pub mod sync_queue;
pub mod throttle;
pub mod typeinfo;
pub mod ui_header;
pub mod union_find;
pub mod utf8;
pub mod utf8_source;
pub mod version_compare;

/// The unit record's `rust_module`: the four ported source files of the unit.
pub mod libcore {
    pub use crate::{base64, observable, profile, version_compare};
}

/// The header unit's `rust_module`: the ported `libs/core/include/core` bodies.
/// `profile.h`'s bodies share [`crate::profile`] with `profile.cpp`.
pub mod include_core {
    pub use crate::{
        filter_kruskal, helpers, minoptmax, observable_template, profile, spinlock, stdalgo,
        sync_queue, union_find,
    };
}

/// The application header unit's `rust_module` (its `mirror.h` bodies are
/// `kicad_math::mirror`).
pub mod app_include_core {
    pub use crate::{inplace_function, leak_at_exit, throttle, typeinfo};
}

/// The UI-class header unit's `rust_module`: `kicad_algo.h`, `multivector.h`, `raii.h` and
/// `utf8.h` (its `json_serializers.h` bodies are `kicad_core_json::json_serializers`).
pub mod ui_include_core {
    pub use crate::{kicad_algo, multivector, raii, ui_header, utf8};
}

/// The port unit of `libs/core`'s sources.
pub const UNIT: &str = "libs.core.application.pure.p001";

/// The unit owning the `libs/core/include/core` header bodies (`OBSERVABLE<T>`,
/// `PROF_TIMER`, `LATENCY_PROBE` inline members, ...).
pub const HEADER_UNIT: &str = "libs.core.include.core.application.pure.p001";

/// The unit owning the application `include/core` header bodies (`INPLACE_FUNCTION`,
/// `LEAK_AT_EXIT`, `mirror.h`, `THROTTLE`, `typeinfo.h`).
pub const APP_INCLUDE_UNIT: &str = "include.core.application.pure.p001";
