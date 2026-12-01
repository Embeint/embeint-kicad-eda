# include/properties property.h port (include.properties.application.ui.p001)

Location: `include/properties/property.h`, `color4d_variant.h`, `eda_angle_variant.h`,
`pg_cell_renderer.h`, `pg_editors.h`, `pg_properties.h` at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`; Rust `rust/kicad-properties`.

## The non-const-getter PROPERTY_ENUM constructor does not compile

Trigger: instantiating `PROPERTY_ENUM( aName, aSetter, GetType( Base::*aGetter )(), aDisplay )`.
It delegates to `PROPERTY( aName, Wrap( aSetter ), Wrap( aGetter ), aDisplay )`, but the protected
`PROPERTY` constructor takes `aCoordType` without a default, and the public template constructors
cannot deduce member pointers from `SETTER_BASE*` / `GETTER_BASE*`. KiCad never instantiates it.
Consequence: only the const-getter constructor (and its assertion at line 697) is ported; the
assertion at line 677 is never compiled. Confirmation state: observed while building the oracle
adapter (GCC 13.3); not a reported upstream defect.

## wxCHECK and wxFAIL stringize their condition twice

`wxCHECK2_MSG` passes `#cond` to `wxFAIL_COND_MSG`, which stringizes it again, so the condition
`wxOnAssert` receives keeps its quotes (`"m_func"`, `"m_setter"`, `"Assert failure"`).
Evidence: the recorded assertions of the `property*` cases compare exactly.

## wxAny conversions of doubles to integers

wx 3.2.4's `wxAnyValueTypeImplDouble::ConvertValue` tests `[-2^63, 2^63]` for `long long` and
`[0, 2^64]` for `unsigned long long`, then stores `static_cast<unsigned long long>( value )`
in both cases. The cast is undefined for NaN, for values in `[-2^63, -1]` and for `2^64`, which
the range tests let through; such requests are controls. A value of exactly `2^63` converts to
`long long` as `INT64_MIN`. Evidence: `any-convert-*` and `control-any-convert-*`.

## Property grid classes need their .cpp files

Each `PGPROPERTY_*`, `PG_*_EDITOR` and `PG_CELL_RENDERER` has an out-of-line virtual function, so
its vtable is emitted only with `pg_properties.cpp` / `pg_editors.cpp` / `pg_cell_renderer.cpp`.
The first two need `EDA_DRAW_FRAME` and the units/editor machinery; `pg_cell_renderer.cpp` needs
the colour swatch rendering and `PGPROPERTY_COLOR4D`'s RTTI, so its link closure reaches the
property-grid implementation too. The present shared oracle compiles none of them, so their inline
bodies are unit-tested only until unit common.properties.application.ui.p001 provides those files
and the oracle's reference closure is extended to them (a limit of the current harness, not an
impossible one).

`PGPROPERTY_COLORENUM::SetColorFunc` accepts an empty `std::function`, and `GetColor` then throws
`std::bad_function_call`; the port keeps that branch (`set_color_func(None)`, then
`PropertyError::BadFunctionCall`), unit-tested with the nonempty replacements.
