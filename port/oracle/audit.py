#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Verify source bytes and all generated compile/link flags before any reference build."""

import argparse
import hashlib
import json
from pathlib import Path
import shlex
import subprocess
import tempfile

from pin import KICAD_PIN, SOURCE_PATHS


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check_flags(tokens):
    forbidden = {
        "-Ofast", "-ffast-math", "-funsafe-math-optimizations", "-fassociative-math",
        "-freciprocal-math", "-ffinite-math-only", "-fno-signed-zeros",
        "-fno-trapping-math", "-fno-honor-nans", "-fno-honor-infinities",
        "-fapprox-func", "-fno-math-errno", "-fno-rounding-math", "-fcx-limited-range",
        "-fexcess-precision=fast", "-fno-protect-parens", "-fallow-store-data-races",
        "-ffp-model=fast", "-ffp-model=aggressive", "-fdenormal-fp-math=positive-zero",
        "-fdenormal-fp-math=preserve-sign", "-fno-precise-fpmad",
    }
    for token in tokens:
        if (token in forbidden or token.startswith(("@", "-flto", "-mllvm", "-Xclang"))
                or token.startswith("-ffp-contract=") and token != "-ffp-contract=off"
                or token.startswith("-ffp-model=") and token != "-ffp-model=strict"
                or token.startswith("-fdenormal-fp-math=")
                or token.startswith("-fdenormal-fp-math-f32=")):
            raise ValueError("Conflicting or unauditable compiler/link flag: " + token)


def verify_source(source):
    manifest_path = source / "source-manifest.json"
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    if manifest["kicad_pin"] != KICAD_PIN:
        raise ValueError("Wrong KiCad reference pin")
    actual = {}
    for relative in SOURCE_PATHS:
        path = source / relative
        paths = sorted(path.rglob("*")) if path.is_dir() else [path]
        for entry in paths:
            if entry.is_symlink():
                raise ValueError("Symlink in pinned reference: " + str(entry))
            if entry.is_file():
                actual[entry.relative_to(source).as_posix()] = sha(entry)
    if actual != manifest["files"]:
        raise ValueError("Pinned source changed or stale files present; re-export and use a clean tree")
    return manifest, sha(manifest_path)


def write_changed(path, text):
    if not path.exists() or path.read_text(encoding="utf-8") != text:
        path.write_text(text, encoding="utf-8")


def check_resistor_reference(commands, link_commands, source, overlay):
    """Require real library compilation (including the accessor TU) and linkage."""
    required = {source / "pcb_calculator/eseries.cpp", overlay / "reference/resistors_access.cpp"}
    compiled = set()
    for entry in commands:
        path = Path(entry["file"])
        if any(
                "CMakeFiles/resistor-reference.dir/" in token for token in entry["arguments"]):
            compiled.add(path)
    if compiled != required:
        raise ValueError("Missing actual resistor-reference compilation: " + repr(required - compiled))
    # The accessor must compile the unmodified original source, not an overlay
    # replacement. Include search order and both files are retained in provenance.
    wrapper = overlay / "reference/resistors_access.cpp"
    if "#include <resistor_substitution_utils.cpp>" not in wrapper.read_text(encoding="utf-8"):
        raise ValueError("Accessor does not compile the actual pinned resistor source")
    if not any("-o kicad-oracle" in command and "libresistor-reference.a" in command
               and "libfmt.a" in command for command in link_commands):
        raise ValueError("Oracle does not link the actual resistor-reference and fmt archives")


def verify_reader_generated(build, source):
    """Regenerate with the pinned upstream generator, comparing every output byte."""
    arguments = ["cmake", "-Denum=PCBCALC_DATA_T",
                 "-DinputFile=" + str(source / "pcb_calculator/pcb_calculator_datafile.keywords"),
                 "-DoutHeaderFile=pcb_calculator_datafile_lexer.h",
                 "-DoutCppFile=pcb_calculator_datafile_keywords.cpp",
                 "-P", str(source / "cmake/BuildSteps/TokenList2DsnLexer.cmake")]
    files = {}
    with tempfile.TemporaryDirectory() as directory:
        subprocess.run(arguments, cwd=directory, check=True, capture_output=True)
        for name in ("pcb_calculator_datafile_lexer.h", "pcb_calculator_datafile_keywords.cpp"):
            actual = build / "reader-generated" / name
            if actual.read_bytes() != (Path(directory) / name).read_bytes():
                raise ValueError("Generated reader source differs from pinned generator: " + name)
            files[str(actual)] = sha(actual)
    return {"arguments": arguments, "files_sha256": files}


INCLUDE_THIN_P004_SHIM = "shims/include_thin_p004.cpp"
STROKE_PARAMS_GENERATED = "stroke-params-generated"
STROKE_PARAMS_GENERATED_FILES = ("stroke_params_lexer.h", "stroke_params_keywords.cpp")


def verify_stroke_params_generated(build, source):
    """Regenerate STROKE_PARAMS_LEXER with the pinned generator and make_lexer_export's
    arguments, comparing every output byte."""
    arguments = ["cmake", "-Denum=STROKEPARAMS_T",
                 "-DinputFile=" + str(source / "common/stroke_params.keywords"),
                 "-DoutHeaderFile=stroke_params_lexer.h",
                 "-DoutCppFile=stroke_params_keywords.cpp",
                 "-DexportMacro=KICOMMON_API", "-DexportMacroInclude=kicommon.h",
                 "-P", str(source / "cmake/BuildSteps/TokenList2DsnLexer.cmake")]
    files = {}
    with tempfile.TemporaryDirectory() as directory:
        subprocess.run(arguments, cwd=directory, check=True, capture_output=True)
        for name in STROKE_PARAMS_GENERATED_FILES:
            actual = build / STROKE_PARAMS_GENERATED / name
            if actual.read_bytes() != (Path(directory) / name).read_bytes():
                raise ValueError("Generated stroke params lexer differs from pinned generator: " + name)
            files[str(actual)] = sha(actual)
    return {"arguments": arguments, "files_sha256": files}


