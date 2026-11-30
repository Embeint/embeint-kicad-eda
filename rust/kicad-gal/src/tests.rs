// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit tests of the header port: values, assertion sequences, bound NaN orders and deferrals.
use alloc::rc::Rc;
use alloc::vec::Vec;

use kicad_hash::{hash_val, StdHash};
use kicad_map_helpers::wx_string::WxString;

use crate::color4d::{
    color_refs, ASSERT_BRIGHTEN, ASSERT_BRIGHTENED, ASSERT_CTOR_ALPHA, ASSERT_CTOR_BLUE,
    ASSERT_CTOR_GREEN, ASSERT_CTOR_RED, ASSERT_DARKEN, ASSERT_DARKENED, ASSERT_MIX,
    ASSERT_WITH_ALPHA, COLOR4D_SOURCE_UNIT, EDA_COLORS, WX_ON_ASSERT,
};
use crate::{Color4D, EdaColor, GalError, GalResult, OnAssert, WxAssert, UNIT};

// Both unit records the deferrals name exist.
const _THIS_RECORD: &str = include_str!("../../../port/units/include.gal.application.ui.p001.toml");
const _SOURCE_RECORD: &str =
    include_str!("../../../port/units/common.gal.application.ui.p001.toml");

const WX: GalError = GalError::Unported {
    upstream: WX_ON_ASSERT,
    unit: UNIT,
};

fn color(r: f64, g: f64, b: f64, a: f64) -> Color4D {
    Color4D {
        r,
        g,
        b,
        a,
        m_text: None,
    }
}

fn bits(c: &Color4D) -> [u64; 4] {
    [c.r.to_bits(), c.g.to_bits(), c.b.to_bits(), c.a.to_bits()]
}

fn rgb(c: &Color4D) -> [u64; 3] {
    [c.r.to_bits(), c.g.to_bits(), c.b.to_bits()]
}

fn nan(payload: u64) -> f64 {
    f64::from_bits(0x7ff8_0000_0000_0000 | payload)
}

