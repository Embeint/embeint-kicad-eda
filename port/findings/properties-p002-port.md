# include/properties header port (include.properties.application.ui.p002)

Location: `include/properties/property_mgr.h`, `property_validators.h`, `std_optional_variants.h`
at pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`; Rust `rust/kicad-properties`.

## TYPE_ID values are libstdc++ name hashes

Trigger: any `TYPE_HASH( T )`. On the reference it is `std::_Hash_bytes` (64-bit MurmurHash2,
seed `0xc70f6907`) of the Itanium type-info name without libstdc++'s internal-linkage `'*'`.
Evidence: 31 `type-name-*` and 180 `hash-*` cases compare exactly with the oracle (GCC 13.3).
Consequence for later units: anything ordered by `TYPE_ID` (the `std::unordered_map` members of
`PROPERTY_MANAGER`, iterated by `GetAllClasses` and `Rebuild`) follows these values and
libstdc++'s bucket order. Other compilers give other values; not modelled.

## Address-ordered property containers

`CLASS_DESC::m_displayOrder` is a `std::map<PROPERTY_BASE*, int>` and `rebuild()` sorts
`m_allProperties` by pointer value, so their order is heap-address order. The Rust shape uses a
manager-owned arena (`PropertyId`); the unit porting `property_mgr.cpp` must state how it
reproduces or classifies that order. Confirmation state: observation from the source only.

## wxAny value-type classes

`CheckType<int>()` is true for every signed integer width and `CheckType<double>()` for `float`
(wx 3.2 shares one value type per class and stores the base type), so `RangeIntValidator` accepts
a `long` and truncates it with `As<int>()`, and `PositiveRatioValidator` accepts a `float`
without asserting. Evidence: the `range-int-*`, `positive-int-*` and `positive-ratio-*` cases.
`As<T>()` of another class reads the buffer as `T` after `wxFAIL_MSG`; such inputs are controls.

## Reference behaviour worth noting (not a defect claim)

`VALIDATION_ERROR_TOO_LARGE/TOO_SMALL::Format` passes `DataType` only to decide `addUnit`;
`StringFromValue` always gets its default `EDA_DATA_TYPE::DISTANCE`, so an `AREA` limit is
formatted as a distance. The port keeps this; the oracle's `error-format-*` results record it.
