# Agent rules for the Rust port

Read this entire file, the root `AGENTS.md`, `CONTRIBUTING.md`,
`tools/live_schematic_mcp/AGENTS.md`, `rust/PORT_PLAN.md`, `rust/MCP.md` and
`rust/MCP_PARITY_PLAN.md` before working. The plan's method, oracles, phase gates,
external-code decisions and public-data rule govern this port. Read the owned
unit, its pinned upstream sources, fixtures and existing findings before editing.

## Scope and references

Port topic branches start from `rust` and PRs target `rust`. `main` continues the
product and native MCP work; upstream reaches `rust` through `main`. Never commit
to `master`, force-push shared branches, or regard an automatic merge as tested.
The root branch-rule documentation is maintained separately; do not change it
incidentally in a port PR. Do not send issues, comments, merge requests or any
other material to upstream KiCad on the user's behalf.

Use `port/pins.toml` as the canonical revision record and follow `port/README.md`
for west setup. solidcore is obtained at a full commit, never a moving branch.
Its commit's `solidcraft:` trailer identifies the SolidCraft source revision.
Fixes to solidcore originate in SolidCraft's `solidcore/` subtree and flow through
the mirror, not PRs to the standalone mirror. Such external publication requires
its own authorization. Do not edit ignored dependencies as a substitute for a
reviewed pin change. Prefer existing Rust crates over reimplementing libraries;
record dependencies and GPL-compatible licences.

The workflow is adapted from the pinned solidcore unit schema, porting checklist,
shims, goldens and progress generator. Its current tolerance and changed-result
correctness policies do not apply here. KiCad C++ remains the behavioural oracle.
Headless results must match exactly, byte for byte and bit for bit. Do not add a
tolerance, copy solidcore's `1e-9` rule, or silently replace a reference result with
a supposedly better result. Record a suspected reference defect for review; a
confirmed defect is not an automatic comparison exemption. Later UI/render
acceptance criteria require their own stated plan gate; they cannot weaken the
phase 0 unit comparison.

## Claims, ownership and records

Claim a unit with a scoped draft PR titled exactly `port: <unit>`. Search open
claims by symbols and paths as well as title. The earliest open overlapping claim
wins. State owned functions, edit paths, dependencies, evidence and remaining work
in the PR. Agree boundaries before changing another worker's functions or shared
interfaces; take independent work while that is unresolved. Do not reserve work
through edits to a central claim list.

Edit only owned `port/units/<id>.toml` records and implementation/runner files
agreed in the claim. The solidcore core schema is retained as top-level keys:
`id`, `upstream`, `rust_module`, `depends_on`, `soft_depends_on`, `est_lines`,
`layer`, `tests`, `status`, `claimed_by`, `claimed_at`, `notes`. The filename stem
equals `id`; tracked upstream paths are relative to the pinned KiCad tree.
Build-generated inputs use logical `@build/<build-relative-path>` locations,
resolved through `generated-sources.json` to committed `generated/sources/`
bytes with pinned generation provenance. These are explicitly not Git paths;
source hash checks, drift and site links must use that mapping. Port statuses
are `todo`, `claimed`, `partial`, `green`, and `blocked`. Tools read units in sorted
ID order. The extractor documents its extensions: `schema_version = 1`, `wx_class`
(`pure`, `thin-replacement`, `UI`), `source_category` (`application`, `generated`,
`thirdparty`), `functions` (clang USRs), `source_ranges` (inclusive 1-based
`path:start:end`) and `coverage_gaps` (paths). Preserve core fields and meanings;
document additional extensions with their owning tool. A claimed record requires
an owner and timestamp; green requires nonempty tests and no coverage gaps.

Run `python port/tools/validate_units.py` once the extractor is integrated. Default
validation can accept an honestly incomplete graph; `--require-complete` also
rejects incomplete WSL command processing or parsing. Preserve separate provenance
flags for inventory, parsing, compile database and all configurations. A Linux-only
graph has `all_configurations_complete = false`; `gate_complete` is the WSL
extractor completeness diagnostic, separate from the plan's phase 0 gate.
Uncompiled application sources remain accounted for by blocked records. Valid
TOML and a green pilot do not establish all-configuration completeness.

Each finding is a new `port/findings/<slug>.md`; each reference defect is a new
`port/upstream-issues/<slug>.md` with location, trigger, reproduction, evidence and
confirmation state. A merged record is immutable: add an addendum file for an
update. Never create shared append files such as `findings.md`, `upstream-issues.md`
or a shared registry/log. Cases and goldens are per unit. Generate progress from
the records; do not hand-edit generated reports or count stored goldens as current
CI evidence.

