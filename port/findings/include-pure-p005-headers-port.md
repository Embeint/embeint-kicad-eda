# include/ pure header port p005 (include.application.pure.p005)

Location: `include/navlib_safe_init.h`, `newstroke_font.h`, `notifications_manager.h`,
`occ_failure_message.h`, `origin_transforms.h`, `panel_text_variables.h`, `paths.h`,
`pcb_display_options.h`, `pcb_screen.h`, `policy_keys.h`, `progress_reporter.h`,
`project_pcb.h`, `property_holder.h`, `pth_hole_size.h`, `ptree.h`, `r_divider_solver.h` and
`refdes_utils.h` at pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`; Rust
`rust/kicad-include-pure-p005`, adapters `rust/kicad-include-pure-p005-shim` and
`port/oracle/shims/include_pure_p005.cpp`, probe `port/oracle/reference/include_pure_p005_probe.cpp`.

The unit has its own crate (not `rust/kicad-include-pure`, which the sibling unit
`include.application.pure.p003` creates in a PR still open) so the two land without conflicts.

## PROPERTY_HOLDER needs libstdc++'s unordered_map

`PROPERTY_HOLDER::GetKeys()` returns the keys in `std::unordered_map<std::string, std::any>`
iteration order, so a faithful port has to reproduce libstdc++ 13.3's hash table, not just its
contents. `src/std_hashtable.rs` follows `bits/hashtable.h` step for step: the cached-hash node
list (`std::hash<std::string>` is not a fast hash), bucket entries pointing at the node before
the bucket's first node, front-of-bucket insertion, `_M_rehash_aux` relinking, `_M_erase` and
`_M_remove_bucket_begin`, and `_Prime_rehash_policy` (`_M_need_rehash`, `_M_next_bkt` with
`__fast_bkt` and the 64-bit `__prime_list`, read from GCC 13.3's `hashtable_c++0x.cc` and
`hashtable-aux.cc`). Observable consequences the corpus compares (the bucket count through a
member pointer named in an explicit instantiation, so the header is unchanged):

- a default-constructed holder has one bucket; the first insertion rehashes to 13 buckets
  (`max( 1, 11 )`, then `_M_next_bkt( 12 )`), and 300 insertions pass 29, 59, 127, 257 and 541;
- `Clear()` keeps the bucket count and the policy state;
- copy construction and copy assignment copy the bucket count and keep the source's order;
- move construction and move assignment leave the source with one bucket and
  `_M_next_resize = 0`, so the moved-from holder (still valid: its magic is set by every
  constructor) rehashes to 13 again on its next insertion;
- `find` and `erase( key )` scan linearly at 20 elements or fewer and hash above that; the
  found node is the same, which the 300-key `property-growth` case checks on both sides of the
  threshold.

`std::any` is modelled with libstdc++'s type check (`_Manager<T>::_S_manage` or
`type() == typeid( T )`, with `type_info::operator==`'s `'*'` rule). `SetProperty( key, "text" )`
stores a `const char*` (`PKc`), and a `std::any` argument replaces the stored `std::any`
instead of nesting, so an empty `std::any` gives `type()` = `typeid( void )` and
`HasPropertyOfType<void>` true. Both are public cases.

## Copies of the stored value

The accessors copy and move the value type as GCC 13.3 compiles them (C++20), and the port makes
the same copies (`CopyConstructible::copy`, whose error propagates):

- `SetProperty( key, T&& )` with an rvalue: `any::operator=( T&& )` move-constructs the value
  into a new `std::any` and transfers it; no copy. The port takes the value by move.
- `GetProperty<T>`: `any_cast<T>( const any& )` is `static_cast<T>( *__p )`, one copy into a
  prvalue; the returned `std::optional<T>` is constructed from it through `optional( U&& )`, a
  move that no elision rule permits removing.
- `GetPropertyOr`: `auto aValue = GetProperty<T>( aKey )` is elided, and `return *aValue;`
  copies again. `*aValue` is not an id-expression, so it is neither implicitly moved nor
  NRVO-eligible: two copies when the key holds a `T`. The default is `std::forward`ed (moved);
  a missing key or another type copies nothing. An earlier revision of the port returned
  `GetProperty`'s value directly and missed the second copy (independent review of
  `58d3c3b497`).
- `PROPERTY_MIXIN`'s `GetProperty` and `GetPropertyOr` return the holder's prvalue, which is
  guaranteed elision: the same copies as the holder.
- The holder's copy constructor and copy assignment copy each stored value once (`_M_assign`
  with `_AllocNode` or `_ReuseOrAllocNode`, which destroys and copy-constructs the reused
  node's pair); its moves transfer the nodes. `GetKeys`, `GetPropertyType`, `HasProperty` and
  `HasPropertyOfType` copy no value.

The moves are not modelled: they have no observable effect for the types the port supports
(scalars, `std::string`, `const char*`, `std::any` and values with a defaulted move
constructor). Three public cases (`property-copies-holder`, `property-copies-mixin` and
`property-copies-any`) store a value whose copy constructor increments a counter of the request
(the adapters' `COUNTED` and `Counted`) and read it after every `GetProperty` and
`GetPropertyOr` (found, missing, other type) through the holder, the mixin directly and both
`GetPropertyHolder()` overloads, inside a `std::any`, and after copies, copy assignments and
moves.

## Undefined evaluations

- `ORIGIN_TRANSFORMS`'s protected static templates on `int` and `long long`: a signed overflow of
  `displayValue -= aUserOrigin` / `internalValue += aUserOrigin`, or the negation of the most
  negative value. The adapter checks before evaluating; Rust uses checked arithmetic. `double`
  has no undefined input (NaN signs flip on negation, `-0.0` is never negated).
- `PROPERTY_HOLDER::SafeCast` reads `m_magic` through the pointer it is given. With a deleted
  holder (the use-after-free the magic is meant to catch) or a pointer to anything that is not a
  live holder, that read is undefined; the port's `SafeCast` takes a live holder or none, and
  the corpus refuses steps on deleted objects. `SafeCast`/`SafeDelete( void* )` of a
  `PROPERTY_MIXIN` read and delete it as another type, and `SafeDelete` of a mixin's holder
  deletes a subobject; both are refused. Consequently `IsValid()` is always true in a defined
  program and the "invalid" branches of every member are ported but unreachable.

## Default arguments

The default arguments of `NOTIFICATIONS_MANAGER::CreateOrUpdate`, `PATHS::GetStockDataPath`,
`EnsurePathExists`, `CalculateUserSettingsPath` and `PROJECT_PCB::Get3DCacheManager` belong to
this unit, their bodies to other units. The probe compiles the three headers with the class
names renamed (`INCLUDE_PURE_P005_*`) and defines recording bodies of the renamed classes only,
so the call with omitted arguments shows the values the declarations supply; the live workflow
checks with `nm` that no genuine symbol of those classes is defined. Rust provides each as a
trait method calling the full overload, with a production implementation that defers.

## PCB_DISPLAY_OPTIONS

`pcb_display_options.h` includes `project/board_project_settings.h`, which includes
`<glm/glm.hpp>` and `io/idf/idf_settings.h` (under `common/`); neither is in the reference
environment. The constructor only stores three enumerations of that header, so CMake copies
their definitions byte for byte from the pinned header at configure time (a regular expression
that must match each exactly once, else configuration fails) and the probe defines the header's
include guard before including `pcb_display_options.h` unchanged. The enumerations are minimum
co-ports in Rust, recorded in the owner `include.project.application.ui.p001`.

The review of `58d3c3b497` suggested installing `libglm-dev` and including the genuine
`board_project_settings.h`. The probe is compiled into the shared `kicad-oracle`, so every live
workflow that builds it would need the package, and the header also needs `common/` on the
include path; the byte-for-byte extraction is kept.

## POLICY_CURL_SSL_REVOKE ownership

The enumeration was a minimum co-port in `kicad_kiplatform::policy` for
`libs.kiplatform.include.kiplatform.application.thin.replacement.p001`. It now lives in
`kicad_include_pure_p005::policy_keys`; `kicad-kiplatform` depends on this crate, re-exports the
type and keeps its `FromPolicyUInt` impl. The kiplatform policy header unit's corpus was rerun
against its golden with the rewired crate. The `POLICY_KEY_*` macros have no Rust caller there
(they are literal corpus keys of the Python generators).

## COORD_TYPES_T ownership

`kicad-properties` (units `include.properties.application.ui.p001` and `p002`, merged in batch 5)
held its own copy of `ORIGIN_TRANSFORMS::COORD_TYPES_T` as `property::CoordType(u8)`, not
recorded as a co-port. It now re-exports `kicad_include_pure_p005::origin_transforms::CoordTypes`
under the same name: same enumerators, same value range 0 to 7 (refused outside it). The p001
shim's two constructions use `try_new` on values it already bounds to 7, and `value()` now gives
an `i32`, which encodes to the same JSON number. Both units' corpora were rerun against the
oracle.

## Results

Local comparison (WSL, extracted g++-13 13.3.0, hosted `GLIBC_TUNABLES`, local glibc 2.43 and
wx 3.2.9; hosted CI uses glibc 2.39 / wx 3.2.4):

| Family | Cases | Outcome |
| --- | --- | --- |
| `origin_static` | 283 | exact |
| `property` | 58 | exact |
| `origin` (recording host) | 48 | exact |
| `r_divider_eq` | 33 | exact |
| `default_args` | 14 | exact |
| `progress` | 10 | exact |
| `pth_standard` | 8 | exact |
| `constants`, `defaults` | 2 | exact |
| `origin` (base class) | 12 | deferred to `common.application.ui.p029` |

468 cases, 456 compared exactly, 12 deferred, 0 failures. 93 controls refused identically by
both programs: 30 `origin_static` overflows and 11 undefined property steps, and 52 malformed
requests. The first 465 cases and 91 controls are those of the first revision, byte for byte. Import-free wasm32 replays every case and control. The unit is partial (the base
`ORIGIN_TRANSFORMS` bodies are reached), so there is no golden.

## Limits

- `occ_failure_message.h` needs OpenCASCADE headers, absent from the reference environment:
  both version branches are ported, neither is compared.
- `pcb_screen.h` (via `base_screen.h`/`board_item.h`) and `panel_text_variables.h` (the
  generated dialog base) are not compiled by the oracle; neither has an inline body.
- `KICAD_PATH_STR`'s macOS/Windows branch is ported, not compared (the oracle is wxGTK).
- The recording hosts for `ORIGIN_TRANSFORMS`, `PROGRESS_REPORTER` and `PTH_HOLE_SIZE_STANDARD`
  stand in for subclasses: they compare the headers' template bodies, virtual dispatch and
  defaulted destructors, not any production subclass.
- A refused allocation is reported as `std::bad_alloc`; the state a C++ allocation failure leaves
  behind (for example a copy assignment that throws part way) is not modelled.
