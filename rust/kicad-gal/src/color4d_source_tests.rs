// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit tests of the `common/gal/color4d.cpp` port. The exact comparison against the pinned C++
//! is the shim corpus (`rust/kicad-gal-common-shim`); these check the helpers and a few values
//! worked out by hand.
use alloc::rc::Rc;
use alloc::vec::Vec;

use kicad_kiplatform_wxgtk::host::Colour;
use kicad_map_helpers::wx_string::{WChar, WxString};
use kicad_math::math_util::{LogEvent, RecordingLog};

use super::{fprem_by_two, from_std_string, scan_hex, to_std_string, HUE_LOOP_BOUND};
use crate::{Color4D, EdaColor, GalError, GalResult, JsonValue, WxColourHost, COLOR_REFS};

const _RECORD: &str = include_str!("../../../port/units/common.gal.application.ui.p001.toml");

fn units(text: &str) -> Vec<WChar> {
    text.chars().map(|c| c as WChar).collect()
}

fn wx(text: &str) -> WxString {
    WxString::from_units(&units(text)).unwrap_or_default()
}

/// A host whose `wxColour::FromString` accepts only "red".
struct Red(usize);
impl WxColourHost for Red {
    fn wx_colour_from_string(&mut self, text: &WxString) -> GalResult<Option<Colour>> {
        self.0 += 1;
        Ok((text.units() == units("red").as_slice()).then_some(Colour {
            red: 255,
            green: 0,
            blue: 0,
            alpha: 255,
        }))
    }
}

#[test]
fn fprem_is_exact_and_keeps_the_dividend_sign() {
    assert_eq!(fprem_by_two(5.5), 1.5);
    assert_eq!(fprem_by_two(-5.5), -1.5);
    assert_eq!(fprem_by_two(4.0).to_bits(), 0);
    assert_eq!(fprem_by_two(-4.0).to_bits(), 1 << 63);
    assert_eq!(fprem_by_two(1.75), 1.75);
    assert_eq!(fprem_by_two(1e300).to_bits(), 0);
    assert_eq!(fprem_by_two(2.0 + f64::EPSILON * 2.0), f64::EPSILON * 2.0);
    assert_eq!(fprem_by_two(f64::INFINITY).to_bits(), 0xfff8_0000_0000_0000);
    assert_eq!(
        fprem_by_two(f64::from_bits(0x7ff0_0000_0000_0001)).to_bits(),
        0x7ff8_0000_0000_0001
    );
}

#[test]
fn scan_hex_follows_glibc() {
    let scan = |s: &str| scan_hex(&units(s));
    assert_eq!(scan("ff8000"), Some(0xff8000));
    assert_eq!(scan("  0x1A"), Some(0x1a));
    assert_eq!(scan("0x"), Some(0));
    assert_eq!(scan("0xg"), Some(0));
    assert_eq!(scan("-1"), Some(u64::MAX));
    assert_eq!(scan("+10"), Some(16));
    assert_eq!(scan("-"), None);
    assert_eq!(scan("x1"), None);
    assert_eq!(scan("   "), None);
    assert_eq!(scan("11112222333344445"), Some(u64::MAX));
    assert_eq!(scan("-11112222333344445"), Some(u64::MAX));
    assert_eq!(scan("12\u{0}34"), Some(0x12));
}

#[test]
fn libc_conversions_are_ascii_only() {
    assert_eq!(to_std_string(&units("a\u{0}b")), b"a\0b".to_vec());
    assert!(to_std_string(&units("caf\u{e9}")).is_empty());
    assert_eq!(
        from_std_string(b"x\0y").map(|s| s.units().to_vec()),
        Ok(units("x\0y"))
    );
    assert_eq!(from_std_string(b"\xc3\xa9").map(|s| s.len()), Ok(0));
}

#[test]
fn color_refs_and_legacy_constructor() {
    assert_eq!(COLOR_REFS.len(), 35);
    let c = Color4D::from_eda_color(EdaColor::DARKORANGE);
    assert_eq!(
        (c.r, c.g, c.b, c.a),
        (128.0 / 255.0, 77.0 / 255.0, 0.0, 1.0)
    );
    let u = Color4D::from_eda_color(EdaColor::NBCOLORS);
    assert_eq!((u.r, u.g, u.b, u.a), (0.0, 0.0, 0.0, 0.0));
    // The result is the table index ("Red 4" is entry 31), not that entry's m_Numcolor.
    assert_eq!(
        Color4D::find_nearest_legacy_color(250, 0, 0).map(EdaColor::underlying),
        Ok(31)
    );
    assert!(matches!(
        Color4D::find_nearest_legacy_color(i32::MIN, 0, 0),
        Err(GalError::Undefined { .. })
    ));
}