def check_include_thin_p004(commands, build, source, overlay):
    """The include/richio.h, stroke_params.h, stroke_params_parser.h and template_fieldnames.h
    adapter, when compiled, includes the pinned generator's stroke_params_keywords.cpp (never
    compiled on its own), and both generated files are regenerated and byte-compared."""
    shim = overlay / INCLUDE_THIN_P004_SHIM
    compiled = any(Path(entry["file"]) == shim and any(
        "CMakeFiles/kicad-oracle.dir/" in token for token in entry["arguments"])
        for entry in commands)
    if any(Path(entry["file"]).name in STROKE_PARAMS_GENERATED_FILES for entry in commands):
        raise ValueError("stroke_params_keywords.cpp is compiled only through the include thin adapter")
    if not compiled:
        return None
    if "#include <stroke_params_keywords.cpp>" not in shim.read_text(encoding="utf-8"):
        raise ValueError("include thin adapter does not include the generated keyword tables")
    return verify_stroke_params_generated(build, source)


def check_reader_reference(commands, link_commands, source, build):
    required = {source / path for path in (
        "pcb_calculator/datafile_read_write.cpp", "common/dsnlexer.cpp",
        "common/richio.cpp", "common/exceptions.cpp")}
    required.add(build / "reader-generated/pcb_calculator_datafile_keywords.cpp")
    compiled = {Path(entry["file"]) for entry in commands if any(
        "CMakeFiles/calculator-reader-reference.dir/" in token for token in entry["arguments"])}
    if compiled != required:
        raise ValueError("Missing actual calculator-reader-reference compilation: " + repr(required - compiled))
    if not any("-o kicad-oracle" in command and "libcalculator-reader-reference.a" in command
               for command in link_commands):
        raise ValueError("Oracle does not link the actual calculator-reader-reference archive")


def check_kiplatform_unix_reference(commands, link_commands, source):
    """Require the unchanged pinned Unix drivers.cpp and sysinfo.cpp, compiled and linked."""
    required = {source / "libs/kiplatform/os/unix/drivers.cpp",
                source / "libs/kiplatform/os/unix/sysinfo.cpp"}
    compiled = {Path(entry["file"]) for entry in commands if any(
        "CMakeFiles/kiplatform-unix-reference.dir/" in token for token in entry["arguments"])}
    if compiled != required:
        raise ValueError("Missing actual kiplatform-unix-reference compilation: " + repr(required ^ compiled))
    if not any("-o kicad-oracle" in command and "libkiplatform-unix-reference.a" in command
               for command in link_commands):
        raise ValueError("Oracle does not link the actual kiplatform-unix-reference archive")


def check_sexpr_reference(commands, link_commands, source):
    """Require the unchanged pinned libs/sexpr/sexpr.cpp, compiled and linked."""
    required = {source / "libs/sexpr/sexpr.cpp"}
    compiled = {Path(entry["file"]) for entry in commands if any(
        "CMakeFiles/sexpr-reference.dir/" in token for token in entry["arguments"])}
    if compiled != required:
        raise ValueError("Missing actual sexpr-reference compilation: " + repr(required ^ compiled))
    if not any("-o kicad-oracle" in command and "libsexpr-reference.a" in command
               for command in link_commands):
        raise ValueError("Oracle does not link the actual sexpr-reference archive")


FONT_REFERENCE_SOURCES = (
    "common/font/font.cpp", "common/font/outline_font.cpp", "common/font/glyph.cpp",
    "common/font/outline_decomposer.cpp", "common/font/text_attributes.cpp",
    "common/markup_parser.cpp", "common/string_utils.cpp", "common/gal/color4d.cpp")


def check_font_reference(commands, link_commands, source):
    """Require the unchanged pinned font sources of the include/font adapter, compiled and linked."""
    required = {source / path for path in FONT_REFERENCE_SOURCES}
    compiled = {Path(entry["file"]) for entry in commands if any(
        "CMakeFiles/font-reference.dir/" in token for token in entry["arguments"])}
    if compiled != required:
        raise ValueError("Missing actual font-reference compilation: " + repr(required ^ compiled))
    if not any("-o kicad-oracle" in command and "libfont-reference.a" in command
               for command in link_commands):
        raise ValueError("Oracle does not link the actual font-reference archive")


KIPLATFORM_UNIX_UI_SOURCES = (
    "libs/kiplatform/os/unix/app.cpp", "libs/kiplatform/os/unix/environment.cpp",
    "libs/kiplatform/os/unix/io.cpp", "libs/kiplatform/os/unix/printing.cpp",
    "libs/kiplatform/os/unix/secrets.cpp", "libs/kiplatform/os/common/io.cpp")


