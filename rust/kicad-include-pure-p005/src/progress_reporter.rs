// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/progress_reporter.h`: `PROGRESS_REPORTER`, the abstract progress reporter interface.
//!
//! The class is abstract; its inline bodies are the empty default constructor, the empty virtual
//! destructor and the empty `SetIndeterminate`, a provided method of [`ProgressReporter`]. The
//! copy constructor is deleted, so an implementation is not `Clone` through this trait. The
//! header's default argument `aWait = false` of `KeepRefreshing` is
//! [`ProgressReporter::keep_refreshing_default`]. The pure virtual members return a `Result` so
//! an implementation in an unported unit can defer.

use crate::Result;
use kicad_map_helpers::WxString;

/// `class PROGRESS_REPORTER`.
pub trait ProgressReporter {
    /// `virtual void SetNumPhases( int aNumPhases ) = 0`.
    fn set_num_phases(&mut self, num_phases: i32) -> Result<()>;
    /// `virtual void AddPhases( int aNumPhases ) = 0`.
    fn add_phases(&mut self, num_phases: i32) -> Result<()>;
    /// `virtual void BeginPhase( int aPhase ) = 0`.
    fn begin_phase(&mut self, phase: i32) -> Result<()>;
    /// `virtual void AdvancePhase() = 0`.
    fn advance_phase(&mut self) -> Result<()>;
    /// `virtual void AdvancePhase( const wxString& aMessage ) = 0`.
    fn advance_phase_message(&mut self, message: &WxString) -> Result<()>;
    /// `virtual void Report( const wxString& aMessage ) = 0`.
    fn report(&mut self, message: &WxString) -> Result<()>;
    /// `virtual void SetIndeterminate( bool aIndeterminate ) {}`: the base body does nothing.
    fn set_indeterminate(&mut self, _indeterminate: bool) -> Result<()> {
        Ok(())
    }
    /// `virtual void SetCurrentProgress( double aProgress ) = 0`.
    fn set_current_progress(&mut self, progress: f64) -> Result<()>;
    /// `virtual void SetMaxProgress( int aMaxProgress ) = 0`.
    fn set_max_progress(&mut self, max_progress: i32) -> Result<()>;
    /// `virtual void AdvanceProgress() = 0`.
    fn advance_progress(&mut self) -> Result<()>;
    /// `virtual bool KeepRefreshing( bool aWait ) = 0`.
    fn keep_refreshing(&mut self, wait: bool) -> Result<bool>;
    /// `KeepRefreshing()`: the default argument `aWait = false`.
    fn keep_refreshing_default(&mut self) -> Result<bool> {
        self.keep_refreshing(false)
    }
    /// `virtual void SetTitle( const wxString& aTitle ) = 0`.
    fn set_title(&mut self, title: &WxString) -> Result<()>;
    /// `virtual bool IsCancelled() const = 0`.
    fn is_cancelled(&self) -> Result<bool>;
}
