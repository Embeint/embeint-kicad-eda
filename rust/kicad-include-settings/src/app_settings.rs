// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2020 Jon Evans <jon@craftyjon.com>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/settings/app_settings.h`: the per-application settings base
//! [`AppSettingsBase`] (`class APP_SETTINGS_BASE`), its nested structs, and the window, cursor,
//! cross-probing and table structs every frame uses.
//!
//! Most structs have no default member initializers: a default-initialised object has
//! indeterminate members, and the owning settings class's parameter registration
//! (`app_settings.cpp`, [`APP_SETTINGS_CPP_UNIT`]) gives them their defaults. `value_init()`
//! is value initialisation (`T{}`): every scalar zero, every container empty, and a member with
//! a default member initializer ([`WindowState`]) its initializer.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use kicad_gal::gal_display_options::CrossHairMode;
use kicad_map_helpers::wx_string::WxString;

use crate::foreign::{ArcDrawModeValue, ForeignSlot, GridSettingsSlot};
use crate::json_settings::{JsonSettings, WxConfigHandle};
use crate::json_settings_internals::NlohmannJson;
use crate::{int_enum, std_string, unported, Result, StdString, APP_SETTINGS_CPP_UNIT};

/// `struct CROSS_PROBING_SETTINGS`: cross-probing behaviour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrossProbingSettings {
    /// `on_selection`: synchronize the selection for multiple items too.
    pub on_selection: bool,
    /// `center_on_items`: automatically pan to cross-probed items.
    pub center_on_items: bool,
    /// `zoom_to_fit`: zoom to fit items (ignored if center_on_items is off).
    pub zoom_to_fit: bool,
    /// `auto_highlight`: automatically turn on highlight mode in the target frame.
    pub auto_highlight: bool,
    /// `flash_selection`: flash newly cross-probed selection.
    pub flash_selection: bool,
}

impl CrossProbingSettings {
    /// `CROSS_PROBING_SETTINGS{}`.
    pub const fn value_init() -> Self {
        Self {
            on_selection: false,
            center_on_items: false,
            zoom_to_fit: false,
            auto_highlight: false,
            flash_selection: false,
        }
    }
}

/// `struct CURSOR_SETTINGS`: common cursor settings, available to every frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CursorSettings {
    /// `always_show_cursor`.
    pub always_show_cursor: bool,
    /// `cross_hair_mode`.
    pub cross_hair_mode: CrossHairMode,
}

impl CursorSettings {
    /// `CURSOR_SETTINGS{}`.
    pub const fn value_init() -> Self {
        Self {
            always_show_cursor: false,
            cross_hair_mode: CrossHairMode::new(0),
        }
    }
}

int_enum! {
    /// `enum class ARC_EDIT_MODE`: settings for arc editing (pcbnew and the footprint editor).
    ArcEditMode {
        /// Endpoints adjust angle and radius; the midpoint adjusts the radius; the centre moves
        /// the arc.
        KEEP_CENTER_ADJUST_ANGLE_RADIUS = 0,
        /// Editing an endpoint keeps the other end; the midpoint and centre keep both endpoints.
        KEEP_ENDPOINTS_OR_START_DIRECTION = 1,
        /// Endpoints adjust only the angle; the midpoint adjusts only the radius; the centre
        /// moves the arc.
        KEEP_CENTER_ENDS_ADJUST_ANGLE = 2,
    }
}

/// `struct WINDOW_STATE`: window positioning and state, initialised to invalid values so a
/// failed restoration does not parse uninitialised memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowState {
    /// `bool maximized = true`.
    pub maximized: bool,
    /// `int size_x = 0`.
    pub size_x: i32,
    /// `int size_y = 0`.
    pub size_y: i32,
    /// `int pos_x = 0`.
    pub pos_x: i32,
    /// `int pos_y = 0`.
    pub pos_y: i32,
    /// `unsigned int display = UINT_MAX`.
    pub display: u32,
}

impl Default for WindowState {
    /// Default (and value) initialisation: every default member initializer.
    fn default() -> Self {
        Self {
            maximized: true,
            size_x: 0,
            size_y: 0,
            pos_x: 0,
            pos_y: 0,
            display: u32::MAX,
        }
    }
}

