# Initial routing traces

This runner exercises the complete pinned `DIRECTION_45::BuildInitialTrace`
definition through the canonical `Direction45`, `ShapeArc` and `ShapeLineChain`
Rust types. Inputs carry two signed integer points and optional direction,
start-diagonal, corner-mode and diagnostic-host values. Directions retain their
fixed full int carrier. CORNER_MODE is unscoped without a fixed underlying type;
only 0..3 is a defined C++ conversion, before any shortcut or preflight cast.

Replies expose every point, shape-index pair and arc, arc radius bits, width,
closure and cached bounding box. The native adapter calls the unchanged source
from `kimath`; its separate instrumented inclusion is only an arithmetic-domain
preflight in a contained child process. Preflight crashes other than sanitizer
traps are harness failures. No preflight value supplies an oracle result.

`generate_cases.py` emits fixed-seed public inputs and separate undefined or
malformed controls. `compare_controls.py` checks each control and its immediate
successful followup, and optionally saves the entire native replay for the
import-free wasm runner. Exact comparison and actual dependency deferrals are
accounted separately. No golden is proposed.

The original target-qualified parent replay included 4,177 out-of-range enum
requests incorrectly counted as successful parity. The correction retains every
one of those exact requests as an explicit refusal control, preserves all valid
public requests in order and all 42 prior controls as a byte prefix, and adds
two defined public calls reaching the actual wx assertion dependency. Current
counts: 4,267 public requests, 4,017 exact results and 250 dependency deferrals
(248 GetArcToSegmentCount plus two wxOnAssert); 4,219 separate controls and
4,219 immediate successful followups, totaling 12,705 rows. All corrected native
build/CTest/replay and final-head target qualification remain pending. Previous
source/runtime artifacts are preserved as historical evidence of the old corpus.
Separate correction review remains required; partial, no golden.
