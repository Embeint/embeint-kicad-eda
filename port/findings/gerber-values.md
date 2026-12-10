# GerbView aperture values, drill defaults and diff construction

Unit `gerbview.application.pure.p001` owns 24 definitions at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. The remaining inventoried
headers contain declarations rather than owned bodies. This unit does not port
the Gerber evaluator, aperture geometry, file parser, renderer or diff algorithm.

| Owned definitions | Implemented behavior and successful observations | Remaining boundary |
|---|---|---|
| AM_PARAM GetIndex/SetIndex (2) | Signed stored index, unsigned return conversion; default -1 and extreme signed inputs; sequential assignments | Genuine source constructor is a minimum coport, not expression parsing/evaluation |
| AM_PARAM_EVAL two constructors and six getters/queries (8) | Operator construction initializes +0; numerical construction sets NOP; GetType/GetOperator preserve the same type; IsOperator means every non-NOP; both priority overloads recognize ADD/SUB, MUL/DIV and parentheses separately | No expression execution is implied |
| AM_PARAM_ITEM two constructors and seven getters/queries/setter (9) | Double constructor initializes integer index zero; integer constructor initializes +0; SetValue preserves type/index; unsigned index, four arithmetic operators, two operand types and deferred PUSHPARM classification | Setter does not promote or reinterpret the entry |
| AM_PRIMITIVE construction/destruction (2) | Actual default AMP_UNKNOWN and explicit IDs, units, zero local level, initially empty owned parameters; populated vectors and concrete destruction | Exposure evaluation and shape conversion retain their original owners |
| EXCELLON_DEFAULTS construction/reset (2) | Inch/leading-zero defaults, mm 3:3 and inch 2:4; every dirty field is reset; repeated reset preserves defaults | This supplies missing-file defaults, not the Excellon file parser |
| GERBER_DIFF_RESULT constructor (1) | All eight binary64 area/percentage words +0; three independently constructed canonical empty polygon sets | Boolean diff, alignment and formatting remain unported here |

The portable crate reuses `kicad_math::shape_poly_set::ShapePolySet` for all
three diff fields, including the previously accepted minimum native constructor
coport. No alternative polygon storage, tolerance or new third-party dependency
is introduced. Cargo lock additions contain only the two local packages.
The implementation resides in `kicad_gerber_values::values`; crate-root exports
provide the same types without duplicating their storage or behavior.

The complete unchanged `gerbview/am_param.cpp` is compiled separately to obtain
the genuine `AM_PARAM::AM_PARAM` constructor; uncalled source functions remain in
the original translation unit and are discarded at link time. Its canonical Rust
minimum coport stores index -1 and an empty parameter stack. Its owner
`gerbview.application.ui.p001` retains all original function identities and status;
the constructor coport does not claim any parser/evaluator/render acceptance.
The native adapter includes the real pinned headers and invokes their actual
constructors and inline methods. It does not substitute a native class, redefine
private access or amalgamate the adapter with protocol/main.

`parm_item_type` and `AM_PRIMITIVE_ID` have no fixed underlying type. Their defined
C++ value ranges are respectively `[0,15]` and `[-32,31]`, including unnamed values.
The native adapter rejects only values outside these ranges before casting.
The portable typed wrappers preserve the same full domains. Separate controls
retain the source-undefined casts without executing them. In particular, the
evaluation-entry IsOperator and item-entry IsOperator contracts differ and are
both tested across every defined enum value.

Binary64 values are transported as exact 16-digit lowercase hexadecimal words.
No arithmetic, float-to-integer conversion, NaN quieting/canonicalization or
signed-zero replacement is added. The generated corpus covers both signs, every
exponent and zero/one/all-one mantissas, plus payloads and repeated SetValue calls.
Signed indices retain the native modulo-2^32 unsigned observation.

The corpus contains 13,273 successful public programs and 12 separate undefined
enum controls. Raw shape/type/envelope controls and fresh followups retain literal
JSON integer -0 on every exposed integer path. The driver bounds each caller-owned
parameter/value sequence to 128 entries. Portable constructors allocate no
caller-sized storage themselves; vectors and copies remain caller-owned.

The complete stream has 13,409 requests: 13,337 exact successful results and 72
exact refusals, zero failures or dependency deferrals. Genuine native C++, Windows
release Rust, Linux Rust and import-free wasm agree. All seven semantic API tests
pass on current Rust and exact MSRV1.85; fmt, Clippy and three corpus conservation
tests pass. The full diagnostic native suite passed all 108 initially registered
CTest entries. The subsequently registered 109th test passed separately, rejecting
44 closure mutations. The audit binds 1,536 pinned files and 461 compilation entries.
Shared CI retains 117 workflow specifications and 984 source steps, including all
975 accepted steps, with 605 execution steps reusing the main native build and
retaining the existing accepted-base/specialized build exceptions.

Fresh live propose, bless and strict check create a genuinely new baseline on
accepted base `ac609abea7c76bf8747b83fad0dbbe2dde3e4c36`; all 13,273 native/Rust
replies match before the golden is written. Initial evidence and the first replay
remain immutable. A module-only organization change to satisfy the unit schema
keeps all public APIs and output bytes unchanged; a fresh final complete replay,
MSRV tests, wasm execution and strict golden check verify it without rewriting
the initial evidence or any previous corpus/golden bytes.

The independent integration review found a P2 at `d4ca2ee7`: changing only
`port/oracle/gerber_values_profile.json` did not select the ordinary live consumer.
The unconditional native closure CTest reads that profile through its overlay
argument, which the consumer derivation does not follow. The consumer now lists
the exact profile in its catalog `extra_paths`, and the shared workflow admits
the file. A production-planner invocation selects only `gerber-values` for that
profile-only change against `rust`. A regression checks workflow admission,
actual derived planner inputs, wrong-branch rejection and a backup-file negative
control. All 28 planner tests and all 47 filters pass. This correction changes
only routing, its regression and this finding; all reviewed source, executable
inputs, cases, goldens and initial evidence remain byte-identical.

The first hosted run `48468738338` at `97d57992` stopped before comparisons:
`gerber-values-reference` lacked the pinned JSON include directory required by
`am_param.h -> dcode.h -> color4d.h -> nlohmann/json_fwd.hpp`. A distribution JSON
installation had masked this missing target dependency in the diagnostic build.
The reference library now links `nlohmann_json` publicly. The closure check
requires the pinned JSON include directory and actual pinned `json_fwd.hpp`
dependency for both the constructor and adapter objects. Four new mutations
exercise the two missing include paths and two missing actual-header bindings,
bringing the closure controls to 48. The updated audit rejects the original real
constructor command, and the corrected native rebuild, input controls, full
13,409-request replay and strict golden check pass. Every input, result and
immutable initial evidence entry remains unchanged. Full new-head hosted
qualification is still required.

Local native evidence uses the genuine audited shared CMake binary with GCC13.3,
strict floating flags, local glibc 2.43 and wx 3.2.9. It is diagnostic evidence,
distinct from the required final-head hosted GCC13.3/glibc2.39/wx3.2.4 run.
Independent source/integration review and exact-head hosted qualification remain
required before marking ready. The computed merge tree must equal the reviewed
and hosted-tested tree. Goldens may be created only after fresh live exact
comparison; no mismatch or older input/result is to be replaced or blessed.
