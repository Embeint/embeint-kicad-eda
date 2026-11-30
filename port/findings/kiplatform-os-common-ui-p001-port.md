# libs.kiplatform.os.common.application.ui.p001: port of os/common/io.cpp

Unit: `libs.kiplatform.os.common.application.ui.p001`, `libs/kiplatform/os/common/io.cpp` at
pin `4cf939778df04d2b747bb2c4714fc5014a7565c7`, the Linux (`!_WIN32`) configuration.

## Where the port lives

The bodies are `kicad_kiplatform_unix::common_io` (`rust/kicad-kiplatform-unix/src/common_io.rs`),
in the accepted os/unix crate rather than a crate of their own: they call the os/unix bodies
(`DuplicatePermissions`, `CaptureTargetAttributes`, `ApplyTargetAttributes`, `FlushToDisk`),
the os/unix `MAPPED_FILE` constructor calls `readIntoBuffer`, and both use the same typed host
boundary (`UnixHost`) and wx conversion helpers. A separate crate would need a dependency cycle.
`UnixPlatform`'s `IoPlatform` members now call them; `MakeSiblingTempPath`'s function-local
`static std::atomic<unsigned> s_counter` is the platform state `UnixPlatform::common_io`.

## Host boundary additions

New `UnixHost` methods, each one C or wx call with its reference arguments: `errno`,
`strerror`, `getpid`, `open_mode` (the three-argument `open`), `fdopen`, `unlink`, `rename`,
`realpath_buf` (`realpath` into the caller's `char[PATH_MAX]`), `fwrite`, `fseek`, `ftell`,
`fread`, `flock`, `lseek`, `read`, `write`, `ftruncate`, `wx_file_exists`, `wx_remove_file`,
`wx_enable_logging` (what `wxLogNull` calls) and `wx_log_warning`, plus a `Trace::CopyPermissions`
variant for the `KICAD_ATOMIC_SAVE` trace.

`wxRemoveFile` is a single host callee. Its real body unlinks the file (inside the wx shared
library, which `--wrap` cannot reach) and logs a system error when that fails. The fake
therefore stands for the whole call and records whether wx logging is enabled at that moment,
which is all of `wxLogNull`'s effect that can be observed.

## Oracle

The pinned `os/common/io.cpp` was already compiled into `kiplatform-unix-ui-reference` for
`readIntoBuffer`. Its other bodies now link, and their calls reach the unix application ui
adapter's `--wrap` fake layer. That layer gains 16 wraps: `__realpath_chk`, `fdopen`, `unlink`,
`rename`, `getpid`, `strerror`, `fwrite`, `flock`, `lseek`/`lseek64`, `read`, `write`,
`ftruncate`/`ftruncate64`, `wxFileName::FileExists` and `wxRemoveFile`. Each forwards to the real
function when unarmed; `test_kiplatform_unix_ui_p001_unarmed.cpp` checks every one of them on
files in its private directory, and the static guard checks the forwarding path.

The layer itself changes in three ways:

- `open` records its mode when the flags carry one;
- `realpath` fills a caller's buffer;
- `record()` takes `errno` from a per-function `errno` queue in the host script.

None of these changes an os/unix reply: no os/unix case passes `O_CREAT` or a realpath buffer,
or uses the new host keys.

Ubuntu's GCC fortifies by default, and `realpath` into a buffer of known size compiles to
`__realpath_chk`, which the existing `realpath` wrap does not catch. The archive's `nm -u`
showed it (with `lseek64`, `ftruncate64`, `open64`, `lstat64`, `fopen64`), and both live
workflows' wrap-coverage checks now list these names.

This unit's adapter (`shims/kiplatform_os_common_ui_p001.cpp`, last in both executables) decodes
each request, then arms the shared layer through `kiplatform_unix_ui_p001_fakes.h`. Each case
runs in a forked child, so it starts with `s_counter` at zero, and with `errno` set to zero.

## Coverage and results

The corpus has 278 public cases: every owned body and branch, including:

- the retry budget, `EEXIST` retries and the `fdopen` failure path;
- the `EINVAL`/`ENOTSUP` excuses of `FlushDirectory`;
- `GetPath` of bare, root, repeated-separator and NUL-containing targets;
- each AtomicWriteFile failure with its `wxRemoveFile` and logging state;
- `readIntoBuffer`'s empty, short, failed and 4096-byte reads;
- `FILE_LOCK` scripts over three slots: held, busy, unsupported and read-only states, the
  `ReadAll` and `Rewrite` loops, both moves, the self-move and destruction order;
- strings through every scripted converter.

There are also 42 refusal controls: 29 malformed requests and host scripts, 7 host replies no
real call can give, and 6 harness limits of the shared unix host (8 targets, 32 steps,
1024-unit strings, 4096-byte request data, the `MAX_BYTES` = 4096 host payload bound that
refuses `ftell` 4097 in `refuse-reply-00034`, and the `MAX_REPLIES` = 256 script queue that a
never-ending `ReadAll` exhausts in `refuse-reply-00041`). The harness limits are not reference
refusals and not undefined-input coverage; see the shim README.

The local diagnostic run used its own WSL tree, the
extracted Ubuntu g++-13 13.3.0, local wx 3.2.9 and glibc 2.43 with the hosted
`GLIBC_TUNABLES`:

- this unit: 278/278 compared exactly, 0 deferred, 0 failures; golden blessed and checked;
- both programs refuse all 42 controls identically;
- 27/27 oracle ctests pass, including the unarmed forwarding test;
- the import-free wasm32 replay agrees with every native reply.

Hosted CI is the reference.

## Deferrals wired

`libs.kiplatform.os.unix.application.ui.p001`:

- before: 670 cases, 657 compared, 13 deferred (11 `readIntoBuffer`, 2 `MakeAbsolute`);
- after: 675 cases, 673 compared, 2 deferred (both `wxFileName::MakeAbsolute`, owned by that
  unit); 5 continuation cases were added at the end;
- its C++ replies are unchanged: the oracle already ran the genuine `readIntoBuffer`;
- its wasm replay agrees.

## Gaps

- `wxLogWarning` after `ApplyTargetAttributes` is ported but cannot be reached on Linux, where
  `ApplyTargetAttributes` returns true.
- The `_WIN32` configuration belongs to `libs.kiplatform.os.windows.*` and is not compiled.
- The `readIntoBuffer` fallback is compared up to 4096 bytes only: the shared unix host bounds
  `ftell` and the `fread` bytes by `MAX_BYTES`. A successful comparison above it would need a
  larger bound in both programs' shared host, owned by
  `libs.kiplatform.os.unix.application.ui.p001`; `ReadAll` is compared beyond 4096 bytes.
- The local run did not build a base-revision oracle: the replay of every other corpus through
  the base and new oracles (`test_kiplatform_os_common_ui_p001_isolation.py`) is left to the
  live workflow. It replays the requests the base checkout's corpora have (670 of the unix
  unit's 675; its 5 continuations are compared by its own job) and skips units the base lacks.
  Its job runs on every change to a corpus or an adapter.
