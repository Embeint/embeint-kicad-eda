// SPDX-License-Identifier: GPL-3.0-or-later
use alloc::vec;
use alloc::vec::Vec;
use core::cell::RefCell;

use kicad_gal::Color4D;
use kicad_map_helpers::wx_string::WxString;

use crate::app_settings::{WindowSettings, WindowState};
use crate::color_settings::{ColorMap, ColorMapParam, NULL_MAP, NULL_SETTINGS};
use crate::environment::EnvVarItem;
use crate::json_settings::{JsonSettings, SettingsLoc, JSON_FILE_EXT};
use crate::json_settings_internals::{JsonSettingsInternals, NlohmannJson};
use crate::kicad_settings::LibOverride;
use crate::{Error, Result, JSON_SETTINGS_CPP_UNIT};

/// A document of integers standing in for the library: the root pointer is the only pointer.
#[derive(Debug, PartialEq)]
struct Doc(Option<i64>);

impl NlohmannJson for Doc {
    type Pointer = ();
    fn null() -> Self {
        Doc(None)
    }
    fn root_pointer() -> Self::Pointer {}
    fn index_pointer_mut(&mut self, _: &()) -> Result<&mut Self> {
        Ok(self)
    }
    fn index_pointer(&self, _: &()) -> Result<&Self> {
        Ok(self)
    }
    fn at_pointer_mut(&mut self, _: &()) -> Result<&mut Self> {
        Ok(self)
    }
    fn at_pointer(&self, _: &()) -> Result<&Self> {
        Ok(self)
    }
    fn try_clone(&self) -> Result<Self> {
        Ok(Doc(self.0))
    }
}

fn wx(s: &str) -> WxString {
    let units: Vec<i32> = s.chars().map(|c| c as i32).collect();
    WxString::from_units(&units).unwrap_or_default()
}

fn settings() -> JsonSettings<Doc> {
    JsonSettings {
        filename: wx("f"),
        legacy_filename: WxString::new(),
        location: SettingsLoc::USER,
        params: Vec::new(),
        nested_settings: Vec::new(),
        create_if_missing: true,
        create_if_default: true,
        write_file: true,
        modified: false,
        file_synced: false,
        last_save_failed: false,
        delete_legacy_after_migration: false,
        write_implicitly: false,
        reset_params_if_missing: true,
        schema_version: 1,
        is_future_format: false,
        manager: None,
        migrators: Default::default(),
        internals: None,
    }
}

#[test]
fn env_var_item_bodies() -> Result<()> {
    let mut item = EnvVarItem::with_key(&wx("K"), &wx("v"), &wx("v"))?;
    assert!(item.is_default());
    item.set_value(&wx("w"))?;
    assert!(!item.is_default());
    item.set_defined_externally(true);
    assert!(item.get_defined_externally());
    let plain = EnvVarItem::new(&WxString::new(), false)?;
    assert!(plain.get_builtin() && plain.is_default());
    Ok(())
}

#[test]
fn json_settings_accessors_and_deferrals() -> Result<()> {
    let mut s = settings();
    s.set_read_only(true);
    assert!(s.is_read_only() && !s.write_file);
    assert_eq!(s.get_file_ext()?.units(), JSON_FILE_EXT);
    assert!(s.get_legacy_file_ext()?.is_empty());
    assert_eq!(
        JsonSettings::<Doc>::new(&wx("x"), SettingsLoc::USER, 1).err(),
        Some(Error::Unported {
            upstream:
                "JSON_SETTINGS::JSON_SETTINGS(const wxString&, SETTINGS_LOC, int, bool, bool, bool)",
            unit: JSON_SETTINGS_CPP_UNIT
        })
    );
    assert!(matches!(s.destroy(), Err(Error::Unported { .. })));
    Ok(())
}

#[test]
fn internals_clone_and_pointer() -> Result<()> {
    let mut a = JsonSettingsInternals::<Doc>::new();
    let mut b = JsonSettingsInternals::<Doc>::new();
    b.json = Doc(Some(3));
    b.original = Doc(Some(9));
    a.clone_from(&b)?;
    assert_eq!(a.json, Doc(Some(3)));
    assert_eq!(a.original, Doc(None));
    a.clone_from_self()?;
    assert_eq!(a.json, Doc(Some(3)));
    assert!(matches!(a.at(b"x"), Err(Error::Unported { .. })));
    Ok(())
}

#[test]
fn color_map_param() -> Result<()> {
    let map = RefCell::new(ColorMap::new());
    let mut p = ColorMapParam::new(b"a.b", 7, Color4D::new(), Some(&map), false)?;
    p.set_default()?;
    assert_eq!(map.borrow().len(), 1);
    let s = settings();
    assert!(matches!(p.load(&s, true), Err(Error::Unported { .. })));
    let ro = ColorMapParam::new(b"a.b", 7, Color4D::new(), None, true)?;
    assert_eq!(ro.load(&s, true), Ok(()));
    let mut null = ColorMapParam::new(b"", 1, Color4D::new(), None, false)?;
    assert_eq!(null.set_default(), Err(Error::Undefined(NULL_MAP)));
    assert_eq!(
        null.store::<Doc>(None),
        Err(Error::Undefined(NULL_SETTINGS))
    );
    Ok(())
}

#[test]
fn defaults() {
    let w = WindowState::default();
    assert!(w.maximized && w.display == u32::MAX);
    assert_eq!(
        LibOverride::default(),
        LibOverride {
            disabled: false,
            hidden: false
        }
    );
    assert!(matches!(
        WindowSettings::<Doc>::value_init(),
        Err(Error::Unported { .. })
    ));
    let _ = vec![0u8];
}
