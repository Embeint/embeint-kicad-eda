# shape_file_io.cpp source port audit

Unit `libs.kimath.src.geometry.shape_file_io.application.pure.p001`:
`libs/kimath/src/geometry/shape_file_io.cpp` at pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`,
ported in `kicad_math::shape_file_io` (`rust/kicad-math/src/shape_file_io.rs`).

## Owned bodies

| Upstream | Rust | Branches and effects |
| --- | --- | --- |
| `SHAPE_FILE_IO()` | `ShapeFileIo::new` | `m_groupActive = false`, `m_mode = IOM_WRITE`, `m_file = stdout` (the current value) |
| `SHAPE_FILE_IO( aFilename, aMode )` | `ShapeFileIo::open` | empty name: `m_file = nullptr`; else `fopen` `"rb"`/`"wb"`/`"ab"` for READ/WRITE/APPEND with `c_str()`; any other mode returns before `m_file`/`m_mode` are set (refused, see below); `m_mode = aMode` |
| `~SHAPE_FILE_IO()` | `ShapeFileIo::destroy` | null `m_file`: nothing; open group and mode not READ: `fprintf "endgroup\n"`; `fclose` unless `m_file == stdout` |
| `Read()` | `ShapeFileIo::read` | body commented out upstream; empty `assert( false )`; returns `nullptr` |
| `BeginGroup( aName )` | `ShapeFileIo::begin_group` | empty assert; null `m_file`: return; `fprintf "group %s\n"`; `m_groupActive = true` (also on a read stream, where `fprintf` fails) |
| `EndGroup()` | `ShapeFileIo::end_group` | empty assert; null `m_file` or no group: return; `fprintf "endgroup\n"`; `m_groupActive = false` |
| `Write( const SHAPE*, aName )` | `ShapeFileIo::write` | empty assert; null `m_file`: return (a null shape is then defined); no group: `fprintf "group default\n"`; `aShape->Format()`; `fprintf "shape %d %s %s\n"` with `Type()`, the name and the format, each `%s` up to the first NUL; `fflush` |

`assert()` is empty because the reference build defines `NDEBUG` (CMake `Release`).

## Host boundary

`CStdio` is the C library: `stdout()` (the current value of the variable), `fopen`, `fprintf`
of the bytes the port formatted (`%s`: the bytes before the first NUL; `%d`: the decimal `int`),
`fflush` and `fclose`; results are unused, as upstream. The port touches no file system.

The shim's host is `Vfs`, an in-memory model of the oracle's sandbox on Linux: `fopen` fails for
the empty path and for a missing or non-directory parent; `"rb"` opens an existing file or
directory; `"wb"`/`"ab"` fail on a directory and create a missing file; `"wb"` truncates at open; a
read stream drops `fprintf` output (glibc fails the call with `EBADF`); every stream, stdout
included, is fully buffered and reaches its file at `fflush`/`fclose`.

## Minimum co-ports

- `Shape::format` (`rust/kicad-math/src/shape.rs`): the virtual `SHAPE::Format` slot declared in
  shape.h (`libs.kimath.include.geometry.application.ui.p003`); its base body (shape.cpp) defers to
  `libs.kimath.src.geometry.shape.application.ui.p001`. Overrides declared in shape_circle.h,
  shape_compound.h and shape_ellipse.h defer to `libs.kimath.src.geometry.shape_segment...p001`,
  `...shape_compound...p001` and `...shape_ellipse...p001`; shape_line_chain.h's
  (`libs.kimath.include.geometry.application.ui.p004`) calls the accepted p002
  `ShapeLineChain::format`. `SHAPE_ARC` and the poly-set `TRI` keep the base, as in C++.
- From shape_file_io.h (`libs.kimath.include.geometry.application.pure.p002`): `IO_MODE`
  (`IoMode`, values 0 to 3: the enumeration has no fixed underlying type, so 3 is a value naming
  no enumerator and 4 and above are not values), the three members and the `"<noname>"` default
  (`DEFAULT_NAME`). The inline `Write( const SHAPE&, ... )` overload stays with that unit.

Each is recorded in the owning unit's notes.

## Input contract

Undefined and refused (`ShapeError::Undefined`, reply `invalid_input` "undefined shape_file_io
operation") before any effect, by both programs:

- `SHAPE_FILE_IO( aFilename, 3 )` with a non-empty name: the `default:` branch returns with
  `m_file` and `m_mode` uninitialised, and the destructor reads `m_file`. With an empty name the
  mode 3 object is defined (null stream) and compared.
- `Write( nullptr, ... )` on a non-null `m_file`: `aShape->Format()` dereferences it. On a null
  stream it returns first and is compared.

## Oracle

`port/oracle/shims/shape_file_io_p001.cpp` calls the genuine bodies in the kimath archive. Each
request gets a fresh `mkdtemp` directory (removed afterwards) whose `box` subdirectory is the
working directory while the request runs, so names reach `fopen` unchanged; names are plain
relative components before their first NUL. glibc's `stdout` is an assignable variable: it points
at a capture file for the request, so the default constructor's stream and the destructor's
`m_file != stdout` test are genuine (`std::cout`'s stdio buffer keeps the original stream). The
adapter refuses to run on a file system whose block size (glibc's buffer size) is under 4096
bytes; the request bounds (24 calls, 64-byte names) keep the bytes between two flushes far below
it, so an `observe` sees exactly the flushed bytes on both sides. Private state (`m_file` as
null/stdout/stream, `m_groupActive`, `m_mode`) is read through member pointers.

## Evidence

Local run (extracted Ubuntu GCC 13.3 oracle on WSL, hosted `GLIBC_TUNABLES`, libm bound to glibc
2.39): 228 cases, 225 compared exactly, 3 deferred (`SHAPE::Format` 2, `SHAPE_CIRCLE::Format` 1),
0 failures; 98 controls (14 undefined, 84 malformed) refused identically. The same arcs and
circles on a null stream are compared (12 cases). Hosted CI on the PR head is the reference.

## Callers

`git grep` on accepted `rust` (`62f2992b53`) finds no `UNPORTED` tag or `Unported` error naming
this unit: 0 deferrals before, 0 after.
