# Terminal host results stop modeled caller cleanup

The independent review of `63c3a9ca44e299650897531d49239b3b866ff8ac`
found one P2 defect: a host returning `Error::Terminate` still triggered ordinary
C++ cleanup callbacks in parameter forwarding, PushTool, implicit action
conversion and zoom construction.

Termination now suppresses the contained parameter's `AnyType::destroy` and
by-value argument destruction, failed PushTool's `destroy_event`, failed zoom
construction's `release_failed`, and argument cleanup after terminal action
conversion. Ordinary exceptions and `Unported` instrumentation retain cleanup.
Rust backing storage releases normally; the explicit callbacks model C++
destruction independently of Rust resource destruction. No unsafe code or
deliberate backing-storage leak is introduced.

The independent external host reproducer now stops at exactly these prefixes:

```text
value action: copy, move, destroy, dispatch_terminate
reference action: copy, dispatch_terminate
push: copy_event, push_terminate
zoom: allocate, constructor_terminate
```

The value-action destruction before dispatch remains required by temporary
full-expression lifetime. Four new core tests contrast terminal, ordinary thrown
and source-owner errors across inline/external storage, value/reference arguments,
allocation, implicit conversion, dispatch, PushTool and zoom construction. These
are portable host-protocol probes, not native backend qualification.

All original public/diagnostic/control bytes and C++ inputs are unchanged. The
631 fresh replies match the retained independent streams: 388 public fixture
comparisons, 25 owner deferrals, 194 separate diagnostics and 12 control/success
pairs. All 750 extra independent comparisons pass. The 631 native Rust replies
also agree with import-free wasm (Rust1.99.1, Node22.22.1,
V8 12.4.254.21-node.35); the new terminal-host tests run separately natively.
Four new core and seven shim tests, fmt, clippy with warnings denied,
Rust1.85.0 all-target checks, generator, 47 live filters and unit accounting pass.

The unchanged saved genuine ELF is
`71be798f132d6f62218d1d57509be2e7a645aa04990220f6567c28e8a467b04d`.
The original 31/31 CTest and unrenamed compile/assembly results remain historical;
no C++ rebuild or CTest rerun was performed for this portable-only correction.
Fresh comparisons use diagnostic GCC15.2/glibc2.43/wx3.2.9, not target
GCC13.3/glibc2.39/wx3.2.4 qualification. No golden or comparison policy changed.

Machine-readable results are in
`rust/kicad-tool-framework-shim/validation/terminal-host-correction.json`.
The reproducer, requests/replies, corrected binaries, script and source binding
are retained under `%TEMP%/tool-termination-correction`; old reviewer evidence
is untouched. Fresh corrected review and target CI remain pending; status stays
partial and native source-owner boundaries remain intact.
