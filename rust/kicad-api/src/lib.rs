// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
#![no_std]
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]

//! Portable port of KiCad's IPC API headers (`include/api`), unit
//! `include.api.application.pure.p001`.
//!
//! The unit was extracted from fork source `3cd2c9afc6d2749b7d3a79fd1deaa86ac51cb3a7`, whose
//! `include/api` adds Embeint's `api_operation_log.h` and `API_TASK_SCHEDULER::TaskActivity` to
//! the upstream pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`. Every other header is
//! byte-identical at both revisions. The own-library oracle builds the upstream pin, so only the
//! upstream bodies are compared with it (`port/findings/include-api-pure-p001-port.md`).
//!
//! Owned here:
//!
//! - [`plugin_action_scope::PluginActionScope`] (`PLUGIN_ACTION_SCOPE`);
//! - [`api_enums`]: the `FromProtoEnum` / `ToProtoEnum` primary templates, as traits;
//! - [`serializable::Serializable`] (`SERIALIZABLE`, whose defaulted virtual destructor is the
//!   implementor's `Drop`);
//! - [`api_task_scheduler`]: `API_TASK` as [`api_task_scheduler::ApiTask`], `MAX_FINISHED_TASKS`,
//!   and the `API_TASK_SCHEDULER` and `TASK_ENTRY` layouts;
//! - [`api_operation_log`]: `CAPACITY`, `MAX_ID_LENGTH`, the defaulted constructor and the inline
//!   `Contains`;
//! - [`api_utils`] and [`cross_probe_client`]: declarations only, with their default arguments.
//!
//! Every out-of-line member returns [`ApiError::Unported`] naming the unit that owns its
//! definition. The crate does no I/O and keeps no global state: the C++ singletons
//! (`Instance()`, the static peer map) are objects the host owns.

extern crate alloc;

pub mod api_enums;
pub mod api_operation_log;
pub mod api_task_scheduler;
pub mod api_utils;
pub mod cross_probe_client;
pub mod plugin_action_scope;
pub mod serializable;

/// The unit this crate ports.
pub const UNIT: &str = "include.api.application.pure.p001";

/// The unit owning `common/api/api_operation_log.cpp` (`API_OPERATION_LOG::Instance`,
/// `CheckId`, `Record`, `Resolve`, `Find`, `Clear`).
pub const API_OPERATION_LOG_CPP_UNIT: &str = "common.api.application.pure.p001";

/// The unit owning `common/api/api_task_scheduler.cpp` (every `API_TASK_SCHEDULER` member).
pub const API_TASK_SCHEDULER_CPP_UNIT: &str = "common.api.application.ui.p004";

/// The unit owning `common/api/api_utils.cpp`, `common/api/cross_probe_client.cpp` and
/// `common/api/serializable.cpp`.
pub const API_COMMON_CPP_UNIT: &str = "common.api.application.ui.p005";

/// The unit record's `rust_module`.
pub mod include_api {
    pub use crate::{
        api_enums, api_operation_log, api_task_scheduler, api_utils, cross_probe_client,
        plugin_action_scope, serializable,
    };
}

/// Why an API operation did not produce the reference result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApiError {
    /// The body is out-of-line in a unit whose port is not available yet.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

impl core::fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unported { upstream, unit } => {
                write!(formatter, "{upstream} is unported ({unit})")
            }
        }
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
