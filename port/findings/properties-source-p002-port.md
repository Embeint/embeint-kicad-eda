# common.properties.application.ui.p002 source audit

Pin: `4cf939778df04d2b747bb2c4714fc5014a7565c7`. Claim: PR #170, accepted
base `1b978f35ff2ab348a979addeb03dfd33517fb099`. All 43 owned definitions are
implemented; no owned deferral remains. Scope is the three assigned source ranges.

## Bodies and continuations

| Owned definitions | Rust implementation and retained behavior | Evidence |
| --- | --- | --- |
| Manager destruction; class construction, move and destruction | `property_mgr.rs`, `registry_storage.rs`: default state, empty group, stable identity handles, fallible storage; C++ reverse member/map destruction order, genuine class ownership released before host arena teardown; Rust moves transfer ownership without allocation | Bootstrap/header corpora; duplicate deletion; native one-body audit |
| `RegisterType`, `getClass`, `GetAllClasses` | Identity TYPE_ID hashing uses accepted Itanium/libstdc++ model and accepted `PrimeRehashPolicy`. Duplicate type asserts then retains first name. `getClass` does not dirty. `GetAllClasses` does not rebuild and inserts missing empty names, preserving bucket-chain order | `registered-name-*`, `all-inserts-*`, `type-registry-rehash-*` |
| `AddProperty`, `ReplaceProperty` | Exact-case own-property key, immediate duplicate deletion, existing identity returned, group/dirty mutation only on insertion; replacement recorded before add, including stale-cache continuation on duplicate | `duplicate-case-sensitive-*`, `replacement-duplicate-*`, `replace-*` |
| `CLASS_DESC::rebuild`, `collectPropsRecur`, `Rebuild` | Algorithm lives in descriptor traversal plus manager rebuild, preserving reversed base-property traversal, shared replacement/mask sets across siblings, repeated diamond pointers, pointer-rank sorting, source int/size_t display arithmetic, current-class-first group traversal and inherited-group cache quirk | Inheritance permutations, diamond/mask leakage, group-cache continuation, cycle controls with terminating-query continuations |
| Typed/object `GetProperty`, `GetProperties`; common dynamic properties | Dirty rebuild precedes class lookup; static lookup precedes virtual dynamic fetch; case-sensitive dynamic name intersection retains first object's pointers, duplicates/order and empty-set short circuit | Static/dynamic precedence and intersection case; original caller corpus; precise non-ASCII `CmpNoCase` host deferral |
| Display/group order getters | Missing class returns the shared empty logical map/list; existing metadata is lazily rebuilt | Unknown snapshots, inheritance/property snapshots |
| `TypeCast`, `AddTypeCast`, `InheritsAfter`, `IsOfType` | Same/unregistered base returns original pointer; registered direct converter precedes hierarchy fallback; inherited type yields original pointer; no transitive converter search. Self/multiple-base assertions retain their continuations. Recursive cycle is refused only if evaluation reaches the cycle before a successful return | Genuine TYPE_CAST<fixture base, item>, duplicate converter assertion, null and offset casts, negative searches, self/first-path terminating cycle cases, invalid downcast control |
| `Mask`, availability/writeability overrides and predicates | Exact owner/name mask; exact base-hash/name override; ordinary property callback runs first and false short circuits class insertion/override invocation; replacing overrides is allowed; empty function throws `bad_function_call` | 36 owner/base/false/true combinations, case-sensitive override, empty-function continuation |
| `PropertyChanged`, registration/unregistration and subscription destructor/reset/move assignment | Type then direct bases, not transitive ancestors; base list read AFTER class callbacks; managed commit read for EACH callback. Reentrant host callbacks may mutate other listener types, inheritance before base traversal and managed commit. Empty listener throws; reset/move/self-move preserve handles. Undefined iterator invalidation controls are separate from successful reentry | Reentrant native callback case; empty-listener throw/reset/resume; direct-base notification and commit programs; original subscription corpus |
| Commit handler constructor/destructor | Existing non-null commit throws exact runtime_error before mutation; null input is retained and permits another handler; destructor asserts on null then clears only when owning | Nested/non-null/null handler programs, subsequent notifications |
| Optional int/double default/value constructors and `Eq` | Defaults empty; exact optional copy; same dynamic class compares with native optional/IEEE equality, another data class returns false; NaN is unequal even to itself | Cross-class optional matrix, NaN/infinity/signed-zero, original factories/GetAsAny/property-set continuations |
| `KiWxAnyEquals` | Property HasChoices/get-as conversions short circuit in original order, including failed extraction then scalar fallthrough. `cmp<int>` precedes long and compares narrowed values; `cmp<float>` precedes double and compares narrowed values. Exact wxString/std::string/optional/angle/vector/box/COLOR4D/KIID/layer identity; unsupported pair false | All supported class pairs, narrow-width collisions, fixed-seed adjacent-double pairs, HasChoices conversion/UB controls and successful fallthroughs |

