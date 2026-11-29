# Foundation dependency licences

This port is GPL-3.0-or-later. The dependencies below use GPL-compatible licences.
This record covers the foundation addition; existing MCP dependencies remain
recorded in [rust/MCP.md](../rust/MCP.md#dependencies).

## MD5 pilot

`rust/kicad-md5` uses RustCrypto `md-5` **0.11.0**, with default features disabled,
from crates.io (`https://github.com/RustCrypto/hashes`). Its public
`md5::block_api::compress` implements the MD5 rounds; the KiCad port preserves
the reference wrapper's buffer, length, digest and validity transitions. Using
the ordinary consuming hash API would lose the reference's repeated-finalize
and post-finalize-update behaviour. No cryptographic algorithm is vendored or
reimplemented by this port.

The resolved portable dependency closure in `rust/Cargo.lock` is:

| Package | Version | Licence |
| --- | --- | --- |
| md-5 | 0.11.0 | MIT OR Apache-2.0 |
| digest | 0.11.3 | MIT OR Apache-2.0 |
| block-buffer | 0.12.1 | MIT OR Apache-2.0 |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 |
| hybrid-array | 0.4.15 | MIT OR Apache-2.0 |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 |
| typenum | 1.20.1 | MIT OR Apache-2.0 |

All are GPL-compatible. Licence identifiers and bundled MIT/Apache texts were
checked in the resolved registry packages. `cfg-if` and `typenum` were already
locked by the workspace; the other five packages are new. There is no native
build script or assembly dependency in the selected closure. The separate native
`kicad-md5-shim` reuses `kicad-difftest` for strict duplicate-key parsing and
the workspace's existing `serde_json`; their dependency licences remain recorded
in the harness README and `rust/MCP.md`. Distribution must retain the applicable
dependency licence texts and notices, as for existing packaged Rust binaries.

## solidcore

Source: `https://github.com/tangency-labs/solidcore.git`, commit
`7a588fa284765a83823293ae20b84da8356ab479`, Apache-2.0 (`LICENSE` and
`workspace.package.license` at that revision). Its exact `solidcraft:` trailer is
`93d5492ef295a1124664d36e967f58a81a76d7d2`. The canonical pin and source provenance
are in [pins.toml](pins.toml); no external sources are vendored here.

Only `crates/solidcore` version 1.0.1 is registered as a Cargo workspace dependency,
with default features disabled. Its package manifest inherits edition 2021,
Rust 1.85 and Apache-2.0 from its own root workspace. It declares no `links` key,
C/C++ build dependency, FFI library, OpenCascade, GPU or desktop dependency. Its
automatically discovered `build.rs` is a Rust-only host generator: it sorts
`src/kernel/fixes/*.md` and writes Rust field definitions into `OUT_DIR`, without
compiling or linking native libraries. Normal dependencies are `serde` (derive)
and `thiserror`; its
`serde_json` development dependency is not a consumer requirement. Other crates in
that external workspace, including diagnostics, STEP and goldens, are not selected
as dependencies of our workspace.

The kernel's normal/build closure at its committed `Cargo.lock` is:

| Package | Version | Licence |
| --- | --- | --- |
| solidcore | 1.0.1 | Apache-2.0 |
| serde, serde_core, serde_derive | 1.0.229 | MIT OR Apache-2.0 |
| thiserror, thiserror-impl | 2.0.21 | MIT OR Apache-2.0 |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 |
| quote | 1.0.47 | MIT OR Apache-2.0 |
| syn | 3.0.9 | MIT OR Apache-2.0 |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |

Proc macros execute at build time; the portable kernel needs no unavailable
native libraries. The workspace dependency alone does not link it into an
existing binary. A future consuming crate will resolve it under `rust/Cargo.lock`,
which can select different semver-compatible transitive versions; update the
licence inventory and packaging notices when that happens. Verify the current
external closure with:

```text
cargo tree --locked --manifest-path .port-deps/solidcore/Cargo.toml -p solidcore --edges normal,build --format "{p} {l}"
```

When distributing a binary containing solidcore, retain its Apache licence,
copyright and applicable notices alongside the GPL distribution, together with
the dependency licence texts. Existing MCP packaging already has a licence
collection mechanism; registering this unused workspace dependency does not add
solidcore to today's package.

## west development environment

west is a Python development tool, never shipped as a port runtime dependency.
Bootstrap uses an isolated venv, with the complete runtime closure pinned in
[requirements-west.txt](tools/requirements-west.txt).

| Package | Version | Licence |
| --- | --- | --- |
| west | 1.5.0 | Apache-2.0 |
| colorama | 0.4.6 | BSD-3-Clause |
| packaging | 26.0 | Apache-2.0 OR BSD-2-Clause |
| pykwalify | 1.8.0 | MIT |
| PyYAML | 6.0.3 | MIT |
| docopt | 0.6.2 | MIT |
| python-dateutil | 2.9.0.post0 | Apache-2.0 OR BSD-3-Clause |
| ruamel.yaml | 0.19.1 | MIT |
| six | 1.17.0 | MIT |

Licences are taken from the installed distribution metadata and bundled licence
texts. Python (PSF-2.0), pip (MIT) and the platform's venv build tooling are host
prerequisites, not shipped application code. Package versions and source revisions
are reproducible; Python, Git, Rust, pip build backends and platform wheel bytes
are supplied by the host. This is not a hermetic compiler/toolchain image.

## Clipper2 core and engine headers

`rust/kicad-clipper2` is a faithful port of Clipper2 2.0.1 as pinned in KiCad
(`thirdparty/clipper2` at `4cf939778df04d2b747bb2c4714fc5014a7565c7`), starting with
`clipper.core.h` and `clipper.engine.h`. Clipper2 is Copyright Angus Johnson 2010-2025 under
the Boost Software License 1.0 (BSL-1.0), which is GPL-compatible. The crate is a derivative
work: its manifest declares `GPL-3.0-or-later AND BSL-1.0`, it carries the unmodified licence
text in `rust/kicad-clipper2/LICENSE-BSL-1.0`, and every source file keeps the copyright
notice. Distribution in source form must retain that notice and licence; machine-code-only
distribution is exempt under BSL-1.0 but the GPL notices still apply. No Clipper2 source is
vendored beyond the existing `thirdparty/clipper2` tree.

Existing crates.io packages are not used (checked 2026-11-26). `clipper2-sys`,
`clipper2c-sys` and `clipper2` (a safe API over `clipper2c-sys`) link a C++ build, which the portable wasm32
target cannot use. The pure-Rust ports do not match this exact revision: `clipper2-rs` 0.3.0
follows upstream release 2.0.1 plus later upstream fixes (commit `b496b45`), and `clipper2-rust`
1.3.0 does not state the upstream revision it ports. KiCad's pinned tree carries local
additions, such as `StripeIndex` and `ClipperBase::PipIndexThreshold`, that neither port has. `clipper2-rs` also evaluates the C++
undefined cases with defined substitutes (`i128::wrapping_mul` in `CrossProductSign`,
saturating `as` conversions) instead of refusing them. Exact oracle comparison against KiCad's
pin is the acceptance criterion, so the port is written from the pinned headers and checked
case by case against them.

The crate's only dependency is the workspace's `kicad-math` (stream formatting), so the
portable closure is unchanged. The native `kicad-clipper2-shim` reuses `kicad-difftest` and
`serde_json`, already recorded above and in `rust/MCP.md`.

## Boost.Random mt19937 and uniform distributions

`rust/kicad-boost-random` is a faithful port of the parts of Boost.Random 1.83.0 that
`POISSON_DISK::ToroidalUnitTile` instantiates: `mt19937` (integer seeding with
`normalize_state()`, the split `twist()`, tempered output), `uniform_int_distribution<size_t>`
(every branch of `detail::generate_uniform_int` for a 32-bit engine) and
`uniform_real_distribution<double>` (`detail::generate_uniform_real`). The source is the oracle's
locked `libboost1.83-dev 1.83.0-2.1ubuntu3.2` package (`port/reference-env/inputs.lock.json`,
SHA-256 `519ecf2c…`); header hashes: `mersenne_twister.hpp` `8131c25c…`,
`uniform_int_distribution.hpp` `26eee099…`, `uniform_real_distribution.hpp` `2a088aed…`,
`detail/signed_unsigned_tools.hpp` `061a46e2…`, `detail/seed.hpp` `981c08fc…`. Boost is Copyright
Jens Maurer 2000-2001 and 2006 and Steven Watanabe 2009-2011 under the Boost Software License 1.0,
which is GPL-compatible. The crate is a derivative work: its manifest declares
`GPL-3.0-or-later AND BSL-1.0`, it carries the licence text in
`rust/kicad-boost-random/LICENSE-BSL-1.0`, and its source keeps the copyright notices. No Boost
source is vendored.

Existing crates are not used (checked 2026-11-26): `rand`'s uniform distributions use different
algorithms and draw counts, and `rand_mt` implements the reference `init_genrand` without Boost's
`normalize_state()` and has no Boost distributions. Exact oracle comparison against the pinned
Boost headers (the `rng` operation of the poisson disk shim) is the acceptance criterion. The
crate has no dependencies; `kicad-math` depends on it, and the native `kicad-poisson-shim` reuses
`kicad-difftest` and `serde_json`, already recorded.

## stack_dst inline storage for INPLACE_FUNCTION

`kicad-core` stores `INPLACE_FUNCTION`'s callable inline, without allocating, through
`stack_dst` **0.8.2** (`https://github.com/thepowersgang/stack_dst-rs`, MIT OR Apache-2.0),
used with default features disabled. It is vendored in `rust/vendor/stack_dst` with a
reviewed compatibility patch and selected through `[patch.crates-io]`:
[EMBEINT-PATCH.md](../rust/vendor/stack_dst/EMBEINT-PATCH.md) records the archive hash, the
relaxed `typenum` pin (upstream's `=1.17` conflicts with the workspace's locked 1.20.1) and
the added max-aligned buffer with separate metadata space. The vendored files keep their
licence texts and are byte-identical to the crates.io archive apart from the listed changes.
The type erasure is `unsafe` inside that crate; the port's crates remain
`#![forbid(unsafe_code)]` and call only its safe API.

The resolved closure added to `kicad-core`:

| Package | Version | Licence |
| --- | --- | --- |
| stack_dst (patched; new buffer GPL-3.0-or-later) | 0.8.2 | (MIT OR Apache-2.0) AND GPL-3.0-or-later |
| generic-array | 0.14.7 | MIT |
| typenum | 1.20.1 | MIT OR Apache-2.0 |
| version_check (build) | 0.9.5 | MIT OR Apache-2.0 |

`generic-array` and `typenum` were already locked by the workspace. `generic-array`'s build
script only queries the compiler version; nothing native is built or linked, and the crate
builds for `wasm32-unknown-unknown`.

## Font layer and its oracle closure

`rust/kicad-font` adds no external crate: it depends only on the workspace's `kicad-math`,
`kicad-map-helpers` and `kicad-wx-stl-compat`, so the portable closure is unchanged.

The C++ oracle's `font-reference` archive (unit `include.font.application.ui.p001`) links the
distribution FreeType (`libfreetype-dev`; FreeType License or GPL-2.0, KiCad's own dependency),
HarfBuzz (`libharfbuzz-dev`; MIT-style "Old MIT") and fontconfig headers (`libfontconfig-dev`;
MIT-style). These are oracle-only build dependencies of the reference program, like
wxWidgets and Boost there: nothing of them is vendored, linked into a Rust crate or shipped.
`port/findings/font-header-p001-port.md` records why the oracle needs them.

## Linux kiplatform bodies and their oracle closure

`rust/kicad-kiplatform-unix` adds no external crate: it depends only on the workspace's
`kicad-kiplatform` and `kicad-map-helpers`, so the portable closure is unchanged. Its shim reuses
`kicad-difftest` and `serde_json`, already recorded.

The C++ oracle's `kiplatform-unix-ui-reference` archive (unit
`libs.kiplatform.os.unix.application.ui.p001`) compiles the pinned bodies against the
distribution GLib/GIO and GTK 3 (`libglib2.0-dev`, `libgtk-3-dev`; LGPL-2.1-or-later),
libsecret (`libsecret-1-dev`; LGPL-2.1-or-later), poppler-glib (`libpoppler-glib-dev`;
GPL-2.0-only OR GPL-3.0-only) and cairo (LGPL-2.1-only OR MPL-1.1). Every call the bodies make
into them is an oracle fake armed only during a case; the libraries are linked into the oracle
for the real functions every fake forwards to outside a case, so another adapter that calls one
is unaffected. All are
oracle-only build dependencies, like wxWidgets: nothing is vendored, linked into a Rust crate or
shipped. `port/findings/kiplatform-unix-ui-p001-port.md` records why the oracle needs them.