def check_kiplatform_unix_ui_reference(commands, link_commands, source):
    """Require the unchanged pinned Linux kiplatform bodies of the unix ui adapter, compiled and
    linked with their external calls wrapped."""
    required = {source / path for path in KIPLATFORM_UNIX_UI_SOURCES}
    compiled = {Path(entry["file"]) for entry in commands if any(
        "CMakeFiles/kiplatform-unix-ui-reference.dir/" in token for token in entry["arguments"])}
    if compiled != required:
        raise ValueError("Missing actual kiplatform-unix-ui-reference compilation: "
                         + repr(required ^ compiled))
    if not any("-o kicad-oracle" in command and "libkiplatform-unix-ui-reference.a" in command
               and "--wrap=g_file_trash" in command for command in link_commands):
        raise ValueError("Oracle does not link the wrapped kiplatform-unix-ui-reference archive")


WXGTK_P001_SOURCE = "libs/kiplatform/port/wxgtk/wayland-pointer-constraints-unstable-v1.c"
WXGTK_P001_SHIM = "shims/kiplatform_wxgtk_p001.cpp"


def check_kiplatform_wxgtk_reference(commands, link_commands, source, overlay):
    """The optional wxgtk Wayland adapter: present only with the unchanged pinned .c and libwayland-client.

    The adapter is built only where the system libwayland-client headers exist. When it is,
    the oracle must also compile the pinned wayland-pointer-constraints-unstable-v1.c and link
    the system libwayland-client; neither may appear without the adapter.
    """
    def compiled(path):
        return any(Path(entry["file"]) == path and any(
            "CMakeFiles/kicad-oracle.dir/" in token for token in entry["arguments"])
            for entry in commands)

    shim, table = compiled(overlay / WXGTK_P001_SHIM), compiled(source / WXGTK_P001_SOURCE)
    if shim != table:
        raise ValueError("wxgtk Wayland adapter and its pinned interface tables must be compiled together")
    linked = any("-o kicad-oracle" in command and "wayland-client" in command
                 for command in link_commands)
    if shim != linked:
        raise ValueError("wxgtk Wayland adapter requires, and alone requires, the libwayland-client link")


IO_BASE_REFERENCE_SOURCES = ("common/io/io_base.cpp",)


def check_io_base_reference(commands, link_commands, source):
    """Require the unchanged pinned io_base.cpp of the include/io adapter, compiled and linked."""
    required = {source / path for path in IO_BASE_REFERENCE_SOURCES}
    compiled = {Path(entry["file"]) for entry in commands if any(
        "CMakeFiles/io-base-reference.dir/" in token for token in entry["arguments"])}
    if compiled != required:
        raise ValueError("Missing actual io-base-reference compilation: " + repr(required ^ compiled))
    if not any("-o kicad-oracle" in command and "libio-base-reference.a" in command
               for command in link_commands):
        raise ValueError("Oracle does not link the actual io-base-reference archive")


PROPERTIES_REFERENCE_SOURCES = (
    "common/properties/property_mgr.cpp", "common/properties/std_optional_variants.cpp",
    "common/properties/wx_any_utils.cpp", "common/kiid.cpp",
    "common/eda_units.cpp", "common/origin_transforms.cpp",
    "common/properties/color4d_variant.cpp", "common/properties/eda_angle_variant.cpp")


def check_properties_reference(commands, link_commands, source):
    """Require the unchanged pinned property system of the include/properties adapter."""
    required = {source / path for path in PROPERTIES_REFERENCE_SOURCES}
    compiled = {Path(entry["file"]) for entry in commands if any(
        "CMakeFiles/properties-reference.dir/" in token for token in entry["arguments"])}
    if compiled != required:
        raise ValueError("Missing actual properties-reference compilation: " + repr(required ^ compiled))
    if not any("-o kicad-oracle" in command and "libproperties-reference.a" in command
               for command in link_commands):
        raise ValueError("Oracle does not link the actual properties-reference archive")


def check_properties_source(commands, links, source, overlay):
    """One genuine copy of each owned/reference dependency; source adapter precedes the new unit in BOTH drivers.

    kiid.cpp supplies only the fixture's required KIID::KIID(const std::string&) closure.
    It is a reference dependency, not an owned Rust body or replacement library symbol.
    """
    paths = {source / path for path in (
        "common/properties/property_mgr.cpp", "common/properties/std_optional_variants.cpp",
        "common/properties/wx_any_utils.cpp", "common/kiid.cpp")}
    for path in paths:
        entries = [c for c in commands if Path(c["file"]) == path]
        if len(entries) != 1 or not any("CMakeFiles/properties-reference.dir/" in a
                                       for a in entries[0]["arguments"]):
            raise ValueError("Property source must compile once in genuine archive: " + str(path))
    adapter = overlay / "shims/properties_source_p002.cpp"
    for executable in ("kicad-oracle", "oracle-dispatch-test"):
        rows = [c for c in commands if Path(c["file"]) == adapter and any(
            "CMakeFiles/" + executable + ".dir/" in a for a in c["arguments"])]
        if len(rows) != 1:
            raise ValueError("Property source adapter missing/duplicated in " + executable)
        final = [line for line in links if "-o " + executable + " " in line]
        if len(final) != 1:
            raise ValueError("Missing property source driver link: " + executable)
        line = final[0]
        token = "shims/properties_source_p002.cpp.o"
        if line.count(token) != 1 or line.index("shims/kimath_src_shape_line_chain_p001.cpp.o") > line.index(token):
            raise ValueError("Property source adapter must follow accepted adapters")
        # The accepted property adapter precedes the newly integrated adapter in both drivers.
        following = [t for t in shlex.split(line.split(token, 1)[1])
                     if "shims/" in t and t.endswith(".cpp.o")]
        expected = ("common_io_p001.cpp.o", "kimath_include_geometry_p006.cpp.o",
                    "preview_items_pure_p001.cpp.o")
        if len(following) != len(expected) or not all(
                token.endswith("/shims/" + suffix) for token, suffix in zip(following, expected)):
            raise ValueError("Property source adapter must precede the integrated CSV/I/O, geometry and preview adapters")
        archives = [t for t in shlex.split(line) if t.endswith("libproperties-reference.a")]
        # CMake's accepted transitive closure repeats this SAME archive after eda-item-reference;
        # preserve those earlier link positions. There is one compiled body and archive identity.
        if len(archives) != 2 or len(set(archives)) != 1:
            raise ValueError("Property source driver must retain one genuine archive identity")
    # An adapter defines its registration and fixture functions only; owned bodies are never
    # pasted into it, included by it, renamed or replaced by a successful fixture operation.
    text = adapter.read_text(encoding="utf-8-sig")
    for symbol in ("PROPERTY_MANAGER::RegisterType(", "PROPERTY_MANAGER::Rebuild(",
                   "STD_OPTIONAL_INT_VARIANT_DATA::Eq(", "bool KiWxAnyEquals("):
        if symbol in text:
            raise ValueError("Adapter replaces a genuine property body: " + symbol)