/// `struct WINDOW_SETTINGS`: the settings saved and loaded for each window or frame.
#[derive(Debug)]
pub struct WindowSettings<J> {
    /// `state`.
    pub state: WindowState,
    /// `mru_path`.
    pub mru_path: WxString,
    /// `perspective`.
    pub perspective: WxString,
    /// `aui_state`.
    pub aui_state: J,
    /// `zoom_factors`.
    pub zoom_factors: Vec<f64>,
    /// `cursor`.
    pub cursor: CursorSettings,
    /// `grid` (`GRID_SETTINGS`).
    pub grid: GridSettingsSlot,
}

impl<J: NlohmannJson> WindowSettings<J> {
    /// `WINDOW_SETTINGS{}`: the members in declaration order; `GRID_SETTINGS`'s initialisation
    /// belongs to its unit.
    pub fn value_init() -> Result<Self> {
        let state = WindowState::default();
        let mru_path = WxString::new();
        let perspective = WxString::new();
        let aui_state = J::null();
        let zoom_factors = Vec::new();
        let cursor = CursorSettings::value_init();
        let grid = GridSettingsSlot::value_init()?;
        Ok(Self {
            state,
            mru_path,
            perspective,
            aui_state,
            zoom_factors,
            cursor,
            grid,
        })
    }
}

/// `struct FIELDS_TABLE_SETTINGS`: dialog settings for the library table editors.
#[derive(Debug, PartialEq, Eq)]
pub struct FieldsTableSettings {
    /// `std::map<std::string, int> field_widths`.
    pub field_widths: BTreeMap<StdString, i32>,
    /// `selection_mode`.
    pub selection_mode: i32,
    /// `sash_pos`.
    pub sash_pos: i32,
    /// `sidebar_collapsed`.
    pub sidebar_collapsed: bool,
    /// `variant_sash_pos`.
    pub variant_sash_pos: i32,
}

impl FieldsTableSettings {
    /// `FIELDS_TABLE_SETTINGS{}`.
    pub const fn value_init() -> Self {
        Self {
            field_widths: BTreeMap::new(),
            selection_mode: 0,
            sash_pos: 0,
            sidebar_collapsed: false,
            variant_sash_pos: 0,
        }
    }
}

/// `struct APP_SETTINGS_BASE::FIND_REPLACE`.
#[derive(Debug, PartialEq, Eq)]
pub struct FindReplace {
    /// `find_string`.
    pub find_string: WxString,
    /// `find_history`.
    pub find_history: Vec<WxString>,
    /// `replace_string`.
    pub replace_string: WxString,
    /// `replace_history`.
    pub replace_history: Vec<WxString>,
    /// `search_and_replace`.
    pub search_and_replace: bool,
    /// `match_case`.
    pub match_case: bool,
    /// `match_mode`.
    pub match_mode: i32,
}

impl FindReplace {
    /// `FIND_REPLACE{}`.
    pub const fn value_init() -> Self {
        Self {
            find_string: WxString::new(),
            find_history: Vec::new(),
            replace_string: WxString::new(),
            replace_history: Vec::new(),
            search_and_replace: false,
            match_case: false,
            match_mode: 0,
        }
    }
}

int_enum! {
    /// `enum class APP_SETTINGS_BASE::SEARCH_PANE::SELECTION_ZOOM`.
    SelectionZoom {
        /// `NONE`.
        NONE = 0,
        /// `PAN`.
        PAN = 1,
        /// `ZOOM`.
        ZOOM = 2,
    }
}

/// `struct APP_SETTINGS_BASE::SEARCH_PANE`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchPane {
    /// `selection_zoom`.
    pub selection_zoom: SelectionZoom,
    /// `search_hidden_fields`.
    pub search_hidden_fields: bool,
    /// `search_metadata`.
    pub search_metadata: bool,
}

impl SearchPane {
    /// `SEARCH_PANE{}`.
    pub const fn value_init() -> Self {
        Self {
            selection_zoom: SelectionZoom::value_init(),
            search_hidden_fields: false,
            search_metadata: false,
        }
    }
}