/// Runs `body` with a host that records every assertion and returns, as wx's default handler
/// does; such a body always completes.
fn recorded<T: Default>(
    body: impl FnOnce(&mut OnAssert<'_>) -> GalResult<T>,
) -> (T, Vec<WxAssert>) {
    let mut calls = Vec::new();
    let mut host = |a: &WxAssert| -> GalResult<()> {
        calls.push(*a);
        Ok(())
    };
    let value = body(&mut host);
    assert!(value.is_ok());
    (value.unwrap_or_default(), calls)
}

#[test]
fn default_constructor_and_member_defaults() {
    let c = Color4D::default();
    assert_eq!(bits(&c), [0, 0, 0, 1.0_f64.to_bits()]);
    assert!(c.m_text.is_none());
    assert_eq!(bits(&Color4D::new()), bits(&c));
}

#[test]
fn constructor_asserts_each_component_in_order() {
    assert!(Color4D::from_rgba(0.0, 0.5, 1.0, 1.0).is_ok());
    assert_eq!(Color4D::from_rgba(0.0, 1.5, 1.0, 1.0).err(), Some(WX));
    let (c, calls) = recorded(|h| Color4D::from_rgba_with(-0.0, f64::NAN, 2.0, -1.0, h));
    assert_eq!(c.r.to_bits(), (-0.0_f64).to_bits());
    assert_eq!(
        calls,
        [ASSERT_CTOR_GREEN, ASSERT_CTOR_BLUE, ASSERT_CTOR_ALPHA]
    );
    let (_, calls) =
        recorded(|h| Color4D::from_rgba_with(1.000_000_000_000_000_2, 0.0, 0.0, 0.0, h));
    assert_eq!(calls, [ASSERT_CTOR_RED]);
}

#[test]
fn in_place_bodies() {
    let mut c = color(0.25, 0.5, 1.0, 0.75);
    c.m_text = Some(Rc::new(WxString::default()));
    assert!(c.brighten(0.5).is_ok());
    assert_eq!([c.r, c.g, c.b, c.a], [0.625, 0.75, 1.0, 0.75]);
    assert!(c.m_text.is_some());
    assert!(c.darken(0.5).is_ok());
    assert_eq!([c.r, c.g, c.b], [0.3125, 0.375, 0.5]);
    c.invert();
    assert_eq!([c.r, c.g, c.b, c.a], [0.6875, 0.625, 0.5, 0.75]);
    // A deferred assertion leaves the colour unchanged.
    let before = bits(&c);
    assert_eq!(c.brighten(2.0).err(), Some(WX));
    assert_eq!(c.darken(f64::NAN).err(), Some(WX));
    assert_eq!(bits(&c), before);
    let (_, calls) = recorded(|h| c.brighten_with(-1.0, h).map(|_| ()));
    assert_eq!(calls, [ASSERT_BRIGHTEN]);
    let (_, calls) = recorded(|h| c.darken_with(1.5, h).map(|_| ()));
    assert_eq!(calls, [ASSERT_DARKEN]);
}

#[test]
fn value_bodies_and_their_constructor_assertions() {
    let c = color(0.25, 0.5, 1.0, 0.75);
    let mut texted = c.clone();
    texted.m_text = Some(Rc::new(WxString::default()));
    let b = texted.brightened(0.5).unwrap_or_default();
    assert!(b.m_text.is_none());
    assert_eq!([b.r, b.g, b.b, b.a], [0.625, 0.75, 1.0, 0.75]);
    let d = c.darkened(0.5).unwrap_or_default();
    assert_eq!([d.r, d.g, d.b, d.a], [0.125, 0.25, 0.5, 0.75]);
    let m = c.mix(&color(1.0, 0.0, 0.0, 0.0), 0.25).unwrap_or_default();
    assert_eq!([m.r, m.g, m.b, m.a], [0.8125, 0.125, 0.25, 0.75]);
    let w = c.with_alpha(0.0).unwrap_or_default();
    assert_eq!([w.r, w.a], [0.25, 0.0]);
    let i = c.inverted().unwrap_or_default();
    assert_eq!([i.r, i.g, i.b, i.a], [0.75, 0.5, 0.0, 0.75]);
    assert_eq!(color(2.0, 0.0, 0.0, 1.0).inverted().err(), Some(WX));

    let (_, calls) = recorded(|h| color(1.0, 0.0, 0.0, 2.0).brightened_with(2.0, h));
    assert_eq!(
        calls,
        [
            ASSERT_BRIGHTENED,
            ASSERT_CTOR_GREEN,
            ASSERT_CTOR_BLUE,
            ASSERT_CTOR_ALPHA
        ]
    );
    let (_, calls) = recorded(|h| c.darkened_with(f64::NAN, h));
    assert_eq!(
        calls,
        [
            ASSERT_DARKENED,
            ASSERT_CTOR_RED,
            ASSERT_CTOR_GREEN,
            ASSERT_CTOR_BLUE
        ]
    );
    let (_, calls) = recorded(|h| c.mix_with(&c, -0.5, h));
    assert_eq!(calls.first(), Some(&ASSERT_MIX));
    let (_, calls) = recorded(|h| color(-1.0, 0.0, 0.0, 0.0).with_alpha_with(2.0, h));
    assert_eq!(
        calls,
        [ASSERT_WITH_ALPHA, ASSERT_CTOR_RED, ASSERT_CTOR_ALPHA]
    );
}

#[test]
fn brightness_is_left_to_right() {
    let c = color(0.1, 0.2, 0.3, 1.0);
    let expected = 0.1 * 0.299 + 0.2 * 0.587 + 0.3 * 0.117_f64;
    assert_eq!(c.get_brightness().to_bits(), expected.to_bits());
    // The left sum is the destination of both additions: r's NaN survives.
    assert_eq!(
        color(nan(1), nan(2), nan(3), 1.0)
            .get_brightness()
            .to_bits(),
        0x7ff8_0000_0000_0001
    );
    assert_eq!(
        color(1.0, nan(2), nan(3), 1.0).get_brightness().to_bits(),
        0x7ff8_0000_0000_0002
    );
    // inf * 0.299 + -inf * 0.587 is the SSE2 default NaN.
    let c = color(f64::INFINITY, f64::NEG_INFINITY, 0.0, 1.0);
    assert_eq!(c.get_brightness().to_bits(), 0xfff8_0000_0000_0000);
}

#[test]
fn bound_nan_orders() {
    let snan_factor = f64::from_bits(0xfff0_0000_0000_000f);
    // Brighten: 1.0 - aFactor (the quieted factor) is the product's destination.
    let mut c = color(nan(1), nan(2), nan(3), 0.5);
    let _ = recorded(|h| c.brighten_with(snan_factor, h).map(|_| ()));
    assert_eq!(rgb(&c), [0xfff8_0000_0000_000f; 3]);
    // Brightened: the products keep x; the sums keep the product for r and g, aFactor for b.
    let c = color(nan(1), nan(2), nan(3), 0.5);
    let (out, _) = recorded(|h| c.brightened_with(nan(0xf), h));
    assert_eq!(
        rgb(&out),
        [
            0x7ff8_0000_0000_0001,
            0x7ff8_0000_0000_0002,
            0x7ff8_0000_0000_000f
        ]
    );
    // Darken keeps 1.0 - aFactor, Darkened keeps x.
    let mut c = color(nan(1), nan(2), nan(3), 0.5);
    let _ = recorded(|h| c.darken_with(nan(0xf), h).map(|_| ()));
    assert_eq!(rgb(&c), [0x7ff8_0000_0000_000f; 3]);
    let c = color(nan(1), nan(2), nan(3), 0.5);
    let (out, _) = recorded(|h| c.darkened_with(nan(0xf), h));
    assert_eq!(
        rgb(&out),
        [
            0x7ff8_0000_0000_0001,
            0x7ff8_0000_0000_0002,
            0x7ff8_0000_0000_0003
        ]
    );
    // Mix with an in-range factor: r and g keep this colour's NaN, b the argument's.
    let this = color(nan(1), nan(2), nan(3), 0.5);
    let other = color(nan(4), nan(5), nan(6), 0.5);
    let (out, calls) = recorded(|h| this.mix_with(&other, 0.5, h));
    assert_eq!(
        rgb(&out),
        [
            0x7ff8_0000_0000_0001,
            0x7ff8_0000_0000_0002,
            0x7ff8_0000_0000_0006
        ]
    );
    assert_eq!(
        calls,
        [ASSERT_CTOR_RED, ASSERT_CTOR_GREEN, ASSERT_CTOR_BLUE]
    );
}

#[test]
fn invert_quietens_and_keeps_alpha() {
    let mut c = color(
        f64::from_bits(0x7ff0_0000_0000_0001),
        f64::INFINITY,
        -0.0,
        f64::from_bits(0x7ff0_0000_0000_0002),
    );
    c.invert();
    assert_eq!(
        bits(&c),
        [
            0x7ff8_0000_0000_0001,
            f64::NEG_INFINITY.to_bits(),
            1.0_f64.to_bits(),
            0x7ff0_0000_0000_0002
        ]
    );
}

#[test]
fn hash_is_r_b_g_a() {
    let c = color(0.25, 0.5, 0.75, 1.0);
    assert_eq!(
        c.std_hash(),
        hash_val(&[&0.25_f64, &0.75_f64, &0.5_f64, &1.0_f64])
    );
    assert_ne!(
        c.std_hash(),
        hash_val(&[&0.25_f64, &0.5_f64, &0.75_f64, &1.0_f64])
    );
    // Both zeros hash to 0.
    assert_eq!(
        color(0.0, 0.0, 0.0, 0.0).std_hash(),
        color(-0.0, -0.0, -0.0, -0.0).std_hash()
    );
}

#[test]
fn eda_color_values() {
    assert_eq!(EDA_COLORS.len(), 39);
    for (i, (_, value)) in (-1..).zip(EDA_COLORS.iter().take(37)) {
        assert_eq!(value.underlying(), i);
    }
    assert_eq!(EdaColor::HIGHLIGHT_FLAG.underlying(), 524_288);
    assert_eq!(EdaColor::MASKCOLOR, EdaColor::DARKORANGE);
    assert_eq!(
        EdaColor::from_underlying(EdaColor::MAX_VALUE).map(EdaColor::underlying),
        Some(1_048_575)
    );
    assert_eq!(
        EdaColor::from_underlying(-1_048_576).map(EdaColor::underlying),
        Some(-1_048_576)
    );
    assert_eq!(EdaColor::from_underlying(1 << 20), None);
    assert_eq!(EdaColor::from_underlying(-(1 << 20) - 1), None);
}

#[test]
fn out_of_line_members_defer_to_the_source_unit() {
    let source = |upstream| GalError::Unported {
        upstream,
        unit: COLOR4D_SOURCE_UNIT,
    };
    let mut c = Color4D::new();
    let d = Color4D::new();
    let s = WxString::default();
    assert_eq!(color_refs().err(), Some(source("colorRefs")));
    assert_eq!(
        Color4D::from_eda_color(EdaColor::RED).err(),
        Some(source("KIGFX::COLOR4D::COLOR4D(EDA_COLOR_T)"))
    );
    assert_eq!(
        c.from_css_rgba(1, 2, 3, 1.0).err(),
        Some(source("KIGFX::COLOR4D::FromCSSRGBA"))
    );
    assert_eq!(
        Color4D::from_wx_string(&s).err(),
        Some(source("KIGFX::COLOR4D::COLOR4D(const wxString&)"))
    );
    assert_eq!(
        Color4D::from_wx_colour(&()).err(),
        Some(source("KIGFX::COLOR4D::COLOR4D(const wxColour&)"))
    );
    assert_eq!(
        c.set_from_wx_string(&s),
        Err(source("KIGFX::COLOR4D::SetFromWxString"))
    );
    assert_eq!(
        c.to_css_string(),
        Err(source("KIGFX::COLOR4D::ToCSSString"))
    );
    assert_eq!(
        c.set_from_hex_string(&s),
        Err(source("KIGFX::COLOR4D::SetFromHexString"))
    );
    assert_eq!(
        c.to_hex_string(),
        Err(source("KIGFX::COLOR4D::ToHexString"))
    );
    assert_eq!(c.to_colour::<()>(), Err(source("KIGFX::COLOR4D::ToColour")));
    assert_eq!(
        c.legacy_mix(&d).err(),
        Some(source("KIGFX::COLOR4D::LegacyMix"))
    );
    assert_eq!(c.to_hsl(), Err(source("KIGFX::COLOR4D::ToHSL")));
    assert_eq!(
        c.from_hsl(0.0, 0.0, 0.0),
        Err(source("KIGFX::COLOR4D::FromHSL"))
    );
    assert_eq!(
        c.saturate(0.5).err(),
        Some(source("KIGFX::COLOR4D::Saturate"))
    );
    assert_eq!(
        c.desaturate().err(),
        Some(source("KIGFX::COLOR4D::Desaturate"))
    );
    assert_eq!(c.to_hsv(false), Err(source("KIGFX::COLOR4D::ToHSV")));
    assert_eq!(
        c.from_hsv(0.0, 0.0, 0.0),
        Err(source("KIGFX::COLOR4D::FromHSV"))
    );
    assert_eq!(c.distance(&d), Err(source("KIGFX::COLOR4D::Distance")));
    assert_eq!(c.compare(&d), Err(source("KIGFX::COLOR4D::Compare")));
    assert_eq!(
        c.relative_luminance(),
        Err(source("KIGFX::COLOR4D::RelativeLuminance"))
    );
    assert_eq!(
        Color4D::contrast_ratio(&c, &d),
        Err(source("KIGFX::COLOR4D::ContrastRatio"))
    );
    assert_eq!(
        Color4D::find_nearest_legacy_color(0, 0, 0),
        Err(source("KIGFX::COLOR4D::FindNearestLegacyColor"))
    );
    assert_eq!(
        Color4D::unspecified().err(),
        Some(source("KIGFX::COLOR4D::UNSPECIFIED"))
    );
    assert_eq!(
        Color4D::white().err(),
        Some(source("KIGFX::COLOR4D::WHITE"))
    );
    assert_eq!(
        Color4D::black().err(),
        Some(source("KIGFX::COLOR4D::BLACK"))
    );
    assert_eq!(
        Color4D::clear().err(),
        Some(source("KIGFX::COLOR4D::CLEAR"))
    );
    assert_eq!(
        Color4D::equals(&c, &d),
        Err(source("KIGFX::operator==(const COLOR4D&, const COLOR4D&)"))
    );
    assert_eq!(
        Color4D::not_equals(&c, &d),
        Err(source("KIGFX::operator!=(const COLOR4D&, const COLOR4D&)"))
    );
    assert_eq!(
        Color4D::less_than(&c, &d),
        Err(source("KIGFX::operator<(const COLOR4D&, const COLOR4D&)"))
    );
    assert_eq!(
        Color4D::stream_insert(&mut (), &d),
        Err(source("KIGFX::operator<<(std::ostream&, const COLOR4D&)"))
    );
    assert_eq!(
        Color4D::to_json(&mut (), &d),
        Err(source("KIGFX::to_json(nlohmann::json&, const COLOR4D&)"))
    );
    assert_eq!(
        Color4D::from_json(&(), &mut c),
        Err(source("KIGFX::from_json(const nlohmann::json&, COLOR4D&)"))
    );
}