## Explicit host boundaries and honest limits

The portable crate has no unsafe, native I/O or mutable global state. The host owns
`PropertyManagerSlot`, `InspectableContext`, callback allocations and descriptor
pointer ranks. `insert_descriptor` is an explicit request-owned host arena seam;
registered descriptors transfer class ownership and duplicates are removed immediately.
Object dynamic descriptors are fixture state and are not registered by enumeration.
Unmodelled wx string locale/parsing/formatting calls keep the accepted exact owner
`include.properties.application.ui.p001`; these remain deferred, never blessed.
Missing locale/case folding calls carry their accepted actual owner; no source-body deferral is substituted.
Resource exhaustion is typed `PropertiesError::Alloc`. Recursive traversal is
bounded; cycles/invalidation that do not terminate in C++ are harness refusals,
with separately successful cycle/short-circuit/reentry continuations.

Optional factories return an owned data object to the host rather than allocating
an infallible Box in the portable crate. The host supplies reference-counted storage.
The existing header runner and property-set caller consume these actual constructors;
there is no source-unit self-deferral left. Existing header records/findings stay
immutable; this entry is their source-availability addendum.

## Genuine reference and fixture contract

The accepted `properties-reference` archive already compiled `property_mgr.cpp`
and `std_optional_variants.cpp`. This change adds `wx_any_utils.cpp` to that SAME
archive. Reference-only `common/kiid.cpp` supplies the fixture's required symbol
`KIID::KIID(const std::string&)`; no accepted oracle source/archive supplied KIID
constructors or `niluuid`, and no Rust KIID constructor/body is ported under this
claim. Valid explicit UUID strings construct genuine KIID values; byte identities
exercise the owned equality helper. Its pinned nil-UUID initialization is retained.

Each of those four source files compiles exactly once. The accepted CMake closure
names the same `libproperties-reference.a` twice (before and after the EDA_ITEM
whole archive); this earlier ordering is retained, with no second archive/body or
native symbol replacement. `properties_source_p002.cpp` is last in BOTH drivers,
registered after accepted adapters. The audit enforces source/archive identity,
last-object order and absence of replacement definitions; negative audit controls
exercise duplicate source, missing driver adapter and link-order/identity failures.
The existing IEC synthetic audit fixture was extended with the new required facts,
not patched to bypass them.

Registry requests and callback continuations run through `oracle::RunIsolated`.
The actual PROPERTY_MANAGER and ENUM_MAP static initializers are never cleared or
faked. Observations name only request classes/properties/listeners and their effects.
The Rust source fixture explicitly seeds the genuine shared baseline's EDA_ITEM
class identity/name for hash-table insertion effects; it makes no claim to port
EDA_ITEM construction or its Type property. No request asks for that unported
baseline property. The root/base/item types and dynamic lists are labeled fixture
entities; property/cast operations use genuine DUMMY_PROPERTY and TYPE_CAST bodies.

The allocator fixture sorts allocated storage BEFORE constructing each genuine
property, giving the host an explicit ascending pointer arena. No malloc-order
assumption, address randomization normalization or selected output sorting hides
pointer precedence. Raw COLOR4D channel assignments are labeled state fixtures,
not qualification of a channel constructor; equality still calls genuine COLOR4D.

## Exact owned inventory

