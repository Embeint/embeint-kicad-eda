# Verify the Clone allocator wrapper in the B?zier operand-order guard

Hosted run 47477866501 at geometry source f3d9c920 stopped before B?zier
comparison: the compiled TransformEllipseToBeziers<double> calls __wrap__Znwm,
which the accepted symbolic NaN-order guard did not recognize. The p006 Clone
failure probe introduces this linker interposition; pinned B?zier math did not
change. Accepting an arbitrary wrapper by name would not establish equivalence.

The analyzer now recognizes this call only after inspecting the actual wrapper
instructions. Apart from harmless padding/endbr64, the unarmed path must be
exactly: compare the named failure byte with zero, branch to the cold failure
path when nonzero, then tail-jump to the exact real operator new entry. The named
flag must reside in writable BSS and therefore start false. No argument or FP
register or memory can change on this path. A jump into the allocator at byte
one is refused, including objdump PLT-offset spelling. B?zier requests do not
arm the flag; the p006 scoped Clone instrumentation and native continuation
checks retain responsibility for disarming after its allocation-failure probes.

Only after this proof is the call represented with the existing allocator ABI
and memory effects. Unknown callees and changed wrappers still fail. All four
functions match the original reference-sites.txt byte for byte; no operand-order
record, math implementation, fixture or golden was regenerated or changed.

The actual saved hosted target ELF passes all eight mutation classifications:
changed P1 provenance, swapped Center operands, an inserted store, inverted
allocator arm branch and an interior allocator jump are rejected; register
renaming, address relocation and prefix parsing remain accepted. An unwrapped
hosted target ELF passes the original six classifications unchanged.

Full target ELF/artifacts and hashes remain under
%TEMP%/geometry168-bezier-wrapper-failure. Compact results are in
rust/kicad-shape-basic-shim/validation/bezier-allocator-guard.json. This correction
performs static assembly proof on saved target executables; no numerical replay,
native build or CTest rerun is claimed. Fresh independent guard review and
complete final-head hosted CI remain pending.
