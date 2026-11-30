// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Unit `common.gal.application.ui.p001`, `common/gal/gal_display_options.cpp`: the
//! `GAL_DISPLAY_OPTIONS` constructor and `NotifyChanged`.
//!
//! The constructor's one call, `DPI_SCALING::GetDefaultScaleFactor()`, is the accepted
//! [`kicad_common::dpi_scaling::get_default_scale_factor`] (unit `common.application.pure.p001`);
//! neither body reads `ADVANCED_CFG`. `NotifyChanged` traces through `wxLogTrace` (whether the
//! message is delivered depends on the process's trace masks and log target, which belong to the
//! toolkit host) and then runs the accepted `UTIL::OBSERVABLE::Notify` template
//! ([`kicad_core::observable_template::notify`]); the host owns the options, the observer
//! objects and their arena, because an observer may change any of them while the loop runs.

use kicad_common::dpi_scaling::get_default_scale_factor;
use kicad_core::observable::{ObservableArena, ObserverId};
use kicad_core::observable_template::{notify, NotifyError, NotifyHost, Observable};

use crate::gal_display_options::{
    CrossHairMode, GalAntialiasingMode, GalDisplayOptions, GalDisplayOptionsObserver, GridSnapping,
    GridStyle,
};

/// `traceGalDispOpts`: the trace mask of `NotifyChanged` (`wxT( "KICAD_GAL_DISPLAY_OPTIONS" )`).
pub const TRACE_GAL_DISP_OPTS: &str = "KICAD_GAL_DISPLAY_OPTIONS";

/// The message `NotifyChanged` traces (`wxS( "Change notification" )`).
pub const CHANGE_NOTIFICATION: &str = "Change notification";

impl GalDisplayOptions {
    /// `GAL_DISPLAY_OPTIONS()`: the observable base's default constructor (a null observer list),
    /// then the member initializers in declaration order.
    pub fn new() -> Self {
        Self {
            observable: Observable::new(),
            antialiasing_mode: GalAntialiasingMode::AA_NONE,
            m_grid_style: GridStyle::DOTS,
            m_grid_snapping: GridSnapping::ALWAYS,
            m_grid_line_width: 1.0,
            m_grid_min_spacing: 10.0,
            m_grid_show_major: true,
            m_axes_enabled: false,
            m_cross_hair_mode: CrossHairMode::SMALL_CROSS,
            m_force_display_cursor: false,
            m_scale_factor: get_default_scale_factor(),
        }
    }

    /// `NotifyChanged()` on the options `host` holds:
    ///
    /// ```text
    /// wxLogTrace( traceGalDispOpts, wxS( "Change notification" ) );
    /// Notify( &GAL_DISPLAY_OPTIONS_OBSERVER::OnGalDisplayOptionsChanged, *this );
    /// ```
    ///
    /// Every observer receives the notifying object itself (`*this` is forwarded by reference).
    ///
    /// # Errors
    /// [`NotifyChangedError::Trace`] when the trace call fails (nothing was notified), and
    /// [`NotifyChangedError::Notify`] with what the accepted `Notify` reports (an observer's
    /// exception after `leave_iteration()`, or a refused undefined continuation).
    pub fn notify_changed<H: NotifyChangedHost + ?Sized>(
        host: &mut H,
    ) -> Result<(), NotifyChangedError<H::Error>> {
        host.wx_log_trace(TRACE_GAL_DISP_OPTS, CHANGE_NOTIFICATION)
            .map_err(NotifyChangedError::Trace)?;

        notify::<dyn GalDisplayOptionsObserver, _>(&mut NotifyAdapter(host))
            .map_err(NotifyChangedError::Notify)
    }
}

impl Default for GalDisplayOptions {
    /// The reference's only constructor, [`GalDisplayOptions::new`].
    fn default() -> Self {
        Self::new()
    }
}

/// What `NotifyChanged` needs from its process: the trace call, the notifying options with
/// their observer arena, and the observer call.
pub trait NotifyChangedHost {
    /// What a host call can fail with (the reference's exception).
    type Error;

    /// `wxLogTrace( aMask, aMessage )`. Whether a record reaches the log target depends on
    /// `wxLog::IsAllowedTraceMask( aMask )` and the active target, both the host's.
    ///
    /// # Errors
    /// The host's failure.
    fn wx_log_trace(&mut self, mask: &str, message: &str) -> Result<(), Self::Error>;

    /// The arena and the notifying options (`this`); `None` once an observer has destroyed
    /// them. The host must not hand back a different object.
    fn parts(&mut self) -> (&mut ObservableArena, Option<&mut GalDisplayOptions>);

    /// `observer->OnGalDisplayOptionsChanged( *this )` for the observer `observer`, with the
    /// options [`NotifyChangedHost::parts`] returns.
    ///
    /// # Errors
    /// An error is an exception thrown by the observer.
    fn on_gal_display_options_changed(&mut self, observer: ObserverId) -> Result<(), Self::Error>;
}

/// Why `NotifyChanged` stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotifyChangedError<E> {
    /// `wxLogTrace` failed; `Notify` did not run.
    Trace(E),
    /// What `Notify` reported.
    Notify(NotifyError<E>),
}

/// The accepted `Notify` template's host over a [`NotifyChangedHost`]: the observable base of
/// the host's options, and the observer member call.
struct NotifyAdapter<'a, H: ?Sized>(&'a mut H);

impl<H: NotifyChangedHost + ?Sized> NotifyHost<dyn GalDisplayOptionsObserver>
    for NotifyAdapter<'_, H>
{
    type Error = H::Error;

    fn parts(
        &mut self,
    ) -> (
        &mut ObservableArena,
        Option<&mut Observable<dyn GalDisplayOptionsObserver>>,
    ) {
        let (arena, options) = self.0.parts();
        (arena, options.map(|options| &mut options.observable))
    }

    fn call(&mut self, observer: ObserverId) -> Result<(), Self::Error> {
        self.0.on_gal_display_options_changed(observer)
    }
}
