# include.application.pure.p003 header port

Unit `include.application.pure.p003` (`include/frame_type.h`, `gal_display_options_common.h`,
`gr_basic.h`, `hash_eda.h`, `hashtables.h`, `hotkeys_basic.h`, `i18n_utility.h`, `id.h`,
`import_export.h`, `increment.h`, `item_realignment.h`, `json_common.h`, `json_conversions.h`,
`json_schema_validator.h`, `ki_any.h`; pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`), ported into
the new portable crate `kicad-include-pure`. The evidence table is in
`rust/kicad-include-pure-shim/AUDIT.md`.

## The only undefined evaluations

The header bodies evaluate integer and bit operations that are defined for every input
(`GR_DRAWMODE` has the fixed underlying type `unsigned int`, so `operator~`, `|` and `&` through
`int` are modular conversions; `KiHashCombine` and `fnv_1a` are unsigned `size_t` arithmetic).
Two evaluations reachable from the requests are undefined for some inputs, and both programs
refuse them with `undefined include operation`:

- A `static_cast` of an `int` outside the values of an unscoped enumeration without a fixed
  underlying type: `FRAME_T` (enumerators 0..77, values 0..127), `main_id` (5999..10558,
  values 0..16383), `HASH_FLAGS` (0..255), `GRLineStypeType` (0..3), `HOTKEY_ACTION_TYPE`
  (0..1), and wxWidgets 3.2's `wxPenStyle` (-1..116, values -128..127) passed to a `gr_basic.h`
  function.
- An access outside its array by a member of `json_common.h`'s libc++ `std::char_traits<wxUniChar>`
  (`compare` and `find` read until a difference or `n` elements, `length` until a zero,
  `move`/`copy`/`assign` touch `n` elements, `move` none when the pointers are equal).

`generate_cases.py` classifies both from the request alone (`classify_char_traits` mirrors the
members' access pattern).

## Probes for preprocessor branches and default arguments

- `gr_basic.h` and `hotkeys_basic.h` give default arguments to functions defined in other units
  (`common/gr_basic.cpp`, `common/hotkeys_basic.cpp`). `reference/include_pure_p003_defaults.cpp`
  includes their dependencies first, renames only `GRSetColorPen`, `GRSetBrush`, `GRLine`,
  `KeyNameFromKeyCode` and `AddHotkeyName` while including the pinned headers, and defines
  recording bodies for the renamed functions. A call that omits arguments reports what the header
  supplied; the Rust side is the provided methods of `GrBasicApi` and `HotkeysApi` on a recording
  host. No genuine symbol of those functions is defined or linked.
- `reference/include_pure_p003_char_traits.cpp` compiles `import_export.h` with `COMPILING_DLL`
  (the adapter's own translation unit has the other branch), and compiles `json_common.h` with
  `_LIBCPP_VERSION` defined as `190102` for that header alone, after every header it includes, so
  the pinned libc++ branch (the `std::char_traits<wxUniChar>` specialisation) is compiled
  unchanged against libstdc++. GCC 13.3 accepts the specialisation's `constexpr` members (each has
  an argument, `n == 0`, for which it is a constant expression). libstdc++'s generic template
  would place the members in `__gnu_cxx::char_traits`, so the specialisation's symbols cannot
  collide with another translation unit's. This is a harness limit: an isolated GCC 13.3 /
  libstdc++ observation of the branch's member bodies, not a libc++ 19 build, so its typedefs,
  its integration with the rest of libc++ and libc++-side compiler acceptance are not qualified.
- `import_export.h`'s Windows and non-GCC branches (and the `#pragma message` of the latter) are
  ported as token text but not compared: the oracle is GCC on Linux.

## ki::any and libstdc++'s type_info

`ki::any` is libstdc++'s `std::any` with an extra `hash_code` comparison in `any_caster`. The
contained type selects `Manager_Internal` (in the buffer: a transfer move-constructs and destroys)
or `Manager_External` (on the heap: a transfer hands the pointer over), so the observable
behaviour is the sequence of the contained type's constructors and destructor. The oracle's
recording types (`SMALL` internal, `BIG` too large, `THROWING_MOVE` with a potentially throwing
move) log every one; a poisoned object throws from its copy constructor (and `THROWING_MOVE` from
its move constructor), which exercises the strong guarantees of the copy assignment,
`operator=( T&& )` and the throwing `emplace` (reset first, left empty).

`type()` and the `hash_code` path of `any_caster` read libstdc++'s `type_info`: on Linux GCC 13
does not merge type names, so `hash_code()` is `_Hash_bytes( name(), strlen( name() ), 0xc70f6907 )`.
The port carries the mangled names of the contained types and ports `_Hash_bytes`; the names and
hashes are compared (`typeid( void )` included).

The `hash_code` comparison is what lets a cast succeed on an object whose manager is another
module's instantiation of `Manager<T>` for the same type (a shared library built with hidden
visibility and `-Bsymbolic` has its own `m_manage_fn`, while `typeid( T ).hash_code()` is equal).
The Rust model keeps the two identities apart: `m_manager` is a `ManagerId`, the contained Rust
type together with the `Module` whose instantiation made the object (copies and transfers keep it;
`emplace` and `operator=( T&& )` install the caller's), while the access after `any_caster`
accepts is keyed on the Rust value type alone, so an object another module made for the same type
is returned with its value.

`any_caster` returns `Manager<U>::do_access( m_storage )`, a pointer; the pointer `any_cast` forms
returns it, and the reference and value forms then bind `*p` and, for the value forms, copy or
move from it. Forming and null-checking the pointer reads no object, so it is defined even when the
hash accepts an object of another type: distinct C++ types with equal hashes, such as two
translation units' anonymous-namespace `struct Probe { int value; }` (distinct types, the same
mangled name `N12_GLOBAL__N_15ProbeE`, since `name()` drops the leading `*`), where
`any_cast<Probe>( &produced ) != nullptr` is defined and true. The Rust model therefore separates
the cast from the access. A pointer cast yields an opaque `AnyPtr`/`AnyPtrMut`: it
reports the accepted (non-null) pointer and an `Address` for identity comparisons
(`Manager_Internal<U>` gives the buffer's address, `Manager_External<U>` the stored heap pointer)
without manufacturing a Rust reference. `AnyPtr::get`/`AnyPtrMut::get_mut` are the typed access
and return `UndefinedAccess` when the object is of another type, as do the value casts, whose
`static_cast<U>( *p )` copies or moves through the pointer; nothing is reinterpreted. The one cast
that is undefined by itself is `Manager_External<U>::do_access` on an object that lives in the
buffer (an internal-storage type accepted for an external-storage `U`): it reads
`m_storage.m_ptr`, whose storage the object reused, so the pointer cast is refused there. The
reference casts (`any_cast<const U&>`, `<U&>`, `<U&&>`) return `static_cast<U&>( *p )`, which binds
a `U` glvalue to the accepted object: when that object is of another class type the binding itself
is undefined, so they refuse at the cast and only return a pointer to a `U`.
The oracle compares the defined part: the second module also makes an any of its own
anonymous-namespace `Probe`, the adapter has another, and its `probe` pointer cast reports only
whether `any_cast<Probe>` returns `nullptr` (`any-module-probe`: non-null by the hash, through
`const any*` and `any*`, for copies too, and null once the slot holds another type or nothing).
No request reads a `Probe` (the `any-probe-*` controls are malformed requests), so the
undefined accesses are not reached and are covered, with the storage-mode combinations and the
addresses, by Rust unit tests only; the oracle does not compare pointer addresses.

The oracle builds such a second module as a harness construct:
`reference/include_pure_p003_any_module.cpp` includes the unchanged `ki_any.h` and is compiled
once with `-fvisibility=hidden -fvisibility-inlines-hidden`; CMake partially links its object with
`ld -r --force-group-allocation` (dissolving its COMDAT groups) and makes every hidden symbol local
with `objcopy --localize-hidden`, then archives it after every earlier archive in both
executables. Its manager functions (and its other template copies) are thus local to it and never
merged with the adapter's, the static equivalent of the reviewer's shared-library recipe, without
making the oracle binary depend on a library beside it. Its `Probe` has internal linkage, so its
RTTI and managers are local without the recipe. What stays global: its four `extern "C"` entry
points (make an `int`, `double`, `std::vector<int>` or `Probe` any), and libstdc++'s default-visibility weak RTTI for `std::vector<int>` and its base `std::_Vector_base<int>` (`typeinfo` and `typeinfo name`).
`--localize-hidden` localises only hidden symbols, and libstdc++ declares namespace `std` with
default visibility. Those are identical standard-library definitions which earlier objects of both
executables also make (the adapter's own `std::vector<int>` any among them); linked after them,
the module's weak copies select nothing, and `type_info` comparison, `name()` and `hash_code()`
read the same mangled name whichever copy is used. The adapter's `module` step moves
such an object into a slot, and `same_manager` compares two slots' private `m_manager` through the
object representation (its first member; `ki::any` has no accessor). The 24 `any-module-*` cases
cover every cast form against those objects (accepted by hash with the value, or null /
`bad_any_cast` for a different hash), the manager distinctness and its propagation; the appended
`any-module-probe` case covers the distinct-type acceptance described above.

## JSON_SCHEMA_VALIDATOR is deferred

Its constructors, `Validate` and `setRootSchema` are `common/json_schema_validator.cpp`
(`common.application.ui.p024`). The header owns only the defaulted destructor and `Validate`'s
default `aInitialUri = json_uri( "#" )`, reachable only through those members, so the 13
`schema_validator` cases defer in Rust. The oracle runs the genuine pinned
`common/json_schema_validator.cpp` over the pinned thirdparty `json_schema_validator` library
(new `json-schema-validator-reference` archive; `pin.py` exports both), with a recording error
handler: the cases become comparisons when p024 is ported. This is why the unit is `partial`.

## Harness note

The shared WSL host lacks `libpoppler-glib-dev`; local builds extracted it into the owned work
root and pointed the extracted `poppler-glib.pc` at that prefix (CMake rejects the package's
`/usr` include path otherwise). The hosted workflow installs the package.