EDA_ITEM_REFERENCE_SOURCES = ("common/eda_item.cpp",)


def check_eda_item_reference(commands, link_commands, source):
    """Require the unchanged pinned common/eda_item.cpp, a reference dependency whose static
    initialiser registers EDA_ITEM with the property system, compiled in its own archive and
    linked whole into kicad-oracle (nothing references the object, so a normal archive link
    would drop it and its initialiser)."""
    required = {source / path for path in EDA_ITEM_REFERENCE_SOURCES}
    compiled = {Path(entry["file"]) for entry in commands if any(
        "CMakeFiles/eda-item-reference.dir/" in token for token in entry["arguments"])}
    if compiled != required:
        raise ValueError("Missing actual eda-item-reference compilation: " + repr(required ^ compiled))
    # CMake's WHOLE_ARCHIVE feature: -Wl,--push-state,--whole-archive <archive> -Wl,--pop-state.
    if not any("-o kicad-oracle " in command and "--whole-archive" in command
               and "libeda-item-reference.a" in command for command in link_commands):
        raise ValueError("Oracle does not link the whole eda-item-reference archive")


PROPERTIES_BASELINE_TARGETS = {
    # The properties bootstrap executable: the driver, the subset registry and its adapter only.
    "oracle-properties-bootstrap": ("main.cpp", "protocol.cpp", "registry.cpp",
                                    "properties_baseline/properties_p002_bootstrap.cpp",
                                    "properties_baseline/instance_guard.cpp"),
    # The registry-baseline probe: the include/properties adapters and the probe registration.
    "oracle-properties-probe": ("main.cpp", "protocol.cpp", "registry.cpp",
                                "shims/properties_p002.cpp", "shims/properties_p001.cpp",
                                "properties_baseline/properties_baseline_probe.cpp"),
}


def check_properties_baseline(commands, bootstrap_link, overlay):
    """Require the properties bootstrap and probe executables to compile exactly their sources,
    each with the subset registry, and the bootstrap to link the properties foundation and no
    source that registers a class at static initialisation (bootstrap_link: its ninja commands)."""
    for target, sources in PROPERTIES_BASELINE_TARGETS.items():
        entries = [entry for entry in commands if any(
            "CMakeFiles/" + target + ".dir/" in token for token in entry["arguments"])]
        compiled = {Path(entry["file"]) for entry in entries}
        required = {overlay / path for path in sources}
        if compiled != required:
            raise ValueError("Unexpected " + target + " compilation: " + repr(required ^ compiled))
        if not all("-DORACLE_SUBSET_REGISTRY" in entry["arguments"] for entry in entries):
            raise ValueError(target + " must compile with the subset registry")
    final = [command for command in bootstrap_link if "-o oracle-properties-bootstrap " in command]
    if len(final) != 1 or "libproperties-reference.a" not in final[0]:
        raise ValueError("The properties bootstrap must link the actual properties-reference archive")
    if any(name in final[0] for name in ("libeda-item-reference.a", "--whole-archive")):
        raise ValueError("The properties bootstrap must not link a class-registering source")


PAGE_INFO_REFERENCE_SOURCES = ("common/page_info.cpp",)
INCLUDE_UI_P010_UNREACHABLE = "reference/printout_unreachable.cpp"


def check_page_info_reference(commands, link_commands, source, overlay):
    """Require the unchanged pinned page_info.cpp that the include/page_info.h and include/plotters
    adapters share (the genuine PAGE_INFO constructors), with only the fail-closed
    PRINTOUT_SETTINGS::Save and Load beside it, compiled and linked; its Mm2mils is
    properties-reference's."""
    required = {source / path for path in PAGE_INFO_REFERENCE_SOURCES}
    required.add(overlay / INCLUDE_UI_P010_UNREACHABLE)
    compiled = {Path(entry["file"]) for entry in commands if any(
        "CMakeFiles/page-info-reference.dir/" in token for token in entry["arguments"])}
    if compiled != required:
        raise ValueError("Missing actual page-info-reference compilation: " + repr(required ^ compiled))
    if "std::abort()" not in (overlay / INCLUDE_UI_P010_UNREACHABLE).read_text(encoding="utf-8"):
        raise ValueError("printout_unreachable.cpp must fail closed")
    if not any("-o kicad-oracle" in command and "libpage-info-reference.a" in command
               for command in link_commands):
        raise ValueError("Oracle does not link the actual page-info-reference archive")


