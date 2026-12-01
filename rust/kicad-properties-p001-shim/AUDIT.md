# include/properties property.h port audit

Unit `include.properties.application.ui.p001`: `include/properties/property.h` (931 lines),
`color4d_variant.h` (55), `eda_angle_variant.h` (56), `pg_cell_renderer.h` (33),
`pg_editors.h` (185) and `pg_properties.h` (393) at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. Ported in the accepted portable crate
`kicad-properties`: modules `property`, `variant_data`, `pg_choices`, `pg_ui`, and the
extended `wx_any`.

## Owned bodies

| Upstream | Rust | Body | Evidence |
| --- | --- | --- | --- |
| `PROPERTY_BASE( aName, aDisplay, aCoordType )` | `PropertyBase::new` | flags false, `[]{ return true; }` availability and writeability, no choices or indeterminate function, `NullValidator` | `property*` programs compared (`flags`, `available`, `writeable`, `validate` steps) |
| `Name`, `HelpString`, `SetHelpString`, `Display`, `SetDisplay`, `CoordType`, `SetCoordType`, the four `IsHiddenFrom*` / `SetIsHiddenFrom*` (default `true`), `IsCopyable` / `SetIsCopyable`, `Group` / `SetGroup` | `PropertyBase::*` | member reads and writes | compared |
| `Available`, `Writeable` (base), `IsIndeterminate`, `GetChoices` and their `Set*Func` | `PropertyBase::*` | call the `std::function` (empty: `std::bad_function_call`); `IsIndeterminate` and `GetChoices` test for empty first | compared, `bad_function_call` included |
| `Choices`, `TranslateChoices`, `SetChoices` (`wxFAIL`, line 252), `HasChoices`, `IgnoreValue` (virtual defaults) | `Property` trait defaults | static empty list, nothing, assertion, `m_choicesFunc != nullptr`, false | compared, 142 assertions |
| `SetValidator`, `Validate`, `NullValidator` | `PropertyBase::{set_validator, validate, null_validator}` | the stored `PROPERTY_VALIDATOR_FN` (empty: `bad_function_call`) with p002's validators | `property-validate-*` (114) compared |
| `set<T>` (T = `int`, `double`, `bool`, `wxString`, `wxVariant`) | `property::set` | `wxAny a = aValue`; for `wxVariant`, the getter's value type selects `static_cast<unsigned>( var.GetLong() )`, `OptValue()` (null variant: return), `Angle()`, `Color()`; then `setter` | compared; variant data of KiCad's classes defer at their constructors |
| `get<T>` | `property::get` | `bool` value kept for `T = bool`, otherwise `1` / `0`; `invalid_argument( "Invalid requested type" )`; `wxANY_AS` | compared (twelve `T`) |
| `GETTER( aFunc )`, `operator()`; `SETTER( aFunc )`, `operator()` | `Getter`, `Setter` | `wxCHECK( m_func )` lines 94 and 122; member call | compared (12 construction assertions) |
| `METHOD::Wrap` | `Method::{wrap_getter, wrap_setter}` | getter always wrapped, null setter gives `nullptr` | compared through `PROPERTY` |
| `PROPERTY` constructors, `OwnerHash`, `BaseHash`, `TypeHash`, `Writeable`, `setter`, `getter` | `TypedProperty` | `TYPE_HASH`es; `m_setter && PROPERTY_BASE::Writeable`; `wxCHECK( m_setter )` line 594, `GetAs` or `invalid_argument( "Invalid type requested" )` | compared; base classes `PROPS_P001_BASE_A/B` give distinct `BaseHash` |
| `DUMMY_PROPERTY` | `DummyProperty` | hashes, `IgnoreValue` true, no-op setter, null getter | compared |
| `PROPERTY_ENUM` (const-getter constructor), `setter`, `getter`, `Choices`, `TranslateChoices`, `SetChoices`, `HasChoices` | `EnumProperty` | `ENUM_MAP<T>::Instance().Choices()` with `wxASSERT_MSG` line 697; `wxCHECK` line 703; `T` or `int` values; translated copy | compared, `int`, `: int` and `: uint8_t` enums |
| `TYPE_CAST`: both `operator()`, `BaseHash`, `DerivedHash` | `TypeCast` | null kept, base offset subtracted | `type-cast-*` (12) compared |
| `ENUM_MAP`: `Instance`, `Map`, `Undefined`, `GetUndefined`, `ToString`, `IsValueDefined`, `ToEnum`, `Choices` | `EnumMapSlot`, `EnumMap` | as the header (zero-initialised `m_undefined`) | `enum-map-*` (120) compared |
| `DECLARE_ENUM_TO_WXANY( type )::ConvertValue` | `WxAny::convert_value` (`Enum`) | defined value or undefined marker, then `wxString` or `int` | `enum-map-*` `convert` steps compared |
| `COLOR4D_VARIANT_DATA::GetType`, `Color`, `SetColor`; `EDA_ANGLE_VARIANT_DATA::GetType`, `Angle`, `SetAngle` | `Color4dVariantData`, `EdaAngleVariantData` | literal, member read, member write | `variant-data-*` 24 compared on fixture states, 36 deferred |
| `pg_properties.h`, `pg_editors.h`, `pg_cell_renderer.h` inline bodies | `pg_ui` | see the module | unit tests only (harness limit below) |