/// `struct APP_SETTINGS_BASE::GRAPHICS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AppGraphics {
    /// `highlight_factor`: how much to brighten highlighted objects by.
    pub highlight_factor: f32,
    /// `select_factor`: how much to brighten selected objects by.
    pub select_factor: f32,
}

impl AppGraphics {
    /// `GRAPHICS{}`.
    pub const fn value_init() -> Self {
        Self {
            highlight_factor: 0.0,
            select_factor: 0.0,
        }
    }
}

/// `struct APP_SETTINGS_BASE::COLOR_PICKER`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColorPicker {
    /// `default_tab`.
    pub default_tab: i32,
}

impl ColorPicker {
    /// `COLOR_PICKER{}`.
    pub const fn value_init() -> Self {
        Self { default_tab: 0 }
    }
}

/// `struct APP_SETTINGS_BASE::LIB_TREE`.
#[derive(Debug, PartialEq, Eq)]
pub struct LibTree {
    /// `columns`: ordered list of visible columns in the tree.
    pub columns: Vec<WxString>,
    /// `std::map<wxString, int> column_widths`: column widths, keyed by header name.
    pub column_widths: BTreeMap<WxString, i32>,
    /// `open_libs`: libraries the user has open in the tree.
    pub open_libs: Vec<WxString>,
}

impl LibTree {
    /// `LIB_TREE{}`.
    pub const fn value_init() -> Self {
        Self {
            columns: Vec::new(),
            column_widths: BTreeMap::new(),
            open_libs: Vec::new(),
        }
    }
}

/// `struct APP_SETTINGS_BASE::PANEL_DESIGN_BLOCK_CHOOSER`.
#[derive(Debug, PartialEq, Eq)]
pub struct PanelDesignBlockChooser {
    /// `sash_pos_h`.
    pub sash_pos_h: i32,
    /// `sash_pos_v`.
    pub sash_pos_v: i32,
    /// `width`.
    pub width: i32,
    /// `height`.
    pub height: i32,
    /// `sort_mode`.
    pub sort_mode: i32,
    /// `repeated_placement`.
    pub repeated_placement: bool,
    /// `place_as_sheet`.
    pub place_as_sheet: bool,
    /// `place_as_group`.
    pub place_as_group: bool,
    /// `keep_annotations`.
    pub keep_annotations: bool,
    /// `tree`: tree columns and widths.
    pub tree: LibTree,
}

impl PanelDesignBlockChooser {
    /// `PANEL_DESIGN_BLOCK_CHOOSER{}`.
    pub const fn value_init() -> Self {
        Self {
            sash_pos_h: 0,
            sash_pos_v: 0,
            width: 0,
            height: 0,
            sort_mode: 0,
            repeated_placement: false,
            place_as_sheet: false,
            place_as_group: false,
            keep_annotations: false,
            tree: LibTree::value_init(),
        }
    }
}

/// `struct APP_SETTINGS_BASE::PRINTING`.
#[derive(Debug, PartialEq)]
pub struct Printing {
    /// `background`: whether or not to print background color.
    pub background: bool,
    /// `monochrome`: whether or not to print in monochrome.
    pub monochrome: bool,
    /// `scale`: printout scale.
    pub scale: f64,
    /// `use_theme`: if false, display color theme will be used.
    pub use_theme: bool,
    /// `color_theme`: color theme to use for printing.
    pub color_theme: WxString,
    /// `title_block`: whether or not to print title block.
    pub title_block: bool,
    /// `layers`: list of enabled layers for printing.
    pub layers: Vec<i32>,
    /// `mirror`: print mirrored.
    pub mirror: bool,
    /// `drill_marks`: drill marks type (0=none, 1=small, 2=real).
    pub drill_marks: i32,
    /// `pagination`: 0=all layers on one page, 1=one page per layer.
    pub pagination: i32,
    /// `edge_cuts_on_all_pages`: print board edges on all pages.
    pub edge_cuts_on_all_pages: bool,
    /// `as_item_checkboxes`: honor checkboxes in appearance manager.
    pub as_item_checkboxes: bool,
}