COMMON_GAL_REFERENCE_SOURCES = ("common/gal/bitmap_texture.cpp",)
COMMON_GAL_CURSOR_SOURCES = ("common/gal/cursors.cpp",)
COMMON_GAL_PGM_DEFERRED = "reference/common_gal_pgm_deferred.cpp"


def check_common_gal_reference(commands, link_commands, source, overlay):
    """Require the unchanged pinned bitmap_texture.cpp of the common/gal adapter, compiled and
    linked, and with the wxgtk application ui adapter (which defines the genuine
    IsStockCursorOk) the unchanged pinned cursors.cpp beside only the fail-closed Pgm()."""
    def compiled_in_oracle(path):
        return any(Path(entry["file"]) == path and any(
            "CMakeFiles/kicad-oracle.dir/" in token for token in entry["arguments"])
            for entry in commands)

    required = {source / path for path in COMMON_GAL_REFERENCE_SOURCES}
    if compiled_in_oracle(overlay / WXGTK_UI_SHIM):
        required |= {source / path for path in COMMON_GAL_CURSOR_SOURCES}
        required.add(overlay / COMMON_GAL_PGM_DEFERRED)
    compiled = {Path(entry["file"]) for entry in commands if any(
        "CMakeFiles/common-gal-reference.dir/" in token for token in entry["arguments"])}
    if compiled != required:
        raise ValueError("Missing actual common-gal-reference compilation: " + repr(required ^ compiled))
    if "throw COMMON_GAL_PGM_DEFERRED" not in (overlay / COMMON_GAL_PGM_DEFERRED).read_text(
            encoding="utf-8"):
        raise ValueError("common_gal_pgm_deferred.cpp must fail closed")
    if not any("-o kicad-oracle" in command and "libcommon-gal-reference.a" in command
               for command in link_commands):
        raise ValueError("Oracle does not link the actual common-gal-reference archive")


SERIALIZABLE_REFERENCE_SOURCES = ("common/api/serializable.cpp",)


def check_serializable_reference(commands, link_commands, source):
    """Require the unchanged pinned serializable.cpp of the include/api adapter (SERIALIZABLE's
    key function, so its vtable and typeinfo), compiled and linked."""
    required = {source / path for path in SERIALIZABLE_REFERENCE_SOURCES}
    compiled = {Path(entry["file"]) for entry in commands if any(
        "CMakeFiles/serializable-reference.dir/" in token for token in entry["arguments"])}
    if compiled != required:
        raise ValueError("Missing actual serializable-reference compilation: " + repr(required ^ compiled))
    if not any("-o kicad-oracle" in command and "libserializable-reference.a" in command
               for command in link_commands):
        raise ValueError("Oracle does not link the actual serializable-reference archive")


LIBRARY_MANAGER_REFERENCE_SOURCES = ("common/libraries/library_manager.cpp",)
LIBRARY_MANAGER_UNREACHABLE = "reference/library_manager_unreachable.cpp"


def check_library_manager_reference(commands, link_commands, source, overlay):
    """Require the unchanged pinned library_manager.cpp of the include/libraries library_manager.h
    adapter (the genuine LIBRARY_MANAGER and LIBRARY_MANAGER_ADAPTER constructors, destructors and
    vtable), with only the fail-closed Pgm(), SETTINGS_MANAGER::Prj() and
    ExpandEnvVarSubstitutions beside it, compiled and linked."""
    required = {source / path for path in LIBRARY_MANAGER_REFERENCE_SOURCES}
    required.add(overlay / LIBRARY_MANAGER_UNREACHABLE)
    compiled = {Path(entry["file"]) for entry in commands if any(
        "CMakeFiles/library-manager-reference.dir/" in token for token in entry["arguments"])}
    if compiled != required:
        raise ValueError("Missing actual library-manager-reference compilation: " + repr(required ^ compiled))
    if (overlay / LIBRARY_MANAGER_UNREACHABLE).read_text(encoding="utf-8").count("std::abort()") != 3:
        raise ValueError("library_manager_unreachable.cpp must fail closed")
    if any(Path(entry["file"]) == source / LIBRARY_MANAGER_REFERENCE_SOURCES[0] and not any(
            "CMakeFiles/library-manager-reference.dir/" in token for token in entry["arguments"])
            for entry in commands):
        raise ValueError("library_manager.cpp is compiled only by library-manager-reference")
    if not any("-o kicad-oracle" in command and "liblibrary-manager-reference.a" in command
               for command in link_commands):
        raise ValueError("Oracle does not link the actual library-manager-reference archive")


KINNG_SHIMS = ("shims/kinng_include_p001.cpp", "shims/kinng_src_p001.cpp")
KINNG_RECORDED = "reference/kinng_recorded.cpp"


