// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2020 Ian McInerney <ian.s.mcinerney at ieee dot org>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/logging.h`: [`WxLogTraceOnly`] (`class WX_LOG_TRACE_ONLY`), a logger that drops
//! every message except those `wxLogTrace` generates.
//!
//! Its base class `wxLogInterposerTemp` is wxWidgets 3.2 library code with process-wide effects
//! (its constructor makes the new object the active log target): its constructor and the
//! `wxLogInterposerTemp::DoLogRecord` the override forwards to are calls of the typed host
//! [`LogHost`], made with the reference arguments.

use kicad_map_helpers::wx_string::WxString;

use crate::Result;

/// `typedef unsigned long wxLogLevel` (64 bits on the reference's LP64 Linux).
pub type WxLogLevel = u64;

/// `wxLOG_Trace`, the level `wxLogTrace` delivers its messages at.
pub const WX_LOG_TRACE: WxLogLevel = 7;

/// A `WX_LOG_TRACE_ONLY` object as the host knows it (its address).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogTargetHandle(pub u64);

/// The `const wxLogRecordInfo&` a record carries: a host object, passed on unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LogRecordInfoHandle(pub u64);

/// The wxWidgets calls `WX_LOG_TRACE_ONLY` makes into its base class.
pub trait LogHost {
    /// `wxLogInterposerTemp::wxLogInterposerTemp()` for a new object, whose handle it returns.
    fn log_interposer_temp_construct(&mut self) -> Result<LogTargetHandle>;

    /// `wxLogInterposerTemp::DoLogRecord( aLevel, aMsg, aInfo )` (the inherited
    /// `wxLogChain::DoLogRecord`) on `this`.
    fn log_interposer_temp_do_log_record(
        &mut self,
        this: LogTargetHandle,
        level: WxLogLevel,
        msg: &WxString,
        info: LogRecordInfoHandle,
    ) -> Result<()>;
}

/// `class WX_LOG_TRACE_ONLY : public wxLogInterposerTemp`.
#[derive(Debug, PartialEq, Eq)]
pub struct WxLogTraceOnly {
    this: LogTargetHandle,
}

impl WxLogTraceOnly {
    /// `WX_LOG_TRACE_ONLY() : wxLogInterposerTemp() {}`.
    pub fn new<H: LogHost + ?Sized>(host: &mut H) -> Result<Self> {
        let this = host.log_interposer_temp_construct()?;
        Ok(Self { this })
    }

    /// The object's handle.
    pub fn handle(&self) -> LogTargetHandle {
        self.this
    }

    /// `void DoLogRecord( wxLogLevel aLevel, const wxString& aMsg,
    /// const wxLogRecordInfo& aInfo ) override`: forward the record to the base class only if
    /// it is a trace message.
    pub fn do_log_record<H: LogHost + ?Sized>(
        &self,
        host: &mut H,
        level: WxLogLevel,
        msg: &WxString,
        info: LogRecordInfoHandle,
    ) -> Result<()> {
        // Only forward the message if it is a trace message
        if level == WX_LOG_TRACE {
            host.log_interposer_temp_do_log_record(self.this, level, msg, info)?;
        }
        Ok(())
    }
}