## Faithful implementation and deferrals

Port every upstream branch, default argument, parameter, special case, status and
operation order. Coordinates remain integer nanometres. Match the oracle's fixed
floating-point flags: `-ffp-contract=off`, no fast-math; preserve expression order
and avoid reassociation or explicit fused multiply-add that changes results.

A missing dependency call returns `Err(Unported { upstream, unit })` and carries
`// UNPORTED(<unit>): <C++ symbol>`. The tag names the actual owning unit. Never
fake a result, panic, or turn a failure into an empty/default success. The stub
replaces only the unavailable call: implement the upstream continuation and
surrounding algorithm too. Name any deliberately missing owned body or continuation
in the PR, even when existing fixtures cannot reach it.

`depends_on` units that are `green` or `partial` satisfy scheduling;
`soft_depends_on` and recorded cycle back-edges do not block a claim. This does not
make an unavailable function implemented: inspect the callee, use a real call
where available, and retain explicit deferrals elsewhere. Coordinate minimum type
co-ports with the owner and record their symbols and Rust paths in that unit's
notes. When wiring a dependency, find its `UNPORTED` callers, rerun them and add
cases that reach their previously blocked continuations.

A case reaching `Unported` is **deferred**, distinct from mismatches, harness
failures and legitimate upstream error statuses. A unit with passing non-deferred
cases and any deferred cases is `partial`, never `green`. All-deferred cases prove
no successful operation. `green` requires nonempty checked evidence and zero
deferrals or failures; it does not itself prove every branch has coverage. A
blocked gate is `blocked` with a per-entry finding and a concrete next step.

## Cases, protocol and goldens

Only public test data may enter the corpus, cases, goldens or site: `qa/data`, demos,
KiCad's official libraries at recorded pins, and fixed-seed generated cases. No
Embeint design or customer data is allowed. Keep tests on disposable projects.

Per-unit input is `port/cases/<id>.jsonl`; expected output is
`port/goldens/<id>.jsonl`. The shared shim protocol is one JSON object per line:

```json
{"unit":"<id>","case":"<case-id>","input":{}}
{"unit":"<id>","case":"<case-id>","result":{}}
{"unit":"<id>","case":"<case-id>","error":{"kind":"unported","upstream":"<C++ symbol>","unit":"<callee-id>"}}
```

The last two lines illustrate alternative replies. Keep stdout for protocol data
and diagnostics on stderr. Compare exact values, statuses, ordering and case
identities; no tolerance or dropping cases. Failure is distinct from deferral.

The shared oracle keeps KiCad's genuine static initialisers and links unchanged
reference sources such as `common/eda_item.cpp`, which register classes with
process-wide singletons (`PROPERTY_MANAGER`, `ENUM_MAP<T>`). A case that reaches
such a singleton observes its own effects relative to that initialised state:
identity, the deltas the request causes and the classes or properties it names,
never unrelated aggregate totals. Run such requests through
`oracle::RunIsolated` (`port/oracle/isolation.h`, a forked child of the
initialised oracle; a crashed child is a failure), and give the Rust shim a
request-owned registry seeded with the same baseline. Absolute construction
state belongs in a small separate executable linked only to the foundation
(`port/oracle/properties_baseline/`). Do not fake private constructors, patch
pinned classes or clear the live registry. See
`port/findings/properties-baseline-harness.md`.
Every case runs on the C++ oracle and Rust shim. Goldens follow successful exact
comparison. A golden proves unchanged output, not correctness or completeness.
Never bless a mismatch to make CI green. A justified golden change lists case IDs,
old and new values, the reference evidence and reason, with before/after pictures
where the result is visual. Never relax comparison or hide a broken case.

## Live workflow triggers

A unit's live workflow (`.github/workflows/rust-*-live.yml`) runs on a pull request
when the request changes one of the inputs the job builds, runs or reads.
`port/tools/check_live_triggers.py` derives each filter from the job and the
`rust-port` gate fails on drift. The inputs are:

- the workspace closure (`cargo metadata`) of every package the job names with
  `-p` or runs from `rust/target`, `kicad-difftest` included, plus
  `rust/Cargo.toml`, `rust/Cargo.lock` and `rust/vendor/**`;