def check_kinng_reference(commands, link_commands, overlay):
    """The optional kinng adapter: present only with the unchanged pinned kinng.cpp, never libnng.

    The adapter is built only where the system nng headers exist. When it is, the recording TU
    must compile the pinned kinng.cpp by inclusion (no overlay replacement), and the oracle must
    not link libnng: every nng call KiCad makes goes to a recorder.
    """
    def compiled(path):
        return any(Path(entry["file"]) == path and any(
            "CMakeFiles/kicad-oracle.dir/" in token for token in entry["arguments"])
            for entry in commands)

    recorded = compiled(overlay / KINNG_RECORDED)
    if any(compiled(overlay / shim) != recorded for shim in KINNG_SHIMS):
        raise ValueError("kinng adapters and their recording translation unit must be compiled together")
    if recorded and "#include <kinng.cpp>" not in (overlay / KINNG_RECORDED).read_text(encoding="utf-8"):
        raise ValueError("kinng recording unit does not compile the actual pinned kinng.cpp")
    if any(Path(entry["file"]).name == "kinng.cpp" for entry in commands):
        raise ValueError("kinng.cpp is compiled only through the recording unit")
    if any("-o kicad-oracle" in command and ("-lnng" in command or "libnng" in command)
           for command in link_commands):
        raise ValueError("The oracle must not link libnng; kinng's nng calls are recorded")


WXGTK_UI_SHIM = "shims/kiplatform_wxgtk_ui_p001.cpp"
WXGTK_UI_SOURCES = ("ui.cpp", "touchpad.cpp", "webview.cpp")


def check_kiplatform_wxgtk_ui_reference(commands, overlay, source):
    """The optional wxgtk application ui adapter: built with the wxgtk Wayland adapter, compiling
    the unchanged pinned ui.cpp, touchpad.cpp and webview.cpp by inclusion only.

    Its recording translation unit includes the three sources after renaming the toolkit calls
    they make; none of them may be compiled on its own, and the adapter needs the interface tables
    the Wayland adapter's pinned .c defines.
    """
    def compiled(path):
        return any(Path(entry["file"]) == path and any(
            "CMakeFiles/kicad-oracle.dir/" in token for token in entry["arguments"])
            for entry in commands)

    recorded = compiled(overlay / WXGTK_UI_SHIM)
    if recorded != compiled(source / WXGTK_P001_SOURCE):
        raise ValueError("wxgtk ui adapter must be compiled exactly with the wxgtk Wayland adapter")
    if recorded:
        text = (overlay / WXGTK_UI_SHIM).read_text(encoding="utf-8")
        if any(f"#include <{name}>" not in text for name in WXGTK_UI_SOURCES):
            raise ValueError("wxgtk ui adapter does not compile the actual pinned sources")
    if any(Path(entry["file"]).name in WXGTK_UI_SOURCES
           and Path(entry["file"]).parent.name == "wxgtk" for entry in commands):
        raise ValueError("wxgtk ui sources are compiled only through the recording unit")


IO_IDF_REFERENCE_SOURCES = tuple("common/io/idf/" + name for name in
                                 ("idf_common.cpp", "idf_helpers.cpp", "idf_outlines.cpp"))


def check_io_idf_reference(commands, link_commands, source):
    """Require genuine, uniquely compiled IDF constructor sources and their linked archive."""
    idf_sources = {source / path for path in IO_IDF_REFERENCE_SOURCES}
    idf_compiled = {Path(e["file"]) for e in commands if any(
        "CMakeFiles/io-idf-reference.dir/" in t for t in e["arguments"])}
    if idf_compiled != idf_sources:
        raise ValueError("Missing genuine IDF fixture constructor sources")
    if any(Path(e["file"]) in idf_sources and not any(
            "CMakeFiles/io-idf-reference.dir/" in t for t in e["arguments"]) for e in commands):
        raise ValueError("IDF sources must be compiled only by io-idf-reference")
    if not any("-o kicad-oracle" in c and "libio-idf-reference.a" in c for c in link_commands):
        raise ValueError("Oracle must link io-idf-reference")


COMMON_IO_WRAPPED_SYMBOLS = (
    '_ZN18wxFFileInputStreamC1ERK8wxStringS2_', '_ZN18wxFFileInputStreamD1Ev',
    '_ZNK18wxFFileInputStream4IsOkEv', '_ZNK13wxInputStream3EofEv',
    '_ZNK18wxFFileInputStream9GetLengthEv', '_ZN13wxInputStream5SeekIEl10wxSeekMode',
    '_ZN13wxInputStream4ReadEPvm', '_ZN13wxInputStream7ReadAllEPvm',
    '_ZN17wxTextInputStream8ReadLineEv', '_ZN8wxString4TrimEb',
)


