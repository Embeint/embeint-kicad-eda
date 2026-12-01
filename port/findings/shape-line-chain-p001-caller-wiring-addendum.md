# Addendum: shape_line_chain.cpp p001 caller wiring

This supplements the immutable accepted findings of the p002 source and p004/p005 headers.
At `17a2c37ae4`, against the combined pinned GCC13.3 diagnostic oracle described in
`shape-line-chain-source-p001-port.md`:

| Caller | Public cases | Compared | Deferred | Failures | Controls verified on both programs |
| --- | ---: | ---: | ---: | ---: | ---: |
| source p002 | 2193 | 2019 | 174 | 0 | 531 |
| header p004 | 4259 | 4207 | 52 | 0 | 1550 |
| header p005 | 4788 | 3571 | 1217 | 0 | 891 |

Every prior input program and identifier is preserved; the public corpus prefix equals the
accepted `origin/rust` corpus as parsed exact JSON. Control requests are also preserved; only
stale Rust deferral annotations change. p004 and p005 now check raw LF bytes, with explicit Git
attributes. Their historical harness domains remain harness limits, distinct from p001's exact
guards; this PR does not claim expanded caller harness coverage.

Added compared programs:

- `p001-wired-split-continuation` (p002): Split builds three outputs, then PointAlong and
  CheckClearance consume the resulting chains, exercising Split/Find/Slice/Segment paths.
- `p001-wired-closed-remove-distance` (p004): SetClosed merges a duplicate endpoint, GetSegment
  wraps a closed chain, Remove edits the chain, Distance reads it, and point/shape/closure state
  is queried afterward.
- `p001-wired-closed-outline-append` (p005): building a closed contour calls the merge body,
  then outline reads and an append run afterward; both contour snapshots are observed.

The earlier PR head's caller live failures were **control expectation failures**, not relaxed
public comparisons. The pinned C++ errors were unchanged; Rust now reaches and refuses those
operations rather than deferring to p001. All caller controls now pass on both programs.

p002's remaining 174 public deferrals: 116 AddOutline and 9 OffsetLineChain (shape_poly_set source
p001), plus 49 wxOnAssert calls (p001's assertion-host boundary). Its previously documented Parse
gap remains owned by p002 and is not covered by its corpus.

p004's remaining 52 are all SHAPE::Collide(const SHAPE*,...) (shape_collisions). p005's remaining
1217 name their actual owners: 534 SquaredDistance, 170 SHAPE::Collide, 133 GetRelativeIndices,
130 cacheTriangulation, 94 TRI::BBox, 61 Append, 36 Inflate, 24 Subset, 15 Refine, 8 triangulated
copy assignment, 6 triangulated copy constructor and 6 AddTriangle. Removing p001 deferrals exposes
these later calls; no successful placeholder replaces them. Every owned `UNPORTED(p001)` caller
has been rewired; only the deliberate `wxOnAssert` production host still carries that owner tag.