impl Printing {
    /// `PRINTING{}`.
    pub const fn value_init() -> Self {
        Self {
            background: false,
            monochrome: false,
            scale: 0.0,
            use_theme: false,
            color_theme: WxString::new(),
            title_block: false,
            layers: Vec::new(),
            mirror: false,
            drill_marks: 0,
            pagination: 0,
            edge_cuts_on_all_pages: false,
            as_item_checkboxes: false,
        }
    }
}

/// `struct APP_SETTINGS_BASE::SYSTEM`.
#[derive(Debug, PartialEq, Eq)]
pub struct AppSystem {
    /// `first_run_shown`.
    pub first_run_shown: bool,
    /// `max_undo_items`.
    pub max_undo_items: i32,
    /// `file_history`.
    pub file_history: Vec<WxString>,
    /// `units`.
    pub units: i32,
    /// `last_metric_units`.
    pub last_metric_units: i32,
    /// `last_imperial_units`.
    pub last_imperial_units: i32,
    /// `show_import_issues`: "show import issues" when importing non-KiCad designs.
    pub show_import_issues: bool,
}

impl AppSystem {
    /// `SYSTEM{}`.
    pub const fn value_init() -> Self {
        Self {
            first_run_shown: false,
            max_undo_items: 0,
            file_history: Vec::new(),
            units: 0,
            last_metric_units: 0,
            last_imperial_units: 0,
            show_import_issues: false,
        }
    }
}

/// `struct APP_SETTINGS_BASE::PLUGINS`.
#[derive(Debug, PartialEq, Eq)]
pub struct Plugins {
    /// `actions`: plugin actions mapped to whether they are shown in the toolbar.
    pub actions: Vec<(WxString, bool)>,
}

impl Plugins {
    /// `PLUGINS{}`.
    pub const fn value_init() -> Self {
        Self {
            actions: Vec::new(),
        }
    }
}

/// The default `aDefaultWidth` and `aDefaultHeight` of `addParamsForWindow`: `0`.
pub const DEFAULT_WINDOW_SIZE: i32 = 0;

/// `class APP_SETTINGS_BASE : public JSON_SETTINGS`.
#[derive(Debug)]
pub struct AppSettingsBase<J> {
    /// The `JSON_SETTINGS` base.
    pub base: JsonSettings<J>,
    /// `m_CrossProbing`.
    pub cross_probing: CrossProbingSettings,
    /// `m_FindReplace`.
    pub find_replace: FindReplace,
    /// `m_DesignBlockChooserPanel`.
    pub design_block_chooser_panel: PanelDesignBlockChooser,
    /// `m_Graphics`.
    pub graphics: AppGraphics,
    /// `m_ColorPicker`.
    pub color_picker: ColorPicker,
    /// `m_LibTree`.
    pub lib_tree: LibTree,
    /// `m_Printing`.
    pub printing: Printing,
    /// `m_SearchPane`.
    pub search_pane: SearchPane,
    /// `m_System`.
    pub system: AppSystem,
    /// `m_Plugins`.
    pub plugins: Plugins,
    /// `m_Window`.
    pub window: WindowSettings<J>,
    /// `m_ColorTheme`: active color theme name.
    pub color_theme: WxString,
    /// `m_CustomToolbars`: use custom toolbars.
    pub custom_toolbars: bool,
    /// `m_ArcDrawMode`: construction sequence last used by the arc drawing tool.
    pub arc_draw_mode: ArcDrawModeValue,
    /// `m_appSettingsSchemaVersion`: local schema version for common app settings.
    pub app_settings_schema_version: i32,
}

/// `virtual std::string getLegacyFrameName() const` (protected): the prefix of the frame's
/// window settings in the legacy wxConfig file, overridden by each application's settings.
pub trait LegacyFrameName {
    /// Calls the most derived override.
    fn get_legacy_frame_name(&self) -> Result<StdString>;
}

impl<J: NlohmannJson> LegacyFrameName for AppSettingsBase<J> {
    /// `{ return std::string(); }`.
    fn get_legacy_frame_name(&self) -> Result<StdString> {
        std_string(b"")
    }
}