- what those crates' sources pull in that cargo metadata does not report:
  `#[path = "..."]` modules and `include_str!`/`include_bytes!`/`include!`
  literals, from every target of a named package (tests, examples and benches,
  which `--all-targets` builds) and from `src/` and `build.rs` of its dependencies;
- every tracked file the job names (the scripts it runs, the files it reads,
  `unittest discover` modules, `rust/$shim/...` paths within its crates), what a
  tool it runs reads implicitly (`west update` reads `west.yml`), and what those
  scripts read or run in turn: Python imports from the script's directory,
  literal repository paths and joined path literals, and file names next to the
  script (comments and docstrings are not reads);
- for a job that runs `port/oracle/build.sh`, every shared file the oracle is
  built, registered, tested and driven through: `CMakeLists.txt`, `registry.cpp`,
  `registry.h`, `audit.py`, `build.sh`, `main.cpp`, `pin.py`, `prepare.py`,
  `protocol.*`, `verify_archive.py`, the harness self-tests and
  `port/oracle/.gitattributes`. These feed checks only the live jobs run
  (compiled object bindings, wrapper lists, optional-dependency branches, shared
  input validators), so no job leaves them to the gate;
- the unit's own oracle files: overlay files that name one of the job's units,
  files the job, its crates or its scripts name by path, their local includes,
  and `reference/` sources that include one of those headers. The shared harness
  scripts are not followed (they read every adapter): another unit's adapter is
  that unit's input, and the gate builds and compares every unit's corpus;
- for a job that runs a script replaying every unit's corpus (a Python script
  that names the case directory and globs `*.jsonl`, such as a cross-unit
  isolation replay through the base and new oracles), every case file,
  `port/cases/**`, and when the job builds the shared oracle, every adapter
  compiled into it, `port/oracle/**`. These globs are derived, not extras, and
  replace the case and overlay entries they cover. Such a replay compares only
  the requests the base checkout's corpus has, and skips a unit the base
  revision lacks: the base oracle has no adapter code for them, and the gate and
  that unit's own job compare them;
- both `.gitattributes` files, each unit's case, golden, golden evidence and
  unit record, and the workflow itself.

The shared-oracle batch follows local reusable `rust-*-check.yml` workflows when
deriving its filter. Its planner selects each member from that member's derived
inputs and explicit extras in `port/tools/shared_oracle_jobs.json`; preserve
branch admission and all comparisons, controls and wasm steps when migrating a
job. Compatible members use one audited binary from the same workflow run and
commit, with the producing attempt and checksum bound by job outputs. A failed
verification must fail, never silently rebuild or use another artifact. See
`port/oracle/README.md` for the transport contract and standalone manual runs.

Write a new unit's workflow with a `pull_request` `paths:` list naming at least
the workflow itself, then run `python port/tools/check_live_triggers.py --write`
to generate its filter. Keep an input the derivation cannot see as an extra entry
below the generated list, with a comment giving the reason; an extra must name
files, not glob over `port/oracle/`. `--triggered <base>` lists the live jobs a
branch runs. Every `apt-get update` and `install` uses `-o Acquire::Retries=5`.

## Portable code and architecture

Portable crates build for `wasm32-unknown-unknown`: no filesystem, sockets,
processes, threads or GUI types. Hosts supply I/O and execution. Use
`#![forbid(unsafe_code)]`; no `unwrap`, `expect`, `panic!`, `unreachable!`, `todo!`
or `unimplemented!` (each crate denies `clippy::unwrap_used`, `clippy::expect_used`,
`clippy::panic` and `clippy::unreachable`). Use checked arithmetic and input
bounds, typed errors and bounded input-driven recursion. Avoid panic-prone
indexing/allocation from untrusted counts. No global, mutable static or thread-local state. Results must be
deterministic, independent of clocks, addresses, hash iteration or earlier calls;
use stable ordering and fixed-seed generators. The same input must yield the same
native and wasm result. Do not apply portable restrictions to native harness/host
I/O by pretending that code is portable.

Engine commands own edits and undo. UI holds no document state and mutates only
through those commands. Preserve existing source comments unless directly affected;
add comments for nontrivial reasoning. No emojis. Never manually edit generated
files, including `_base.cpp/.h`; `.wxfb` edits must be resaved in wxFormBuilder.
Contributions are GPL-3.0-or-later and reused code must be compatible.

## Before marking ready

Keep the PR draft until these checks and a separate review are complete. Phase 0
foundation and infrastructure do not claim the three-pilot gate by themselves.

