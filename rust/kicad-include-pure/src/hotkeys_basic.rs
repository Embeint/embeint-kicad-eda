// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/hotkeys_basic.h`: the hotkey file names, the pseudo key codes,
//! `HOTKEY_ACTION_TYPE` and the hotkey functions, which are defined in
//! `common/hotkeys_basic.cpp` ([`HASH_HOTKEYS_INCREMENT_UNIT`]).
//!
//! The functions are the required methods of [`HotkeysApi`]; the header's default arguments
//! are its provided methods. The production implementation [`Hotkeys`] defers every function.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use kicad_map_helpers::wx_string::WxString;

use crate::i18n_utility::hki;
use crate::{unported, unscoped_enum, Result, HASH_HOTKEYS_INCREMENT_UNIT};

/// `EESCHEMA_HOTKEY_NAME`: `wxT( "Eeschema" )`.
pub const EESCHEMA_HOTKEY_NAME: &str = hki("Eeschema");
/// `PCBNEW_HOTKEY_NAME`: `wxT( "PcbNew" )`.
pub const PCBNEW_HOTKEY_NAME: &str = hki("PcbNew");

/// `PSEUDO_WXK_CLICK` (outside the ASCII and WXK ranges).
pub const PSEUDO_WXK_CLICK: i32 = 400;
/// `PSEUDO_WXK_DBLCLICK`.
pub const PSEUDO_WXK_DBLCLICK: i32 = 401;
/// `PSEUDO_WXK_WHEEL`.
pub const PSEUDO_WXK_WHEEL: i32 = 402;

unscoped_enum! {
    /// `enum HOTKEY_ACTION_TYPE`: unscoped, no fixed underlying type, values 0..=1.
    HotkeyActionType(0, 1) {
        IS_HOTKEY = 0,
        IS_COMMENT = 1,
    }
}

/// `AddHotkeyName`'s default `aStyle`.
pub const ADD_HOTKEY_NAME_DEFAULT_STYLE: HotkeyActionType = HotkeyActionType::IS_HOTKEY;

/// A `TOOL_ACTION*` (the action is the caller's; only its identity is passed on).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ToolActionId(pub u64);

/// An `EDA_BASE_FRAME*` (`None` is the null pointer).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FrameId(pub u64);

/// `std::map<std::string, std::pair<int, int>>`: keyed by the `std::string` bytes.
pub type HotkeyPairMap = BTreeMap<Vec<u8>, (i32, i32)>;

/// `std::map<std::string, int>`.
pub type LegacyHotkeyMap = BTreeMap<Vec<u8>, i32>;

/// The functions `hotkeys_basic.h` declares (defined in `common/hotkeys_basic.cpp`), with the
/// header's default arguments as provided methods.
pub trait HotkeysApi {
    /// `int KeyCodeFromKeyName( const wxString& keyname )`.
    fn key_code_from_key_name(&mut self, keyname: &WxString) -> Result<i32>;
    /// `wxString KeyNameFromKeyCode( int aKeycode, bool* aIsFound )` (`None` is the null
    /// pointer).
    fn key_name_from_key_code(
        &mut self,
        keycode: i32,
        is_found: Option<&mut bool>,
    ) -> Result<WxString>;
    /// `wxString AddHotkeyName( const wxString& aText, int aHotKey,
    /// HOTKEY_ACTION_TYPE aStyle )`.
    fn add_hotkey_name(
        &mut self,
        text: &WxString,
        hot_key: i32,
        style: HotkeyActionType,
    ) -> Result<WxString>;
    /// `void DisplayHotkeyList( EDA_BASE_FRAME* aFrame )`.
    fn display_hotkey_list(&mut self, frame: Option<FrameId>) -> Result<()>;
    /// `void ReadHotKeyConfig( const wxString& aFileName,
    /// std::map<std::string, std::pair<int, int>>& aHotKeys )`.
    fn read_hot_key_config(
        &mut self,
        file_name: &WxString,
        hot_keys: &mut HotkeyPairMap,
    ) -> Result<()>;
    /// `void ReadHotKeyConfigIntoActions( const wxString& aFileName,
    /// std::vector<TOOL_ACTION*>& aActions )`.
    fn read_hot_key_config_into_actions(
        &mut self,
        file_name: &WxString,
        actions: &mut Vec<ToolActionId>,
    ) -> Result<()>;
    /// `int WriteHotKeyConfig( const std::vector<TOOL_ACTION*>& aActions )`.
    fn write_hot_key_config(&mut self, actions: &[ToolActionId]) -> Result<i32>;
    /// `int ReadLegacyHotkeyConfigFile( const wxString& aFilename,
    /// std::map<std::string, int>& aMap )`.
    fn read_legacy_hotkey_config_file(
        &mut self,
        filename: &WxString,
        map: &mut LegacyHotkeyMap,
    ) -> Result<i32>;
    /// `int ReadLegacyHotkeyConfig( const wxString& aAppname,
    /// std::map<std::string, int>& aMap )`.
    fn read_legacy_hotkey_config(
        &mut self,
        appname: &WxString,
        map: &mut LegacyHotkeyMap,
    ) -> Result<i32>;

