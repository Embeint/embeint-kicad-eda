// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/notifications_manager.h`: `NOTIFICATION` and `NOTIFICATIONS_MANAGER`.
//!
//! `NOTIFICATION` is an aggregate of five `wxString`s with no initializers, so its implicit
//! default constructor gives five empty strings. Every member of `NOTIFICATIONS_MANAGER` is
//! defined in `common/notifications_manager.cpp`, owned by [`COMMON_UI_P029`]; the header
//! contributes the default argument `aHref = wxEmptyString` of `CreateOrUpdate`, a provided
//! method of [`NotificationsManagerApi`].

use crate::{unported, Result, COMMON_UI_P029};
use kicad_map_helpers::WxString;
use kicad_math::vector2wx::WxPoint;

/// `struct NOTIFICATION`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Notification {
    /// `title`: the title of the notification.
    pub title: WxString,
    /// `description`: the message displayed under the title.
    pub description: WxString,
    /// `href`: the URL, if any, to link to for details.
    pub href: WxString,
    /// `key`: the unique key that finds a notification.
    pub key: WxString,
    /// `date`: the date the notification displays.
    pub date: WxString,
}

/// An opaque `wxWindow*` (a parent window); the port holds no GUI type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowRef(pub u64);

/// An opaque `KISTATUSBAR*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatusBarRef(pub u64);

/// The public interface of `NOTIFICATIONS_MANAGER`, with the header's default argument as a
/// provided method. [`NotificationsManager`] is the production implementation.
pub trait NotificationsManagerApi {
    /// `void CreateOrUpdate( const wxString& aKey, const wxString& aTitle,
    /// const wxString& aDescription, const wxString& aHref )`.
    fn create_or_update(
        &mut self,
        key: &WxString,
        title: &WxString,
        description: &WxString,
        href: &WxString,
    ) -> Result<()>;

    /// `CreateOrUpdate( aKey, aTitle, aDescription )`: the default argument
    /// `aHref = wxEmptyString`.
    fn create_or_update_default_href(
        &mut self,
        key: &WxString,
        title: &WxString,
        description: &WxString,
    ) -> Result<()> {
        let href = WxString::new();
        self.create_or_update(key, title, description, &href)
    }

    /// `void Remove( const wxString& aKey )`.
    fn remove(&mut self, key: &WxString) -> Result<()>;

    /// `void Load()`.
    fn load(&mut self) -> Result<()>;

    /// `void Save()`.
    fn save(&mut self) -> Result<()>;

    /// `void ShowList( wxWindow* aParent, wxPoint aPos )`.
    fn show_list(&mut self, parent: Option<WindowRef>, pos: WxPoint) -> Result<()>;

    /// `void RegisterStatusBar( KISTATUSBAR* aStatusBar )`.
    fn register_status_bar(&mut self, status_bar: Option<StatusBarRef>) -> Result<()>;

    /// `void UnregisterStatusBar( KISTATUSBAR* aStatusBar )`.
    fn unregister_status_bar(&mut self, status_bar: Option<StatusBarRef>) -> Result<()>;
}

/// `class NOTIFICATIONS_MANAGER`. Its members (`m_notifications`, a `std::list<NOTIFICATION>`;
/// `m_shownDialogs`; `m_statusBars`; `m_destFileName`, a `wxFileName`) are only initialised
/// and used by the out-of-line bodies, so the port keeps no state until they are ported.
#[derive(Debug)]
pub struct NotificationsManager {
    _members: (),
}

impl NotificationsManager {
    /// `NOTIFICATIONS_MANAGER()`.
    pub fn new() -> Result<Self> {
        // UNPORTED(common.application.ui.p029): NOTIFICATIONS_MANAGER::NOTIFICATIONS_MANAGER()
        unported(
            "NOTIFICATIONS_MANAGER::NOTIFICATIONS_MANAGER()",
            COMMON_UI_P029,
        )
    }

    /// `void onListWindowDestroyed( wxWindowDestroyEvent& aEvent )` (private).
    #[allow(dead_code)]
    fn on_list_window_destroyed(&mut self) -> Result<()> {
        // UNPORTED(common.application.ui.p029): NOTIFICATIONS_MANAGER::onListWindowDestroyed(wxWindowDestroyEvent&)
        unported(
            "NOTIFICATIONS_MANAGER::onListWindowDestroyed(wxWindowDestroyEvent&)",
            COMMON_UI_P029,
        )
    }
}

impl NotificationsManagerApi for NotificationsManager {
    fn create_or_update(
        &mut self,
        _key: &WxString,
        _title: &WxString,
        _description: &WxString,
        _href: &WxString,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p029): NOTIFICATIONS_MANAGER::CreateOrUpdate(const wxString&, const wxString&, const wxString&, const wxString&)
        unported(
            "NOTIFICATIONS_MANAGER::CreateOrUpdate(const wxString&, const wxString&, const wxString&, const wxString&)",
            COMMON_UI_P029,
        )
    }

    fn remove(&mut self, _key: &WxString) -> Result<()> {
        // UNPORTED(common.application.ui.p029): NOTIFICATIONS_MANAGER::Remove(const wxString&)
        unported(
            "NOTIFICATIONS_MANAGER::Remove(const wxString&)",
            COMMON_UI_P029,
        )
    }

    fn load(&mut self) -> Result<()> {
        // UNPORTED(common.application.ui.p029): NOTIFICATIONS_MANAGER::Load()
        unported("NOTIFICATIONS_MANAGER::Load()", COMMON_UI_P029)
    }

    fn save(&mut self) -> Result<()> {
        // UNPORTED(common.application.ui.p029): NOTIFICATIONS_MANAGER::Save()
        unported("NOTIFICATIONS_MANAGER::Save()", COMMON_UI_P029)
    }

    fn show_list(&mut self, _parent: Option<WindowRef>, _pos: WxPoint) -> Result<()> {
        // UNPORTED(common.application.ui.p029): NOTIFICATIONS_MANAGER::ShowList(wxWindow*, wxPoint)
        unported(
            "NOTIFICATIONS_MANAGER::ShowList(wxWindow*, wxPoint)",
            COMMON_UI_P029,
        )
    }

    fn register_status_bar(&mut self, _status_bar: Option<StatusBarRef>) -> Result<()> {
        // UNPORTED(common.application.ui.p029): NOTIFICATIONS_MANAGER::RegisterStatusBar(KISTATUSBAR*)
        unported(
            "NOTIFICATIONS_MANAGER::RegisterStatusBar(KISTATUSBAR*)",
            COMMON_UI_P029,
        )
    }

    fn unregister_status_bar(&mut self, _status_bar: Option<StatusBarRef>) -> Result<()> {
        // UNPORTED(common.application.ui.p029): NOTIFICATIONS_MANAGER::UnregisterStatusBar(KISTATUSBAR*)
        unported(
            "NOTIFICATIONS_MANAGER::UnregisterStatusBar(KISTATUSBAR*)",
            COMMON_UI_P029,
        )
    }
}
