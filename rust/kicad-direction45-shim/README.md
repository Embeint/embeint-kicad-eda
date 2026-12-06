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

The diagnostic native build passes all 37 CTests. Current inputs comprise 8,442
public cases, 42 separate controls and 42 immediate successful followups. There
are 8,194 exact public results and 248 precise `GetArcToSegmentCount` dependency
deferrals; all controls and followups match, with no mismatches. The first full
Windows replay also executes unchanged in import-free WebAssembly. The final
clean build and Linux replay bind to checkpoint `185488c04b`; compact evidence
is under `validation/2026-12-06-185488c0/`.

Local GCC 15.2 / glibc 2.43 / wx 3.2.9 observations are diagnostic. Target GCC
13.3 / glibc 2.39 / wx 3.2.4 qualification and separate review remain required.
