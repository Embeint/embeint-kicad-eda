# libs/snap header port

Unit `libs.snap.include.snap.application.pure.p001` (`libs/snap/include/snap/snap_resolver.h`,
`snap_inference.h`, pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`).

## What the headers own

The headers are almost entirely declarations. Their bodies are the default member initializers,
the defaulted `SNAP_STABLE_ID::operator==` (the record's only extracted function) and the
lambda `[] { return CLOCK::now(); }` that initializes `SNAP_RESOLVER::m_clock`. Everything else,
including `SNAP_STABLE_ID::operator<` and the `Make*SnapId` constructors that give identifiers
their meaning, is in `snap_resolver.cpp` and `snap_inference.cpp`
(`libs.snap.application.ui.p001`), which this port leaves as typed deferrals. No header body
calls one, so the unit is green with no deferred case; that says nothing about the snap
algorithms, which are entirely the source unit's.

## Observing private defaults

`SNAP_RESOLVER` and `SNAP_INFERENCE_PROVIDER` keep their state private and only the source
bodies read it. The oracle adapter reads each member through explicit member-pointer
instantiation, which [temp.spec.general]/6 exempts from access checking, so the defaults are
compared without the source unit; the Rust types expose read-only views for the same purpose.

## SNAP_OBJECT_PATH has no default constructor

`INTERSECTABLE_GEOM`'s first alternative, `LINE`, has no default constructor, so neither the
variant nor `SNAP_OBJECT_PATH` has one (the adapter asserts both). Its initializations name at
least the id and geometry; the Rust type has a constructor instead of `Default`.

## The default clock

The lambda's absolute reading is host state. The comparison checks what the body does: its
reading lies between two direct readings of the same steady clock. In the oracle the executable
wraps `steady_clock::now` (`--wrap`, for the THROTTLE port); unarmed, the wrapper forwards to
libstdc++, so the lambda reads the real clock. In Rust the shim supplies the host clock.

## Evidence

Local run (extracted Ubuntu GCC 13.3 oracle, WSL, hosted `GLIBC_TUNABLES`): 779 cases, 779
compared, 0 deferred, 0 failures; 91 controls (20 undefined boxes, 71 malformed) refused
identically by both programs; the golden was blessed from that run. Hosted CI on the PR head is
the reference.