1. `c:@F@KiWxAnyEquals#&1$@S@wxAny#S0_#*1$@S@PROPERTY_BASE#`
2. `c:@S@PROPERTY_COMMIT_HANDLER@F@PROPERTY_COMMIT_HANDLER#*$@S@COMMIT#`
3. `c:@S@PROPERTY_COMMIT_HANDLER@F@~PROPERTY_COMMIT_HANDLER#`
4. `c:@S@PROPERTY_LISTENER_SUBSCRIPTION@F@operator=#&&$@S@PROPERTY_LISTENER_SUBSCRIPTION#`
5. `c:@S@PROPERTY_LISTENER_SUBSCRIPTION@F@reset#`
6. `c:@S@PROPERTY_LISTENER_SUBSCRIPTION@F@~PROPERTY_LISTENER_SUBSCRIPTION#`
7. `c:@S@PROPERTY_MANAGER@F@AddProperty#*$@S@PROPERTY_BASE#&1$@S@wxString#`
8. `c:@S@PROPERTY_MANAGER@F@AddTypeCast#*$@S@TYPE_CAST_BASE#`
9. `c:@S@PROPERTY_MANAGER@F@GetAllClasses#`
10. `c:@S@PROPERTY_MANAGER@F@GetCommonDynamicProperties#&1$@N@std@S@vector>#*1$@S@INSPECTABLE#$@N@std@S@allocator>#S2_#1`
11. `c:@S@PROPERTY_MANAGER@F@GetDisplayOrder#l#1`
12. `c:@S@PROPERTY_MANAGER@F@GetGroupDisplayOrder#l#1`
13. `c:@S@PROPERTY_MANAGER@F@GetProperties#*1$@S@INSPECTABLE#1`
14. `c:@S@PROPERTY_MANAGER@F@GetProperties#l#1`
15. `c:@S@PROPERTY_MANAGER@F@GetProperty#*1$@S@INSPECTABLE#&1$@S@wxString#1`
16. `c:@S@PROPERTY_MANAGER@F@GetProperty#l#&1$@S@wxString#1`
17. `c:@S@PROPERTY_MANAGER@F@InheritsAfter#l#l#`
18. `c:@S@PROPERTY_MANAGER@F@IsAvailableFor#l#*$@S@PROPERTY_BASE#*$@S@INSPECTABLE#`
19. `c:@S@PROPERTY_MANAGER@F@IsOfType#l#l#1`
20. `c:@S@PROPERTY_MANAGER@F@IsWriteableFor#l#*$@S@PROPERTY_BASE#*$@S@INSPECTABLE#`
21. `c:@S@PROPERTY_MANAGER@F@Mask#l#l#&1$@S@wxString#`
22. `c:@S@PROPERTY_MANAGER@F@OverrideAvailability#l#l#&1$@S@wxString#$@N@std@S@function>#Fb(#*$@S@INSPECTABLE)#`
23. `c:@S@PROPERTY_MANAGER@F@OverrideWriteability#l#l#&1$@S@wxString#$@N@std@S@function>#Fb(#*$@S@INSPECTABLE)#`
24. `c:@S@PROPERTY_MANAGER@F@PropertyChanged#*$@S@INSPECTABLE#*$@S@PROPERTY_BASE#`
25. `c:@S@PROPERTY_MANAGER@F@Rebuild#`
26. `c:@S@PROPERTY_MANAGER@F@RegisterListener#l#$@N@std@S@function>#Fv(#*$@S@INSPECTABLE#*$@S@PROPERTY_BASE#*$@S@COMMIT)#`
27. `c:@S@PROPERTY_MANAGER@F@RegisterType#l#&1$@S@wxString#`
28. `c:@S@PROPERTY_MANAGER@F@ReplaceProperty#l#&1$@S@wxString#*$@S@PROPERTY_BASE#S0_#`
29. `c:@S@PROPERTY_MANAGER@F@TypeCast#*1v#l#l#1`
30. `c:@S@PROPERTY_MANAGER@F@UnregisterListener#l#l#`
31. `c:@S@PROPERTY_MANAGER@F@getClass#l#`
32. `c:@S@PROPERTY_MANAGER@F@~PROPERTY_MANAGER#`
33. `c:@S@PROPERTY_MANAGER@S@CLASS_DESC@F@CLASS_DESC#&&$@S@PROPERTY_MANAGER@S@CLASS_DESC#`
34. `c:@S@PROPERTY_MANAGER@S@CLASS_DESC@F@CLASS_DESC#l#`
35. `c:@S@PROPERTY_MANAGER@S@CLASS_DESC@F@collectPropsRecur#&$@N@std@S@vector>#*$@S@PROPERTY_BASE#$@N@std@S@allocator>#S2_#&$@N@std@S@set>#$@N@std@S@pair>#l#$@S@wxString#$@N@std@S@less>#S7_#$@N@std@S@allocator>#S7_#&$@N@std@S@map>#S2_#I#$@N@std@S@less>#S2_#$@N@std@S@allocator>#$@N@std@S@pair>#1S2_#I#S5_#1`
36. `c:@S@PROPERTY_MANAGER@S@CLASS_DESC@F@rebuild#`
37. `c:@S@PROPERTY_MANAGER@S@CLASS_DESC@F@~CLASS_DESC#`
38. `c:@S@STD_OPTIONAL_DOUBLE_VARIANT_DATA@F@Eq#&$@S@wxVariantData#1`
39. `c:@S@STD_OPTIONAL_DOUBLE_VARIANT_DATA@F@STD_OPTIONAL_DOUBLE_VARIANT_DATA#`
40. `c:@S@STD_OPTIONAL_DOUBLE_VARIANT_DATA@F@STD_OPTIONAL_DOUBLE_VARIANT_DATA#$@N@std@S@optional>#d#`
41. `c:@S@STD_OPTIONAL_INT_VARIANT_DATA@F@Eq#&$@S@wxVariantData#1`
42. `c:@S@STD_OPTIONAL_INT_VARIANT_DATA@F@STD_OPTIONAL_INT_VARIANT_DATA#`
43. `c:@S@STD_OPTIONAL_INT_VARIANT_DATA@F@STD_OPTIONAL_INT_VARIANT_DATA#$@N@std@S@optional>#I#`