def check_common_io_reference(commands, links, source, overlay, build):
    required = {source / 'common/io/csv.cpp', source / 'common/io/io_utils.cpp'}
    for path in required:
        entries = [e for e in commands if Path(e['file']) == path]
        if len(entries) != 1 or not any('CMakeFiles/common-io-reference.dir/' in t for t in entries[0]['arguments']):
            raise ValueError('CSV/I/O source must compile unchanged exactly once: ' + str(path))
    links = links + subprocess.check_output(
        ['ninja', '-C', str(build), '-t', 'commands', 'oracle-dispatch-test'], text=True).splitlines()
    for command in links:
        check_flags(shlex.split(command))
    adapter = str(overlay / 'shims/common_io_p001.cpp')
    for target in ('kicad-oracle', 'oracle-dispatch-test'):
        selected = sorted(set(c for c in links if '-o ' + target + ' ' in c))
        if len(selected) != 1 or selected[0].count('libcommon-io-reference.a') != 1:
            raise ValueError('Missing unique genuine CSV/I/O archive link: ' + target)
        tokens = shlex.split(selected[0])
        objects = [t for t in tokens if '/shims/' in t and t.endswith('.o')]
        suffixes = ('common_io_p001.cpp.o', 'kimath_include_geometry_p006.cpp.o',
                    'preview_items_pure_p001.cpp.o')
        if len(objects) < len(suffixes) or not all(
                token.endswith('/shims/' + suffix) for token, suffix in zip(objects[-len(suffixes):], suffixes)):
            raise ValueError('CSV/I/O adapter must follow accepted adapters and precede the integrated geometry and preview: ' + target)
        for symbol in COMMON_IO_WRAPPED_SYMBOLS:
            if tokens.count('-Wl,--wrap=' + symbol) != 1:
                raise ValueError('Missing unique forwarding CSV/I/O host binding: ' + symbol)
    if sum(e['file'] == adapter for e in commands) != 2:
        raise ValueError('Missing CSV/I/O adapter in both executables')
    probe = str(overlay / 'test_common_io_liveness.cpp')
    if sum(e['file'] == probe for e in commands) != 1:
        raise ValueError('Missing genuine source-bound CSV/I/O liveness probe')
    probe_commands = subprocess.check_output(
        ['ninja', '-C', str(build), '-t', 'commands', 'oracle-common-io-liveness'], text=True).splitlines()
    for command in probe_commands:
        check_flags(shlex.split(command))
    if not any('-o oracle-common-io-liveness ' in c and c.count('libcommon-io-reference.a') == 1
               for c in probe_commands):
        raise ValueError('Liveness probe must link the genuine CSV/I/O archive')


def check_geometry_utils_source(commands, links, source, overlay, build):
    from geometry_utils_outcode import extract as outcode_fragment
    from geometry_utils_collision_guard import extract as collision_fragment
    expected = ((source / 'libs/kimath/src/geometry/geometry_utils.cpp', 'kimath'),
                (source / 'libs/kimath/src/geometry/shape_collisions.cpp', 'kimath'),
                (overlay / 'shims/geometry_utils_source.cpp', 'geometry-utils-source-adapter'))
    for path, owner in expected:
        rows = [r for r in commands if Path(r['file']) == path]
        if len(rows) != 1 or not any('CMakeFiles/' + owner + '.dir/' in t for t in rows[0]['arguments']):
            raise ValueError('Geometry-utils unique compilation owner: ' + str(path))
    for driver in ('kicad-oracle', 'oracle-dispatch-test'):
        selected = set(c for c in links if '-o ' + driver + ' ' in c)
        if len(selected) != 1:
            raise ValueError('Geometry-utils missing final driver link: ' + driver)
        tokens = shlex.split(next(iter(selected)))
        suffixes = ('libpreview-items-pure-reference.a', 'libconvex-hull-adapter.a',
                    'libgeometry-pure-p002-adapter.a', 'libgeometry-utils-source-adapter.a')
        positions = []
        for suffix in suffixes:
            matches = [i for i, token in enumerate(tokens) if token.endswith(suffix)]
            if len(matches) != 1:
                raise ValueError('Geometry-utils missing/duplicate archive: ' + suffix)
            positions.extend(matches)
        if positions != sorted(positions) or not any(t.endswith('libkimath.a') for t in tokens[positions[-1]+1:]):
            raise ValueError('Geometry-utils changed accepted archive order/resolution')
    result = {}
    for filename, upstream, extract in (
            ('geometry-utils-outcode.inc', 'geometry_utils.cpp', outcode_fragment),
            ('geometry-utils-collision-guard.inc', 'shape_collisions.cpp', collision_fragment)):
        raw = source / 'libs/kimath/src/geometry' / upstream
        generated = build / filename
        if generated.read_bytes() != extract(raw.read_bytes()):
            raise ValueError('Geometry-utils generated fragment differs from pin: ' + filename)
        result[filename] = {'upstream': str(raw), 'source_sha256': sha(raw), 'generated_sha256': sha(generated)}
    return result


