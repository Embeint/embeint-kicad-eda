# Initial routing traces

This runner exercises the complete pinned `DIRECTION_45::BuildInitialTrace`
definition through the canonical `Direction45`, `ShapeArc` and `ShapeLineChain`
Rust types. Inputs carry two signed integer points and optional direction,
start-diagonal, corner-mode and diagnostic-host values. Direction and corner
mode preserve their full C++ integer carriers, including unknown values.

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

The source checkpoint precedes native qualification. Large rounded traces can
reach the accepted, explicitly unavailable `GetArcToSegmentCount` dependency.
Target qualification and separate review remain required before readiness.
