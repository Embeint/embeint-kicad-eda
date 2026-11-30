// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/panel_text_variables.h`: `PANEL_TEXT_VARIABLES`, the project text variables panel.
//!
//! The header has no inline body, default argument, enumeration or macro: the class derives
//! from the wxFormBuilder-generated `PANEL_TEXT_VARIABLES_BASE` and every member is defined in
//! `common/dialogs/panel_text_variables.cpp`, owned by [`COMMON_DIALOGS_UI_P011`]. The port
//! keeps the interface, each member deferred.

use crate::{unported, Result, COMMON_DIALOGS_UI_P011};
use kicad_map_helpers::WxString;

/// An opaque `wxWindow*` (the parent window).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParentRef(pub u64);

/// An opaque `PROJECT*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectRef(pub u64);

/// `class PANEL_TEXT_VARIABLES`. Its private members (`m_project`, `m_lastLoaded`,
/// `m_lastCheckedTicker`, `m_errorMsg`, `m_errorRow`, `m_errorCol`, `m_nameValidator`) are set
/// by the out-of-line constructor only.
#[derive(Debug)]
pub struct PanelTextVariables {
    _members: (),
}

impl PanelTextVariables {
    /// `PANEL_TEXT_VARIABLES( wxWindow* aParent, PROJECT* aProject )`.
    pub fn new(_parent: Option<ParentRef>, _project: Option<ProjectRef>) -> Result<Self> {
        // UNPORTED(common.dialogs.application.ui.p011): PANEL_TEXT_VARIABLES::PANEL_TEXT_VARIABLES(wxWindow*, PROJECT*)
        unported(
            "PANEL_TEXT_VARIABLES::PANEL_TEXT_VARIABLES(wxWindow*, PROJECT*)",
            COMMON_DIALOGS_UI_P011,
        )
    }

    /// `bool TransferDataToWindow() override`.
    pub fn transfer_data_to_window(&mut self) -> Result<bool> {
        // UNPORTED(common.dialogs.application.ui.p011): PANEL_TEXT_VARIABLES::TransferDataToWindow()
        unported(
            "PANEL_TEXT_VARIABLES::TransferDataToWindow()",
            COMMON_DIALOGS_UI_P011,
        )
    }

    /// `bool TransferDataFromWindow() override`.
    pub fn transfer_data_from_window(&mut self) -> Result<bool> {
        // UNPORTED(common.dialogs.application.ui.p011): PANEL_TEXT_VARIABLES::TransferDataFromWindow()
        unported(
            "PANEL_TEXT_VARIABLES::TransferDataFromWindow()",
            COMMON_DIALOGS_UI_P011,
        )
    }

    /// `void ImportSettingsFrom( const PROJECT* aOtherProject )`.
    pub fn import_settings_from(&mut self, _other_project: Option<ProjectRef>) -> Result<()> {
        // UNPORTED(common.dialogs.application.ui.p011): PANEL_TEXT_VARIABLES::ImportSettingsFrom(const PROJECT*)
        unported(
            "PANEL_TEXT_VARIABLES::ImportSettingsFrom(const PROJECT*)",
            COMMON_DIALOGS_UI_P011,
        )
    }

    /// `void AppendTextVar( const wxString& aName, const wxString& aValue )` (protected).
    pub fn append_text_var(&mut self, _name: &WxString, _value: &WxString) -> Result<()> {
        // UNPORTED(common.dialogs.application.ui.p011): PANEL_TEXT_VARIABLES::AppendTextVar(const wxString&, const wxString&)
        unported(
            "PANEL_TEXT_VARIABLES::AppendTextVar(const wxString&, const wxString&)",
            COMMON_DIALOGS_UI_P011,
        )
    }

    /// `void checkReload()` (protected).
    pub fn check_reload(&mut self) -> Result<()> {
        // UNPORTED(common.dialogs.application.ui.p011): PANEL_TEXT_VARIABLES::checkReload()
        unported(
            "PANEL_TEXT_VARIABLES::checkReload()",
            COMMON_DIALOGS_UI_P011,
        )
    }

    /// The event handlers `OnUpdateUI`, `OnGridCellChanging`, `OnAddTextVar` and
    /// `OnRemoveTextVar` (protected), and the destructor, named by their C++ symbol.
    pub fn handle_event(&mut self, upstream: PanelEvent) -> Result<()> {
        let symbol = match upstream {
            // UNPORTED(common.dialogs.application.ui.p011): PANEL_TEXT_VARIABLES::OnUpdateUI(wxUpdateUIEvent&)
            PanelEvent::UpdateUi => "PANEL_TEXT_VARIABLES::OnUpdateUI(wxUpdateUIEvent&)",
            // UNPORTED(common.dialogs.application.ui.p011): PANEL_TEXT_VARIABLES::OnGridCellChanging(wxGridEvent&)
            PanelEvent::GridCellChanging => {
                "PANEL_TEXT_VARIABLES::OnGridCellChanging(wxGridEvent&)"
            }
            // UNPORTED(common.dialogs.application.ui.p011): PANEL_TEXT_VARIABLES::OnAddTextVar(wxCommandEvent&)
            PanelEvent::AddTextVar => "PANEL_TEXT_VARIABLES::OnAddTextVar(wxCommandEvent&)",
            // UNPORTED(common.dialogs.application.ui.p011): PANEL_TEXT_VARIABLES::OnRemoveTextVar(wxCommandEvent&)
            PanelEvent::RemoveTextVar => "PANEL_TEXT_VARIABLES::OnRemoveTextVar(wxCommandEvent&)",
            // UNPORTED(common.dialogs.application.ui.p011): PANEL_TEXT_VARIABLES::~PANEL_TEXT_VARIABLES()
            PanelEvent::Destroy => "PANEL_TEXT_VARIABLES::~PANEL_TEXT_VARIABLES()",
        };
        unported(symbol, COMMON_DIALOGS_UI_P011)
    }
}

/// The event handlers (and the destructor) of [`PanelTextVariables::handle_event`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelEvent {
    /// `OnUpdateUI( wxUpdateUIEvent& event )`.
    UpdateUi,
    /// `OnGridCellChanging( wxGridEvent& event )`.
    GridCellChanging,
    /// `OnAddTextVar( wxCommandEvent& event )`.
    AddTextVar,
    /// `OnRemoveTextVar( wxCommandEvent& event )`.
    RemoveTextVar,
    /// `~PANEL_TEXT_VARIABLES()`.
    Destroy,
}
