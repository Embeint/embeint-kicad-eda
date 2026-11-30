// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit tests of unit include.properties.application.ui.p001's bodies. The property-grid
//! classes of `pg_ui` cannot be built by the shared oracle (their vtables live in the
//! deferred `.cpp` files), so their inline bodies are checked here only.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::cell::RefCell;

use kicad_gal::color4d::Color4D;

use crate::pg_choices::{PgChoices, PG_INVALID_VALUE};
use crate::pg_ui::{
    fixtures, NamedEditor, PgColorEditor, PgPropertyAngle, PgPropertyColorEnum, PgPropertyLength,
    PgPropertyString, PgRatioEditor,
};
use crate::property::{
    get, set, Assertion, CoordType, DummyProperty, EnumMapSlot, EnumProperty, EnumValue, Property,
    PropertyContext, PropertyDisplay, PropertyError, SetValue, TypedProperty, Untranslated,
    ASSERT_ENUM_CHOICES, ASSERT_GETTER, ASSERT_PROPERTY_SETTER,
};
use crate::type_id::{type_hash, KicadType};
use crate::wx_any::{EnumMaps, ErasedEnumMap, NoEnums, ValueClass, WxAny};
use crate::{PropertiesError, WxString, COMMON_PROPERTIES_P001_UNIT};

fn text(s: &str) -> WxString {
    let units: Vec<i32> = s.chars().map(|c| c as i32).collect();
    WxString::from_units(&units).unwrap_or_default()
}

struct Owner {
    value: i32,
}

impl KicadType for Owner {
    const TYPE_INFO_NAME: &'static str = "5Owner";
}