def audit(build, source, overlay):
    manifest, manifest_sha = verify_source(source)
    database = json.loads((build / "compile_commands.json").read_text(encoding="utf-8"))
    if not database:
        raise ValueError("Empty compile database")
    generated = None
    commands = []
    compilers = set()
    targets = set()
    for entry in database:
        tokens = entry.get("arguments") or shlex.split(entry["command"])
        check_flags(tokens)
        for required in ("-fno-fast-math", "-ffp-contract=off"):
            if required not in tokens:
                raise ValueError("Missing " + required + " for " + entry["file"])
        path = Path(entry["file"]).resolve()
        if path.is_relative_to(source):
            if path.relative_to(source).as_posix() not in manifest["files"]:
                raise ValueError("Unpinned reference compilation: " + str(path))
        elif not path.is_relative_to(overlay):
            if path != build / "reader-generated/pcb_calculator_datafile_keywords.cpp":
                raise ValueError("Unexpected compilation outside pinned source/overlay: " + str(path))
            generated = verify_reader_generated(build, source)
        for target in ("core", "clipper2", "kimath", "fmt", "iec60664-reference", "resistor-reference",
                       "calculator-reader-reference", "kiplatform-unix-reference", "sexpr-reference",
                       "font-reference", "kiplatform-unix-ui-reference", "io-base-reference",
                       "page-info-reference", "common-gal-reference", "serializable-reference",
                       "library-manager-reference", "io-idf-reference", "common-io-reference", "kicad-oracle"):
            if any("CMakeFiles/" + target + ".dir/" in token for token in tokens):
                if (target == "iec60664-reference" and path != source /
                        "pcb_calculator/calculator_panels/iec60664.cpp"):
                    raise ValueError("IEC60664 reference target must compile the actual pinned source")
                targets.add(target)
        compilers.add(tokens[0])
        commands.append({"file": str(path), "arguments": tokens})
    if targets != {"core", "clipper2", "kimath", "fmt", "iec60664-reference", "resistor-reference",
                   "calculator-reader-reference", "kiplatform-unix-reference", "sexpr-reference",
                   "font-reference", "kiplatform-unix-ui-reference", "io-base-reference",
                   "page-info-reference", "common-gal-reference", "serializable-reference",
                       "library-manager-reference", "io-idf-reference", "common-io-reference", "kicad-oracle"}:
        raise ValueError("Unexpected reference target closure: " + repr(targets))
    link_commands = subprocess.check_output(
        ["ninja", "-C", str(build), "-t", "commands", "kicad-oracle"], text=True).splitlines()
    for command in link_commands:
        check_flags(shlex.split(command))
    if not any("-o kicad-oracle" in command and "libkimath.a" in command
               for command in link_commands):
        raise ValueError("Oracle does not link the actual kimath archive")
    if not any("-o kicad-oracle" in command and "libiec60664-reference.a" in command
               for command in link_commands):
        raise ValueError("Oracle does not link the actual IEC60664 archive")
    check_resistor_reference(commands, link_commands, source, overlay)
    check_reader_reference(commands, link_commands, source, build)
    check_kiplatform_unix_reference(commands, link_commands, source)
    check_sexpr_reference(commands, link_commands, source)
    check_font_reference(commands, link_commands, source)
    check_kiplatform_unix_ui_reference(commands, link_commands, source)
    check_kiplatform_wxgtk_reference(commands, link_commands, source, overlay)
    check_io_base_reference(commands, link_commands, source)
    check_page_info_reference(commands, link_commands, source, overlay)
    check_serializable_reference(commands, link_commands, source)
    check_kinng_reference(commands, link_commands, overlay)
    check_properties_reference(commands, link_commands, source)
    property_dispatch_links = subprocess.check_output(
        ["ninja", "-C", str(build), "-t", "commands", "oracle-dispatch-test"],
        text=True).splitlines()
    check_properties_source(commands, link_commands + property_dispatch_links, source, overlay)
    geometry_utils_generated = check_geometry_utils_source(
        commands, link_commands + property_dispatch_links, source, overlay, build)
    check_eda_item_reference(commands, link_commands, source)
    bootstrap_link = subprocess.check_output(
        ["ninja", "-C", str(build), "-t", "commands", "oracle-properties-bootstrap"],
        text=True).splitlines()
    for command in bootstrap_link:
        check_flags(shlex.split(command))
    check_properties_baseline(commands, bootstrap_link, overlay)
    check_kiplatform_wxgtk_ui_reference(commands, overlay, source)
    check_common_gal_reference(commands, link_commands, source, overlay)
    stroke_params_generated = check_include_thin_p004(commands, build, source, overlay)
    check_library_manager_reference(commands, link_commands, source, overlay)
    check_common_io_reference(commands, link_commands, source, overlay, build)
    check_io_idf_reference(commands, link_commands, source)
    overlay_files = {p.relative_to(overlay).as_posix(): sha(p) for p in sorted(overlay.rglob("*"))
                     if p.is_file() and "__pycache__" not in p.parts and p.suffix != ".pyc"}
    result = {
        "schema": 1, "kicad_pin": KICAD_PIN, "source_manifest_sha256": manifest_sha,
        "reference_source": str(source), "reference_file_count": len(manifest["files"]),
        "overlay_revision": manifest["overlay_revision"],
        "overlay_dirty_at_export": manifest["overlay_dirty_at_export"],
        "overlay_files_sha256": overlay_files,
        "compilers": {c: subprocess.check_output([c, "--version"], text=True).strip()
                      for c in sorted(compilers)},
        "compiler_targets": {c: subprocess.check_output([c, "-dumpmachine"], text=True).strip()
                             for c in sorted(compilers)},
        "wx_version": subprocess.check_output(["wx-config", "--version"], text=True).strip(),
        "system_libc_version": subprocess.check_output(["getconf", "GNU_LIBC_VERSION"], text=True).strip(),
        "cmake_version": subprocess.check_output(["cmake", "--version"], text=True).strip(),
        "compile_commands": commands, "build_commands": link_commands,
        "reader_generated": generated,
        "geometry_utils_generated": geometry_utils_generated,
        "stroke_params_generated": stroke_params_generated,
        "config_h_sha256": sha(build / "config.h"),
        "floating_point": {"contract": "off", "fast_math": False},
        "system_libraries": "wxWidgets, C/C++ runtimes and libm are distribution binaries; not rebuilt",
    }
    encoded = json.dumps(result, sort_keys=True, separators=(",", ":"))
    write_changed(build / "oracle-provenance.json", encoded + "\n")
    write_changed(build / "oracle_provenance.h",
                  '// Generated by the oracle build audit.\n#pragma once\n'
                  'inline constexpr const char* ORACLE_PROVENANCE = R"ORACLE('
                  + encoded + ')ORACLE";\n')
    print(f"Oracle audit: {len(database)} compilations, pin {KICAD_PIN}, strict FP flags verified")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build", type=Path, required=True)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--overlay", type=Path, required=True)
    args = parser.parse_args()
    audit(args.build.resolve(), args.source.resolve(), args.overlay.resolve())


if __name__ == "__main__":
    main()
