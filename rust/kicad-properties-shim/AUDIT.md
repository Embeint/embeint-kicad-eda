# include/properties header port audit

Unit `include.properties.application.ui.p002`: `include/properties/property_mgr.h` (451 lines),
`property_validators.h` (172) and `std_optional_variants.h` (94) at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. It is ported in the new portable crate
`kicad-properties` (`kicad_properties`), in `rust/kicad-properties/src/`.

## Owned bodies

| Upstream | Rust | Body | Evidence |
| --- | --- | --- | --- |
| `PROPERTY_MANAGER::Instance()` | `PropertyManagerSlot::instance` | function-local static: constructed once, the same object after | `instance-*` (8: identity and the calls' deltas, relative to the registry baseline) compared |
| `PROPERTY_MANAGER()` (private) | `PropertyManager::new` | `m_dirty( false )`, `m_managedCommit( nullptr )`, `m_nextListenerHandle = 0`, empty maps | read through accessors; `bootstrap-instance-*` (8) compared against `oracle-properties-bootstrap` (`compare_bootstrap.py`) |
| `void* TypeCast( void*, TYPE_ID, TYPE_ID ) const` | `PropertyManager::type_cast_mut` | forwards to the const `TypeCast` (deferred) | `type-cast-*` (30) deferred; the reply also states `base_registered` (`has_class`) |
| `PROPERTY_LISTENER_SUBSCRIPTION()` | `PropertyListenerSubscription::new` | `m_type = 0`, `m_handle = 0` | `subscription-*` (83) compared |
| `PROPERTY_LISTENER_SUBSCRIPTION( TYPE_ID, HANDLE )` | `with_handle` | stores both | compared |
| `PROPERTY_LISTENER_SUBSCRIPTION( && )` | `move_from` | copies both, clears only `aOther.m_handle` | compared |
| `VALIDATION_ERROR_TOO_LARGE<T>( aActual, aMaximum, aType = DISTANCE )` | `ValidationErrorTooLarge::{new, with_type}` | stores the three members | `error-*` (160) compared |
| `VALIDATION_ERROR_TOO_SMALL<T>( ... )` | `ValidationErrorTooSmall::{new, with_type}` | as above | compared |
| `VALIDATION_ERROR_TOO_LARGE/SMALL<T>::Format` | `ValidationError::format` | `addUnit = DataType != UNITLESS`; `aUnits->StringFromValue( limit, addUnit )` with the default `DISTANCE`; `wxString::Format` of the message | `error-format-*` (780) deferred at `UNITS_PROVIDER`'s constructor; null `aUnits` is a control |
| `VALIDATION_ERROR_MSG( const wxString& )`, `Format` | `ValidationErrorMsg::{new, format}` | copy; `return Message;` (`aUnits` unread, so null is defined) | `error-msg-*` 12 compared, 6 deferred (provider) |
| `RangeIntValidator<Min, Max>` | `range_int_validator{,_with}::<MIN, MAX>` | assertion, `int` / `std::optional<int>` reading, `> Max` before `< Min` | `range-int-*` (1412) compared, ten instantiations |
| `PositiveIntValidator` | `positive_int_validator{,_with}` | as above, `< 0` | `positive-int-*` (130) compared |
| `PositiveRatioValidator` | `positive_ratio_validator{,_with}` | assertion, `As<double>`, `> 1.0` then `< 0.0`, `UNITLESS` errors | `positive-ratio-*` (124) compared; non-double values are controls |
| `STD_OPTIONAL_INT/DOUBLE_VARIANT_DATA::GetType`, `GetAsAny`, `OptValue`, `VariantDataFactory` | `StdOptional*VariantData::{get_type, get_as_any, opt_value, variant_data_factory}` | literal type names; `*aAny = m_value; return true;`; `new ...( aAny.As<std::optional<T>>() )` | `optional-variant-*` (21), `variant-factory-*` (13) deferred at the constructors |

The assertions are `wxASSERT_MSG` at `property_validators.h` lines 107 (`RangeIntValidator`),
134 (`PositiveIntValidator`) and 159 (`PositiveRatioValidator`); the condition text, function
and message of every `wxOnAssert` call are compared.

## TYPE_ID

`TYPE_HASH( T )` is `typeid( T ).hash_code()`. On the reference (GCC 13.3, libstdc++, x86-64
Linux, `__GXX_MERGED_TYPEINFO_NAMES` 0) that is `std::_Hash_bytes( name(), strlen( name() ),
0xc70f6907 )`, 64-bit MurmurHash2 over the Itanium type-info name, with libstdc++'s `'*'` prefix
(internal linkage) skipped by `name()`. `type_id::hash_bytes` ports `_Hash_bytes` (all eight tail
lengths), `type_id::hash_code` applies it to a stored name, and `KicadType::TYPE_INFO_NAME` gives
each Rust stand-in its C++ name so `type_hash::<T>()` is `TYPE_HASH( T )`. Evidence: 31
`type-name-*` cases (the compiler's `name()` and `hash_code()` of classes, templates, pointers to
incomplete types, fundamentals, `std::optional`, wx types and an anonymous-namespace type) and
180 `hash-bytes-*`/`hash-class-*` cases (lengths 0 to 256, four seeds, 38 KiCad class names)
compare exactly. `TYPE_ID` is `u64`, so wasm32 computes the same values. Values on other C++
implementations are implementation-defined and not modelled.

## Registry baseline

The shared oracle keeps KiCad's static initialisers and links the pinned `common/eda_item.cpp`,
which registers `EDA_ITEM` with the singleton, so `instance`, `subscription` and `type_cast` run
in forked children of the initialised oracle and report only request-local effects and named
lookups; the absolute constructor state is the `bootstrap_instance` requests, compared against
the separate bootstrap executable. Rust gives every request its own `PropertyManagerSlot`. See
`port/findings/properties-baseline-harness.md`.

## Rust shape of the registry

See the `property_mgr` module documentation: the host owns the singleton storage; types are
identified by the reference's `TYPE_ID`; `CLASS_DESC::m_bases` becomes base `TypeId`s resolved
through the manager's map; properties live in a manager-owned arena addressed by `PropertyId`
(the `PROPERTY_BASE*` identity, whose address order the reference's `std::map<PROPERTY_BASE*,
int>` and sorted `m_allProperties` expose); `TypeCast`'s `void*` is a host `ObjectRef` and a
converter maps handles; listeners and availability functors are boxed closures. The
`std::unordered_map<TYPE_ID, ...>` iteration order (libstdc++ buckets under the identity hash)
is left to the unit that ports `GetAllClasses` and `Rebuild`.

## Deferrals

`common.properties.application.ui.p002`: every member defined in `property_mgr.cpp` and
`std_optional_variants.cpp` (listed in the unit notes). Reached by the corpus: the subscription's
move assignment and `reset` (31 cases), both `TypeCast`s (30), the variant constructors (34).
`include.application.ui.p013`: `UNITS_PROVIDER`'s constructor (786). The oracle runs the genuine
pinned definitions for all of them (`properties-reference`), so each deferral is recorded
against a real reference result. The current corpus does not observe the subscription destructor:
the oracle's `RunSubscription` keeps the subscriptions in an automatic `std::deque`, so their genuine
destructors do run on return (`port/oracle/shims/properties_p002.cpp`), but only after the snapshot
is taken, and no program registers a listener, so `UnregisterListener` finds nothing. Rust drops its
vector with no `Drop`/unregistration effect. The destructor (in property_mgr.cpp,
`common.properties.application.ui.p002`) and its unregistration effect remain a lifecycle gap for
that unit, which must test a successful unregistration.

## Undefined inputs (controls)

`wxAny::As<T>` of a value of another value type calls `wxFAIL_MSG` and reads the buffer as `T`,
so `PositiveRatioValidator` on anything but a `float`/`double` (79) and `VariantDataFactory` on
anything but its `std::optional<T>` (233) are refused, as is `Format` of a limit error through a
null `UNITS_PROVIDER*` (4). `RangeIntValidator` and `PositiveIntValidator` on other types are
defined (the assertion's handler returns and `val` stays 0) and are compared. 72 malformed
requests cover every refusal message. Both programs read a request completely before running it.

## Commands

```text
python3 rust/kicad-properties-shim/generate_cases.py --check
cargo clippy --locked -p kicad-properties -p kicad-properties-shim --all-targets -- -D warnings
cargo test --locked -p kicad-properties -p kicad-properties-shim
kicad-difftest compare --partial --unit include.properties.application.ui.p002 ...
python3 rust/kicad-properties-shim/compare_controls.py --oracle ... --rust ...
```