/// Runs `body` with a context recording assertions.
fn with_ctx<R>(
    enums: &mut dyn EnumMaps,
    body: impl FnOnce(&mut PropertyContext<'_>) -> R,
) -> (R, Vec<Assertion>) {
    let log = RefCell::new(Vec::new());
    let mut record = |a: &Assertion| -> Result<(), PropertiesError> {
        log.borrow_mut().push(*a);
        Ok(())
    };
    let mut translate = Untranslated;
    let mut ctx = PropertyContext {
        enums,
        on_assert: &mut record,
        translate: &mut translate,
    };
    let r = body(&mut ctx);
    (r, log.into_inner())
}

#[test]
fn choices_fix_an_invalid_value_to_the_index() {
    let mut c = PgChoices::new();
    assert!(c.add(&text("a"), 7).is_ok());
    assert!(c.add(&text("b"), PG_INVALID_VALUE).is_ok());
    assert_eq!(c.value(1), Some(1));
    assert_eq!(c.index(7), 0);
    assert_eq!(c.index(5), -1);
    assert_eq!(c.count(), 2);
    c.clear();
    assert_eq!(c.count(), 0);
}

#[test]
fn property_reads_writes_and_checks() {
    let mut enums = NoEnums;
    let ((), log) = with_ctx(&mut enums, |ctx| {
        let built = TypedProperty::<Owner, i32>::new(
            &text("Value"),
            Some(|o: &mut Owner, v| o.value = v),
            Some(|o: &Owner| o.value),
            PropertyDisplay::PT_DEFAULT,
            CoordType::NOT_A_COORD,
            ctx,
        );
        assert!(built.is_ok(), "{:?}", built.as_ref().err());
        let Ok(mut p) = built else {
            return;
        };
        let mut owner = Owner { value: 3 };
        assert_eq!(get::<i32>(&p, &owner, ctx), Ok(3));
        assert_eq!(set(&mut p, &mut owner, &SetValue::Bool(true), ctx), Ok(()));
        assert_eq!(owner.value, 1);
        assert_eq!(
            get::<f64>(&p, &owner, ctx),
            Err(PropertyError::InvalidArgument("Invalid requested type"))
        );
        assert_eq!(p.owner_hash(), type_hash::<Owner>());
        assert_eq!(p.writeable(None), Ok(true));
    });
    assert!(log.is_empty());
}

#[test]
fn null_getter_and_setter_assert() {
    let mut enums = NoEnums;
    let ((), log) = with_ctx(&mut enums, |ctx| {
        let built = TypedProperty::<Owner, i32>::new(
            &text("Value"),
            None,
            None,
            PropertyDisplay::PT_DEFAULT,
            CoordType::NOT_A_COORD,
            ctx,
        );
        assert!(built.is_ok(), "{:?}", built.as_ref().err());
        let Ok(mut p) = built else {
            return;
        };
        let mut owner = Owner { value: 3 };
        assert_eq!(p.writeable(None), Ok(false));
        assert_eq!(p.setter(&mut owner, &mut WxAny::Int(5), ctx), Ok(()));
        assert!(matches!(
            p.getter(&owner, ctx),
            Err(PropertyError::Properties(PropertiesError::Undefined { .. }))
        ));
    });
    assert_eq!(log, [ASSERT_GETTER, ASSERT_PROPERTY_SETTER]);
}

#[test]
fn dummy_property_ignores_everything() {
    let mut enums = NoEnums;
    let ((), _) = with_ctx(&mut enums, |ctx| {
        let built = DummyProperty::<Owner, i32>::new(&text("Dummy"));
        assert!(built.is_ok(), "{:?}", built.as_ref().err());
        let Ok(mut p) = built else {
            return;
        };
        let mut owner = Owner { value: 3 };
        assert!(p.ignore_value());
        assert_eq!(p.getter(&owner, ctx), Ok(WxAny::Null));
        assert_eq!(p.setter(&mut owner, &mut WxAny::Int(5), ctx), Ok(()));
        assert_eq!(owner.value, 3);
    });
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Colour(i32);

impl KicadType for Colour {
    const TYPE_INFO_NAME: &'static str = "6Colour";
}

impl EnumValue for Colour {
    const IS_ENUM: bool = true;
    fn to_int(self) -> i32 {
        self.0
    }
    fn from_int(value: i32) -> Self {
        Self(value)
    }
    fn to_i64(self) -> i64 {
        i64::from(self.0)
    }
    fn from_i64(value: i64) -> Option<Self> {
        i32::try_from(value).ok().map(Self)
    }
    fn zero() -> Self {
        Self(0)
    }
}

crate::enum_property_value!(Colour);

#[derive(Default)]
struct OneEnum {
    slot: EnumMapSlot<Colour>,
}

impl EnumMaps for OneEnum {
    fn instance(&mut self, type_name: &'static str) -> Option<&dyn ErasedEnumMap> {
        (type_name == Colour::TYPE_INFO_NAME).then(|| self.slot.instance() as &dyn ErasedEnumMap)
    }
    fn converts(&self, type_name: &'static str) -> bool {
        type_name == Colour::TYPE_INFO_NAME
    }
}

struct Painted {
    colour: Colour,
}

impl KicadType for Painted {
    const TYPE_INFO_NAME: &'static str = "7Painted";
}

#[test]
fn enum_property_takes_choices_and_ints() {
    let mut enums = OneEnum::default();
    assert!(enums.slot.instance().map(Colour(4), &text("red")).is_ok());
    let ((), log) = with_ctx(&mut enums, |ctx| {
        let built = EnumProperty::<Painted, Colour>::new(
            &text("Colour"),
            Some(|o: &mut Painted, v| o.colour = v),
            Some(|o: &Painted| o.colour),
            PropertyDisplay::PT_DEFAULT,
            CoordType::NOT_A_COORD,
            ctx,
        );
        assert!(built.is_ok(), "{:?}", built.as_ref().err());
        let Ok(mut p) = built else {
            return;
        };
        assert_eq!(p.has_choices(ctx), Ok(true));
        let mut painted = Painted { colour: Colour(0) };
        assert_eq!(p.setter(&mut painted, &mut WxAny::Int(9), ctx), Ok(()));
        assert_eq!(painted.colour, Colour(9));
        let any = p.getter(&painted, ctx);
        assert_eq!(any.map(|a| a.class()), Ok(ValueClass::Enum("6Colour")));
        // The ENUM_TO_WXANY conversion of an unmapped value fails; a mapped one names it.
        let unmapped = WxAny::Enum(crate::wx_any::EnumAny {
            type_name: "6Colour",
            value: 9,
        });
        assert_eq!(unmapped.get_as(ValueClass::String, ctx.enums), Ok(None));
    });
    assert!(log.is_empty());
    let mut empty = OneEnum::default();
    let (_, log) = with_ctx(&mut empty, |ctx| {
        EnumProperty::<Painted, Colour>::new(
            &text("Colour"),
            None,
            Some(|o: &Painted| o.colour),
            PropertyDisplay::PT_DEFAULT,
            CoordType::NOT_A_COORD,
            ctx,
        )
        .is_ok()
    });
    assert_eq!(log, [ASSERT_ENUM_CHOICES]);
}

#[test]
fn any_conversions_follow_wx() {
    let mut enums = NoEnums;
    let int = |v| WxAny::Int(v);
    assert_eq!(int(-1).get_as(ValueClass::Uint, &mut enums), Ok(None));
    assert_eq!(
        int(5).get_as(ValueClass::Double, &mut enums),
        Ok(Some(WxAny::Double(5.0)))
    );
    assert_eq!(
        int(i64::MIN).get_as(ValueClass::String, &mut enums),
        Ok(Some(WxAny::String(text("-9223372036854775808"))))
    );
    assert_eq!(
        WxAny::Bool(true).get_as(ValueClass::Double, &mut enums),
        Ok(None)
    );
    assert_eq!(
        WxAny::String(text("YeS")).get_as(ValueClass::Bool, &mut enums),
        Ok(Some(WxAny::Bool(true)))
    );
    assert_eq!(
        WxAny::Double(9_223_372_036_854_775_808.0).get_as(ValueClass::Int, &mut enums),
        Ok(Some(WxAny::Int(i64::MIN)))
    );
    assert!(matches!(
        WxAny::Double(-1.0).get_as(ValueClass::Int, &mut enums),
        Err(PropertiesError::Undefined { .. })
    ));
    assert!(matches!(
        WxAny::Double(1.5).get_as(ValueClass::String, &mut enums),
        Err(PropertiesError::Unported { .. })
    ));
}

#[test]
fn property_grid_inline_bodies() {
    let mut angle = PgPropertyAngle::new(());
    assert_eq!(angle.get_scale(), 1.0);
    angle.set_scale(10.0);
    assert_eq!(angle.get_scale(), 10.0);
    assert!(angle.validate_value());

    let mut colours = PgPropertyColorEnum::new((), || -1);
    assert_eq!(colours.get_color(3), Ok(-1));
    colours.set_color_func(Some(Box::new(|v| v * 2)));
    assert_eq!(colours.get_color(3), Ok(6));
    // SetColorFunc( {} ) then GetColor: the empty std::function throws std::bad_function_call.
    colours.set_color_func(None);
    assert_eq!(colours.get_color(3), Err(PropertyError::BadFunctionCall));
    colours.set_color_func(Some(Box::new(|v| v + 1)));
    assert_eq!(colours.get_color(3), Ok(4));

    let distance = fixtures::distance(CoordType::ABS_Y_COORD);
    assert_eq!(distance.coord_type(), CoordType::ABS_Y_COORD);
    let length = PgPropertyLength { base: (), distance };
    assert!(matches!(
        length.string_to_value(&text("1"), 0),
        Err(PropertiesError::Unported { unit, .. }) if unit == COMMON_PROPERTIES_P001_UNIT
    ));
    assert!(length.value_to_string(0).is_err());

    let editor = fixtures::named_editor(NamedEditor::Url, text("url-1"));
    assert_eq!(editor.get_name(), Ok(text("url-1")));
    let unit = fixtures::unit_editor(text("unit-2"));
    assert_eq!(unit.get_name(), Ok(text("unit-2")));
    assert!(PgColorEditor::new(()).get_name().is_err());
    assert!(PgRatioEditor::new(()).get_name().is_err());
    let _string = PgPropertyString::new(());

    let mut c4 = fixtures::color4d(Color4D::new());
    let mut red = Color4D::new();
    red.r = 1.0;
    c4.set_background_color(&red);
    assert_eq!(c4.get_background_color().r, 1.0);
}
