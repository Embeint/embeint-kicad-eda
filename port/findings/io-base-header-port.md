# io_base.h header port

Unit `include.io.generated.ui.p001` (`include/io/io_base.h`, pin `4cf939778df0`).

## The `generated` source category is a false positive

The unit record says `source_category = "generated"`. `io_base.h` is hand-written application
code, not tool output.

- The extractor's `category()` (`port/tools/extract_graph.py`) marks any path containing
  `"_base."` as generated. That test targets wxFormBuilder `*_base.cpp/.h` output.
- `io_base.h` contains none of the extractor's generated-content markers ("automatically
  generated", "auto-generated", "do not edit") in its first 8000 bytes.
- `common/io/io_base.cpp` (`common.io.generated.ui.p001`) has the same false positive.

Consequences:

- Ported normally. Nothing here was produced by wxFormBuilder, and the "do not edit
  `_base` files" rule is about generated sources. The upstream file itself is never edited.
- The category is left unchanged in the record, because it is the extractor's output. A
  correction belongs in the extractor (for example, matching wxFormBuilder `_base` files only
  where a matching `.fbp`/`.wxfb` exists), with its own review.

Reproduction: `category( "include/io/io_base.h", <pinned bytes> )` from
`port/tools/extract_graph.py` returns `"generated"` from the path test alone. The content markers
do not match.

Confirmation state: confirmed against the pinned file and `port/extractor/generated/inventory.json`.

## The IO_BASE vtable needs io_base.cpp in the oracle

The inline `IO_BASE( const wxString& )` installs IO_BASE's vtable. The class's key function is
the first non-inline, non-pure virtual, `CanReadLibrary`, so the vtable and typeinfo are
emitted only in `io_base.cpp`'s translation unit. Even an adapter that overrides every
out-of-line virtual still needs that object to link.

The oracle therefore compiles the unchanged pinned `io_base.cpp` (`io-base-reference`). No
out-of-line body is called, and the Rust port keeps them as typed deferrals to
`common.io.generated.ui.p001`.