#[test]
fn strings() -> Result<(), GalError> {
    let mut c = Color4D::new();
    assert!(c.set_from_hex_string(&wx(" #FF8000 "))?);
    assert_eq!((c.r, c.g, c.b, c.a), (1.0, 128.0 / 255.0, 0.0, 1.0));
    assert_eq!(
        c.to_hex_string_with(&RecordingLog::default())?,
        wx("#FF8000FF")
    );
    assert_eq!(c.to_css_string()?, wx("rgb(255, 128, 0)"));
    c.a = 0.5;
    assert_eq!(c.to_css_string()?, wx("rgba(255, 128, 0, 0.502)"));
    assert!(!c.set_from_hex_string(&wx("#12"))?);

    let mut host = Red(0);
    let red = Color4D::from_wx_string(&wx("red"), &mut host)?;
    assert_eq!((red.r, red.m_text.is_none(), host.0), (1.0, true, 1));
    let named = Color4D::from_wx_string(&wx("nonsense"), &mut host)?;
    assert_eq!(named.m_text.as_deref(), Some(&wx("nonsense")));
    let hex = Color4D::from_wx_string(&wx("#000000"), &mut host)?;
    assert_eq!(host.0, 2, "{:?}", hex.m_text);
    Ok(())
}

#[test]
fn hex_string_reports_overflow_right_to_left() -> Result<(), GalError> {
    let log = RecordingLog::default();
    let mut c = Color4D::new();
    c.r = f64::NAN;
    c.a = 1e300;
    assert_eq!(c.to_hex_string_with(&log)?, wx("#0000007FFFFFFF"));
    let events = log.events();
    assert_eq!(events.len(), 2);
    let messages: Vec<_> = events
        .iter()
        .map(|e| match e {
            LogEvent::Assert(a) => a.message.clone(),
            LogEvent::Log(l) => l.message.clone(),
        })
        .collect();
    // a (1e300 * 255.0) is reported before r (NaN).
    assert!(
        matches!(messages.as_slice(),
                 [first, second] if first.contains("value 254999") && second.contains("value nan")),
        "{messages:?}"
    );
    Ok(())
}

#[test]
fn hsv_and_hsl() -> Result<(), GalError> {
    let mut c = Color4D::new();
    c.from_hsv(120.0, 1.0, 1.0)?;
    assert_eq!((c.r, c.g, c.b), (0.0, 1.0, 0.0));
    assert_eq!(c.to_hsv(false), (120.0, 1.0, 1.0));
    let black = Color4D::new();
    let (h, s, v) = black.to_hsv(false);
    assert_eq!((h.to_bits(), s, v), (0x7ff8_0000_0000_0000, 0.0, 0.0));
    assert!(matches!(
        c.from_hsv(f64::INFINITY, 1.0, 1.0),
        Err(GalError::Undefined { .. })
    ));
    assert!(matches!(
        c.from_hsv(HUE_LOOP_BOUND * 2.0, 1.0, 1.0),
        Err(GalError::Limit { .. })
    ));
    assert!(matches!(
        c.from_hsv(f64::NAN, 1.0, 1.0),
        Err(GalError::Undefined { .. })
    ));
    c.from_hsl(240.0, 1.0, 0.5);
    assert_eq!((c.r, c.g, c.b), (0.0, 0.0, 1.0));
    assert_eq!(c.to_hsl()?, (240.0, 1.0, 0.5));
    c.m_text = Some(Rc::new(wx("t")));
    c.desaturate()?;
    assert_eq!((c.r, c.g, c.b, c.m_text.is_none()), (0.5, 0.5, 0.5, true));
    Ok(())
}

#[test]
fn comparisons_and_json() -> Result<(), GalError> {
    let a = Color4D::WHITE;
    let mut b = Color4D::BLACK;
    assert!(!Color4D::equals(&a, &b));
    assert!(Color4D::less_than(&b, &a));
    assert_eq!(b.compare(&a), -1);
    b.m_text = Some(Rc::new(wx("x")));
    assert_eq!(b.compare(&b.clone()), 1);
    assert_eq!(b.to_json()?, b"x".to_vec());
    assert_eq!(a.to_json()?, b"rgb(255, 255, 255)".to_vec());
    let mut host = Red(0);
    let mut c = Color4D::new();
    let error = Color4D::from_json(&JsonValue::NumberFloat, &mut c, &mut host)?;
    assert_eq!(
        error.map_err(|e| e.what),
        Err("[json.exception.type_error.302] type must be string, but is number".into())
    );
    Color4D::from_json(&JsonValue::String(b"red"), &mut c, &mut host)?.ok();
    assert_eq!(c.r, 1.0);
    Ok(())
}