    /// `KeyNameFromKeyCode( aKeycode )`: the default `aIsFound = nullptr`.
    fn key_name_from_key_code_default(&mut self, keycode: i32) -> Result<WxString> {
        self.key_name_from_key_code(keycode, None)
    }

    /// `AddHotkeyName( aText, aHotKey )`: the default `aStyle = IS_HOTKEY`.
    fn add_hotkey_name_default(&mut self, text: &WxString, hot_key: i32) -> Result<WxString> {
        self.add_hotkey_name(text, hot_key, ADD_HOTKEY_NAME_DEFAULT_STYLE)
    }
}

/// The production hotkey functions: every body is in `common/hotkeys_basic.cpp`, not yet
/// ported.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hotkeys;

impl HotkeysApi for Hotkeys {
    fn key_code_from_key_name(&mut self, _keyname: &WxString) -> Result<i32> {
        // UNPORTED(common.application.ui.p023): KeyCodeFromKeyName
        unported("KeyCodeFromKeyName", HASH_HOTKEYS_INCREMENT_UNIT)
    }
    fn key_name_from_key_code(
        &mut self,
        _keycode: i32,
        _is_found: Option<&mut bool>,
    ) -> Result<WxString> {
        // UNPORTED(common.application.ui.p023): KeyNameFromKeyCode
        unported("KeyNameFromKeyCode", HASH_HOTKEYS_INCREMENT_UNIT)
    }
    fn add_hotkey_name(
        &mut self,
        _text: &WxString,
        _hot_key: i32,
        _style: HotkeyActionType,
    ) -> Result<WxString> {
        // UNPORTED(common.application.ui.p023): AddHotkeyName
        unported("AddHotkeyName", HASH_HOTKEYS_INCREMENT_UNIT)
    }
    fn display_hotkey_list(&mut self, _frame: Option<FrameId>) -> Result<()> {
        // UNPORTED(common.application.ui.p023): DisplayHotkeyList
        unported("DisplayHotkeyList", HASH_HOTKEYS_INCREMENT_UNIT)
    }
    fn read_hot_key_config(
        &mut self,
        _file_name: &WxString,
        _hot_keys: &mut HotkeyPairMap,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p023): ReadHotKeyConfig
        unported("ReadHotKeyConfig", HASH_HOTKEYS_INCREMENT_UNIT)
    }
    fn read_hot_key_config_into_actions(
        &mut self,
        _file_name: &WxString,
        _actions: &mut Vec<ToolActionId>,
    ) -> Result<()> {
        // UNPORTED(common.application.ui.p023): ReadHotKeyConfigIntoActions
        unported("ReadHotKeyConfigIntoActions", HASH_HOTKEYS_INCREMENT_UNIT)
    }
    fn write_hot_key_config(&mut self, _actions: &[ToolActionId]) -> Result<i32> {
        // UNPORTED(common.application.ui.p023): WriteHotKeyConfig
        unported("WriteHotKeyConfig", HASH_HOTKEYS_INCREMENT_UNIT)
    }
    fn read_legacy_hotkey_config_file(
        &mut self,
        _filename: &WxString,
        _map: &mut LegacyHotkeyMap,
    ) -> Result<i32> {
        // UNPORTED(common.application.ui.p023): ReadLegacyHotkeyConfigFile
        unported("ReadLegacyHotkeyConfigFile", HASH_HOTKEYS_INCREMENT_UNIT)
    }
    fn read_legacy_hotkey_config(
        &mut self,
        _appname: &WxString,
        _map: &mut LegacyHotkeyMap,
    ) -> Result<i32> {
        // UNPORTED(common.application.ui.p023): ReadLegacyHotkeyConfig
        unported("ReadLegacyHotkeyConfig", HASH_HOTKEYS_INCREMENT_UNIT)
    }
}
