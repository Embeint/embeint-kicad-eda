# shape_file_io.cpp source port

Unit `libs.kimath.src.geometry.shape_file_io.application.pure.p001`
(`libs/kimath/src/geometry/shape_file_io.cpp`, pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`).

## C stdio in a portable port

`SHAPE_FILE_IO` writes with `fopen`, `fprintf`, `fflush` and `fclose`. The port keeps the
formatting (`%s` up to the first NUL, `%d`) and leaves the C library to a narrow `CStdio` host, so
`kicad-math` stays free of file-system access. The oracle runs the genuine bodies with real
files, confined to a per-request `mkdtemp` directory that is the working directory while the
request runs; the shim models that sandbox in memory, so the same replies come from native and
WebAssembly runs.

## Observations worth keeping

- **Read** is a stub upstream: the reading code is commented out and the body is `assert( false );
  return nullptr;`, which with `NDEBUG` returns `nullptr` silently.
- **Read streams accept groups.** `BeginGroup`'s `assert( m_mode != IOM_READ )` is empty, so on a
  stream opened `"rb"` the `fprintf` fails (glibc sets the error flag) but `m_groupActive` becomes
  true; the destructor then skips `endgroup` because of the mode test. Opening a directory `"rb"`
  succeeds on Linux, with the same outcome.
- **Embedded NULs.** The constructor tests `aFilename.length()` but opens `c_str()`: a name that
  starts with NUL is "non-empty" yet opens `""`, which fails; `"a.txt\0x"` opens `a.txt`. Names in
  `%s` are cut at the first NUL the same way.
- **Mode 3.** `IO_MODE` has no fixed underlying type, so 3 is a value of the enumeration naming no
  enumerator. With a non-empty name the constructor's `default:` returns before `m_file` and
  `m_mode` are set; the destructor then reads the uninitialised `m_file` (undefined, refused).
  With an empty name the object is a defined null stream.
- **Flush timing.** Only `Write` flushes; `BeginGroup`, `EndGroup` and the destructor's
  `endgroup` on stdout stay buffered. The corpus observes this (an `observe` after `BeginGroup`
  sees nothing new; a later `Write` flushes both).

## Deferrals

`Write` dispatches the virtual `Format`. The `Shape` trait gains that slot (declared in shape.h)
as a minimum co-port: shape.cpp's base body (used by `SHAPE_ARC`), `SHAPE_CIRCLE::Format`
(shape_segment.cpp), `SHAPE_COMPOUND::Format` and `SHAPE_ELLIPSE::Format` defer to their units;
`SHAPE_LINE_CHAIN` uses the accepted p002 `Format`. Three public cases write an arc or a circle on
an open stream and defer; the same shapes on a null stream are compared.

## Host notes

The oracle refuses to run where the capture file's block size is under 4096 bytes, since glibc
sizes stdio buffers from it and an unexpected automatic flush would change what an `observe`
sees; ext4 and tmpfs report 4096. The formats used are `%s` and `%d` only, so the WSL glibc 2.43
and hosted glibc 2.39 `printf` give the same bytes; no `double` is formatted.

## Evidence

Local diagnostic run (extracted Ubuntu GCC 13.3 oracle on WSL, hosted `GLIBC_TUNABLES`, libm bound
to glibc 2.39): 228 cases, 225 compared, 3 deferred, 0 failures; 98 controls refused identically.
Hosted CI on the PR head is the reference.