1. Audit every owned upstream function and branch, including code after deferred
   calls. List exact missing symbols/continuations and affected callers.
2. Check every default argument, dropped or hard-coded parameter, special case,
   return/status handling and mutation order against the pinned C++.
3. Ensure the runner constructs every actual kind/type the implementation branches
   on. Stand-ins and skipped/absent entities do not cover successful operations.
4. Check input contracts against the reference's defined domain. Exercise genuine
   successful results as well as errors/no-ops; do not broaden guards to hide a gap.
5. Generate degenerate, boundary, tolerance-limit, huge/tiny and sub-domain cases
   with fixed seeds. Check observable values/state, not only success statuses.
6. Bound extreme counts, derivative orders, file-header allocations and recursion;
   verify no panic on caller-controlled input and preserve reference behaviour for
   valid input.
7. Check `UNPORTED` tags and ownership, deferred/failure counts, dependency wiring,
   co-port records and the unit's honest `partial`/`green` status. Deferrals never
   become green through exclusion or blessing.
8. Run fmt, clippy with warnings denied, relevant tests, portable wasm checks,
   exact difftests and affected goldens. Include the tested commit, commands,
   case IDs, result counts and unresolved failures in the PR. CI is the merge gate.
9. Provide an evidence table: operation/upstream symbols; implemented body/branches;
   successful operation and observable result checked; remaining gap. Distinguish
   successful work, legitimate refusal/no-op and blocked/harness-limited paths.
   Rerun callers after dependency wiring and keep newly exposed failures visible.

## Machine and Git rules

On the shared WSL host cap compiles at `-j8` (including `ninja -j8`). Serialize
heavy builds with the directory lock `~/kicad-port.build-lock`: acquire with
`mkdir`, release only your own acquired lock, and do not remove another worker's.
`~/kicad-live` belongs to other work: read its `build/compile_commands.json` only;
never build there. Build the oracle in its own Linux tree from an rsync copy,
not `/mnt/c`. Install west in a venv. Do not install over `C:\kb\install` or stop
a KiCad you did not start. Stop only owned processes by PID.

Run Git for a Windows worktree from Windows, never WSL. When invoking WSL from
PowerShell use script files for multi-step commands so native argument quoting
does not strip inner quotes. Git Bash rewrites leading `/mnt/c` arguments; use
PowerShell for those paths. Never use `pkill -f` (it can kill its own shell).
Shell scripts keep LF endings.

Stage explicit owned paths only. Author commits as
`Karl Von Richter <karl@embeint.com>` (check `git config user.email`, use `--author`
if needed). Subject is `area(type): summary`, plain English and lower case after
the colon; the body explains why. Required trailers, in this order:

```text
Assisted-by: Codex
Signed-off-by: Karl Von Richter <karl@embeint.com>
```

For example: `port(feat): pin the phase zero references`. Authorized publication
is to the Embeint fork only. Leave draft PRs against `rust` for parent review;
never merge or watch them unless separately instructed. Stop and report changes
to plan decisions, money or repository settings (except explicitly authorized
Pages enablement). Do not delegate unless explicitly assigned to coordinate.

## PR scope and merges

Keep each PR scoped to its own unit or tool. Bring in other work only by merging
`origin/rust`, never by merging an open topic branch. The phase zero combined
integration (#49) predates this rule and is grandfathered; do not rewrite its
history.

Only the parent merges port PRs. These rules do not authorize a worker to merge
or watch a PR.

- Use a rebase merge by default, for PRs with linear history.
- A PR that targets `rust` may use a normal merge commit only when GitHub refuses
  the rebase merge because the branch contains merge commits. Merge it with the
  exact reviewed head and a commit message in the house format:

  ```sh
  gh pr merge <NN> --merge --match-head-commit <SHA> \
      --subject 'port(merge): <what the PR delivers> (#<NN>)' \
      --body "$(cat <message-file>)"
  ```

  The message file holds a meaningful body explaining what the PR delivers and
  why, followed by the trailers:

  ```text
  Assisted-by: Codex
  Signed-off-by: Karl Von Richter <karl@embeint.com>
  ```

- Before any merge, every CI check on the head must pass, and the computed merge
  result's tree must equal the reviewed tree exactly.
- Never squash. Never rebase or force-push the `rust` or `main` branches
  themselves; a rebase merge only replays a PR's commits on top of them. `main`
  keeps rebase merges.