## Wx models compared against wx 3.2

- `wxPGChoices` (`pg_choices`): `Add` (with `wxPG_INVALID_VALUE` replaced by the index),
  `Clear`, `GetCount`, `Index`, `GetLabel`, `GetValue`; `choices-*` (41) compared.
- `wxAny::GetAs` and `ConvertValue` (`wx_any`): every source value type to every target;
  `any-convert-*` (1178) compared, 165 deferred (the string formatting and parsing below).
- `wxVariant` (`variant_data::WxVariant`): `AssignVariant` and `GetLong` with its `wxFAIL_MSG`
  (`src/common/variant.cpp`, line 390).

## Deferrals

- `UNPORTED(common.properties.application.ui.p001)`: every member defined in
  `common/properties/color4d_variant.cpp`, `eda_angle_variant.cpp`, `pg_cell_renderer.cpp`,
  `pg_editors.cpp`, `pg_properties.cpp`.
- `UNPORTED(common.properties.application.ui.p002)`: the `STD_OPTIONAL_*_VARIANT_DATA`
  constructors (accepted p002 deferral), reached by `set<wxVariant>` requests.
- `UNPORTED(include.properties.application.ui.p001)` as typed host calls (no unit ports
  wxWidgets): `wxString::FromCDouble`, `ToLongLong`, `ToULongLong`, `ToCDouble` and `wxAtol`.

## Refused (undefined) inputs

`GetLabel` / `GetValue` past the end of a `wxPGChoices`; a double converted to an integer type
outside `static_cast<unsigned long long>`'s domain (after wx's range tests) or, in
`wxVariant::Convert( long* )`, outside `long`; a call through a null getter; `get<T>` of an enum
`T` on an `int` value (`RawAs` reads the buffer as the enum); a `static_cast` of `wxVariant` data
to another class in `set<wxVariant>`; `PositiveRatioValidator` on a value that is not a double.
Both adapters classify a request before running it: 164 undefined and 8 malformed controls.

## Harness limit

No class of `pg_properties.h`, `pg_editors.h` or `pg_cell_renderer.h` can be instantiated by
the shared oracle: each class's vtable is emitted only with its first out-of-line virtual
function, in `pg_properties.cpp` / `pg_editors.cpp` / `pg_cell_renderer.cpp`, which need
`EDA_DRAW_FRAME`, the unit binders and the property grid. Their inline bodies are checked by
`kicad-properties` unit tests only, and their wx base classes are host values.