impl<J: NlohmannJson> AppSettingsBase<J> {
    /// `APP_SETTINGS_BASE( const std::string& aFilename, int aSchemaVersion )`.
    pub fn new(_filename: &[u8], _schema_version: i32) -> Result<Self> {
        // UNPORTED(common.settings.application.ui.p001): APP_SETTINGS_BASE::APP_SETTINGS_BASE
        unported(
            "APP_SETTINGS_BASE::APP_SETTINGS_BASE",
            APP_SETTINGS_CPP_UNIT,
        )
    }

    /// `virtual ~APP_SETTINGS_BASE() {}`: the empty body, the members, then `~JSON_SETTINGS()`.
    pub fn destroy(self) -> Result<()> {
        let Self { base, .. } = self;
        base.destroy()
    }

    /// `virtual bool MigrateFromLegacy( wxConfigBase* aCfg ) override`.
    pub fn migrate_from_legacy(&mut self, _config: Option<WxConfigHandle>) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p001): APP_SETTINGS_BASE::MigrateFromLegacy
        unported(
            "APP_SETTINGS_BASE::MigrateFromLegacy",
            APP_SETTINGS_CPP_UNIT,
        )
    }

    /// `const std::vector<GRID> DefaultGridSizeList() const`.
    pub fn default_grid_size_list(&self) -> Result<Vec<GridSettingsSlot>> {
        // UNPORTED(common.settings.application.ui.p001): APP_SETTINGS_BASE::DefaultGridSizeList
        unported(
            "APP_SETTINGS_BASE::DefaultGridSizeList",
            APP_SETTINGS_CPP_UNIT,
        )
    }

    /// `const std::vector<double> DefaultZoomList() const`.
    pub fn default_zoom_list(&self) -> Result<Vec<f64>> {
        // UNPORTED(common.settings.application.ui.p001): APP_SETTINGS_BASE::DefaultZoomList
        unported("APP_SETTINGS_BASE::DefaultZoomList", APP_SETTINGS_CPP_UNIT)
    }

    /// `void migrateFindReplace( wxConfigBase* aCfg )` (protected).
    pub fn migrate_find_replace(&mut self, _config: Option<WxConfigHandle>) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p001): APP_SETTINGS_BASE::migrateFindReplace
        unported(
            "APP_SETTINGS_BASE::migrateFindReplace",
            APP_SETTINGS_CPP_UNIT,
        )
    }

    /// `bool migrateWindowConfig( wxConfigBase* aCfg, const std::string& aFrameName,
    /// const std::string& aJsonPath )` (protected).
    pub fn migrate_window_config(
        &mut self,
        _config: Option<WxConfigHandle>,
        _frame_name: &[u8],
        _json_path: &[u8],
    ) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p001): APP_SETTINGS_BASE::migrateWindowConfig
        unported(
            "APP_SETTINGS_BASE::migrateWindowConfig",
            APP_SETTINGS_CPP_UNIT,
        )
    }

    /// `void addParamsForWindow( WINDOW_SETTINGS* aWindow, const std::string& aJsonPath,
    /// int aDefaultWidth = 0, int aDefaultHeight = 0 )` (protected; [`DEFAULT_WINDOW_SIZE`]).
    pub fn add_params_for_window(
        &mut self,
        _json_path: &[u8],
        _default_width: i32,
        _default_height: i32,
    ) -> Result<()> {
        // UNPORTED(common.settings.application.ui.p001): APP_SETTINGS_BASE::addParamsForWindow
        unported(
            "APP_SETTINGS_BASE::addParamsForWindow",
            APP_SETTINGS_CPP_UNIT,
        )
    }

    /// `bool migrateLibTreeWidth()` (protected).
    pub fn migrate_lib_tree_width(&mut self) -> Result<bool> {
        // UNPORTED(common.settings.application.ui.p001): APP_SETTINGS_BASE::migrateLibTreeWidth
        unported(
            "APP_SETTINGS_BASE::migrateLibTreeWidth",
            APP_SETTINGS_CPP_UNIT,
        )
    }
}
