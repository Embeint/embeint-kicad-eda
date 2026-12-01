#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Regression checks for unsafe flags and source corruption, with no compiler needed."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import shutil
import unittest

from audit import (audit, check_flags, verify_source, check_resistor_reference,
                   check_reader_reference, check_kiplatform_unix_reference,
                   check_sexpr_reference, check_font_reference, FONT_REFERENCE_SOURCES,
                   check_io_base_reference, IO_BASE_REFERENCE_SOURCES,
                   check_properties_reference, PROPERTIES_REFERENCE_SOURCES,
                   check_page_info_reference, PAGE_INFO_REFERENCE_SOURCES,
                   INCLUDE_UI_P010_UNREACHABLE, verify_reader_generated,
                   check_common_gal_reference, COMMON_GAL_REFERENCE_SOURCES,
                   COMMON_GAL_CURSOR_SOURCES, COMMON_GAL_PGM_DEFERRED, WXGTK_UI_SHIM,
                   check_include_thin_p004, INCLUDE_THIN_P004_SHIM,
                   check_serializable_reference, SERIALIZABLE_REFERENCE_SOURCES,
                   check_library_manager_reference, LIBRARY_MANAGER_REFERENCE_SOURCES,
                   LIBRARY_MANAGER_UNREACHABLE,
                   check_properties_baseline, PROPERTIES_BASELINE_TARGETS,
                   check_eda_item_reference, EDA_ITEM_REFERENCE_SOURCES)
from pin import KICAD_PIN, SOURCE_PATHS


class Guards(unittest.TestCase):
    def test_reader_requires_real_parser_reader_and_archive(self):
        source = Path("/reference")
        build = Path("/build")
        paths = [source / path for path in ("pcb_calculator/datafile_read_write.cpp",
                 "common/dsnlexer.cpp", "common/richio.cpp", "common/exceptions.cpp")]
        paths.append(build / "reader-generated/pcb_calculator_datafile_keywords.cpp")
        commands = [{"file": str(path), "arguments": ["g++", "-o",
                    "CMakeFiles/calculator-reader-reference.dir/object.o"]} for path in paths]
        link = ["g++ -o kicad-oracle libcalculator-reader-reference.a"]
        check_reader_reference(commands, link, source, build)
        for index in range(len(commands)):
            with self.subTest(missing=index), self.assertRaisesRegex(ValueError, "compilation"):
                check_reader_reference(commands[:index] + commands[index + 1:], link, source, build)
        with self.assertRaisesRegex(ValueError, "archive"):
            check_reader_reference(commands, ["g++ -o kicad-oracle"], source, build)

    def test_kiplatform_unix_requires_both_pinned_sources_and_archive(self):
        source = Path("/reference")
        paths = [source / "libs/kiplatform/os/unix/drivers.cpp",
                 source / "libs/kiplatform/os/unix/sysinfo.cpp"]
        commands = [{"file": str(path), "arguments": ["g++", "-o",
                    "CMakeFiles/kiplatform-unix-reference.dir/object.o"]} for path in paths]
        link = ["g++ -o kicad-oracle libkiplatform-unix-reference.a"]
        check_kiplatform_unix_reference(commands, link, source)
        for index in range(len(commands)):
            with self.subTest(missing=index), self.assertRaisesRegex(ValueError, "compilation"):
                check_kiplatform_unix_reference(commands[:index] + commands[index + 1:], link, source)
        substitute = commands + [{"file": "/overlay/sysinfo.cpp", "arguments": [
            "g++", "-o", "CMakeFiles/kiplatform-unix-reference.dir/extra.o"]}]
        with self.assertRaisesRegex(ValueError, "compilation"):
            check_kiplatform_unix_reference(substitute, link, source)
        with self.assertRaisesRegex(ValueError, "archive"):
            check_kiplatform_unix_reference(commands, ["g++ -o kicad-oracle"], source)

    def test_sexpr_requires_the_pinned_source_and_archive(self):
        source = Path("/reference")
        commands = [{"file": str(source / "libs/sexpr/sexpr.cpp"), "arguments": [
            "g++", "-o", "CMakeFiles/sexpr-reference.dir/object.o"]}]
        link = ["g++ -o kicad-oracle libsexpr-reference.a"]
        check_sexpr_reference(commands, link, source)
        with self.assertRaisesRegex(ValueError, "compilation"):
            check_sexpr_reference([], link, source)
        substitute = commands + [{"file": "/overlay/sexpr_parser.cpp", "arguments": [
            "g++", "-o", "CMakeFiles/sexpr-reference.dir/extra.o"]}]
        with self.assertRaisesRegex(ValueError, "compilation"):
            check_sexpr_reference(substitute, link, source)
        with self.assertRaisesRegex(ValueError, "archive"):
            check_sexpr_reference(commands, ["g++ -o kicad-oracle"], source)

    def test_font_requires_every_pinned_source_and_archive(self):
        source = Path("/reference")
        commands = [{"file": str(source / path), "arguments": [
            "g++", "-o", "CMakeFiles/font-reference.dir/object.o"]} for path in FONT_REFERENCE_SOURCES]
        link = ["g++ -o kicad-oracle libfont-reference.a"]
        check_font_reference(commands, link, source)
        for index in range(len(commands)):
            with self.subTest(missing=index), self.assertRaisesRegex(ValueError, "compilation"):
                check_font_reference(commands[:index] + commands[index + 1:], link, source)
        substitute = commands + [{"file": "/overlay/font.cpp", "arguments": [
            "g++", "-o", "CMakeFiles/font-reference.dir/extra.o"]}]
        with self.assertRaisesRegex(ValueError, "compilation"):
            check_font_reference(substitute, link, source)
        with self.assertRaisesRegex(ValueError, "archive"):
            check_font_reference(commands, ["g++ -o kicad-oracle"], source)

    def test_io_base_requires_the_pinned_source_and_archive(self):
        source = Path("/reference")
        commands = [{"file": str(source / path), "arguments": [
            "g++", "-o", "CMakeFiles/io-base-reference.dir/object.o"]} for path in IO_BASE_REFERENCE_SOURCES]
        link = ["g++ -o kicad-oracle libio-base-reference.a"]
        check_io_base_reference(commands, link, source)
        with self.assertRaisesRegex(ValueError, "compilation"):
            check_io_base_reference([], link, source)
        substitute = commands + [{"file": "/overlay/io_base.cpp", "arguments": [
            "g++", "-o", "CMakeFiles/io-base-reference.dir/extra.o"]}]
        with self.assertRaisesRegex(ValueError, "compilation"):
            check_io_base_reference(substitute, link, source)
        with self.assertRaisesRegex(ValueError, "archive"):
            check_io_base_reference(commands, ["g++ -o kicad-oracle"], source)

    def test_properties_requires_the_pinned_sources_and_archive(self):
        source = Path("/reference")
        commands = [{"file": str(source / path), "arguments": [
            "g++", "-o", "CMakeFiles/properties-reference.dir/object.o"]}
            for path in PROPERTIES_REFERENCE_SOURCES]
        link = ["g++ -o kicad-oracle libproperties-reference.a"]
        check_properties_reference(commands, link, source)
        with self.assertRaisesRegex(ValueError, "compilation"):
            check_properties_reference(commands[1:], link, source)
        substitute = commands + [{"file": "/overlay/property_mgr.cpp", "arguments": [
            "g++", "-o", "CMakeFiles/properties-reference.dir/extra.o"]}]
        with self.assertRaisesRegex(ValueError, "compilation"):
            check_properties_reference(substitute, link, source)
        with self.assertRaisesRegex(ValueError, "archive"):
            check_properties_reference(commands, ["g++ -o kicad-oracle"], source)

    def test_eda_item_requires_the_pinned_source_and_whole_archive(self):
        source = Path("/reference")
        commands = [{"file": str(source / path), "arguments": [
            "g++", "-o", "CMakeFiles/eda-item-reference.dir/object.o"]}
            for path in EDA_ITEM_REFERENCE_SOURCES]
        link = ["g++ -o kicad-oracle  libkimath.a -Wl,--whole-archive libeda-item-reference.a "
                "-Wl,--no-whole-archive"]
        check_eda_item_reference(commands, link, source)
        with self.assertRaisesRegex(ValueError, "compilation"):
            check_eda_item_reference([], link, source)
        substitute = commands + [{"file": "/overlay/eda_item.cpp", "arguments": [
            "g++", "-o", "CMakeFiles/eda-item-reference.dir/extra.o"]}]
        with self.assertRaisesRegex(ValueError, "compilation"):
            check_eda_item_reference(substitute, link, source)
        for bad in ("g++ -o kicad-oracle  libkimath.a libeda-item-reference.a",
                    "g++ -o oracle-properties-probe  -Wl,--whole-archive libeda-item-reference.a"):
            with self.subTest(link=bad), self.assertRaisesRegex(ValueError, "whole"):
                check_eda_item_reference(commands, [bad], source)

    def test_properties_baseline_executables_compile_and_link_only_their_closure(self):
        overlay = Path("/overlay")
        commands = [{"file": str(overlay / path), "arguments": [
            "g++", "-DORACLE_SUBSET_REGISTRY", "-o", "CMakeFiles/" + target + ".dir/object.o"]}
            for target, sources in PROPERTIES_BASELINE_TARGETS.items() for path in sources]
        link = ["g++ -o oracle-properties-bootstrap  libproperties-reference.a libkimath.a"]
        check_properties_baseline(commands, link, overlay)
        with self.assertRaisesRegex(ValueError, "compilation"):
            check_properties_baseline(commands[1:], link, overlay)
        extra = commands + [{"file": str(overlay / "shims/view_p001.cpp"), "arguments": [
            "g++", "-DORACLE_SUBSET_REGISTRY", "-o",
            "CMakeFiles/oracle-properties-bootstrap.dir/extra.o"]}]
        with self.assertRaisesRegex(ValueError, "compilation"):
            check_properties_baseline(extra, link, overlay)
        full = [dict(entry, arguments=[t for t in entry["arguments"] if t != "-DORACLE_SUBSET_REGISTRY"])
                if entry["file"].endswith("registry.cpp") else entry for entry in commands]
        with self.assertRaisesRegex(ValueError, "subset registry"):
            check_properties_baseline(full, link, overlay)
        for bad in (["g++ -o oracle-properties-bootstrap  libkimath.a"],
                    [link[0] + " -Wl,--whole-archive libeda-item-reference.a -Wl,--no-whole-archive"],
                    ["g++ -o kicad-oracle libproperties-reference.a"]):
            with self.subTest(link=bad), self.assertRaises(ValueError):
                check_properties_baseline(commands, bad, overlay)

    def test_page_info_requires_the_pinned_sources_and_archive(self):
        source = Path("/reference")
        with tempfile.TemporaryDirectory() as directory:
            overlay = Path(directory)
            unreachable = overlay / INCLUDE_UI_P010_UNREACHABLE
            unreachable.parent.mkdir(parents=True)
            unreachable.write_text("std::abort();\n", encoding="utf-8")
            files = [source / path for path in PAGE_INFO_REFERENCE_SOURCES] + [unreachable]
            commands = [{"file": str(path), "arguments": [
                "g++", "-o", "CMakeFiles/page-info-reference.dir/object.o"]} for path in files]
            link = ["g++ -o kicad-oracle libpage-info-reference.a"]
            check_page_info_reference(commands, link, source, overlay)
            with self.assertRaisesRegex(ValueError, "compilation"):
                check_page_info_reference([], link, source, overlay)
            with self.assertRaisesRegex(ValueError, "compilation"):
                check_page_info_reference(commands[:-1], link, source, overlay)
            substitute = commands + [{"file": "/overlay/page_info.cpp", "arguments": [
                "g++", "-o", "CMakeFiles/page-info-reference.dir/extra.o"]}]
            with self.assertRaisesRegex(ValueError, "compilation"):
                check_page_info_reference(substitute, link, source, overlay)
            with self.assertRaisesRegex(ValueError, "archive"):
                check_page_info_reference(commands, ["g++ -o kicad-oracle"], source, overlay)
            unreachable.write_text("return;\n", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "fail closed"):
                check_page_info_reference(commands, link, source, overlay)

    def test_common_gal_requires_the_pinned_sources_and_archive(self):
        source = Path("/reference")
        with tempfile.TemporaryDirectory() as directory:
            overlay = Path(directory)
            pgm = overlay / COMMON_GAL_PGM_DEFERRED
            pgm.parent.mkdir(parents=True)
            pgm.write_text("throw COMMON_GAL_PGM_DEFERRED{};\n", encoding="utf-8")

            def archive(paths):
                return [{"file": str(path), "arguments": [
                    "g++", "-o", "CMakeFiles/common-gal-reference.dir/object.o"]} for path in paths]

            texture = [source / path for path in COMMON_GAL_REFERENCE_SOURCES]
            cursors = [source / path for path in COMMON_GAL_CURSOR_SOURCES] + [pgm]
            ui = [{"file": str(overlay / WXGTK_UI_SHIM), "arguments": [
                "g++", "-o", "CMakeFiles/kicad-oracle.dir/ui.o"]}]
            link = ["g++ -o kicad-oracle libcommon-gal-reference.a"]
            # Without the wxgtk ui adapter only bitmap_texture.cpp; with it, cursors.cpp too.
            check_common_gal_reference(archive(texture), link, source, overlay)
            check_common_gal_reference(archive(texture + cursors) + ui, link, source, overlay)
            with self.assertRaisesRegex(ValueError, "compilation"):
                check_common_gal_reference(archive(texture) + ui, link, source, overlay)
            with self.assertRaisesRegex(ValueError, "compilation"):
                check_common_gal_reference(archive(texture + cursors), link, source, overlay)
            with self.assertRaisesRegex(ValueError, "compilation"):
                check_common_gal_reference([], link, source, overlay)
            with self.assertRaisesRegex(ValueError, "archive"):
                check_common_gal_reference(archive(texture), ["g++ -o kicad-oracle"], source,
                                           overlay)
            pgm.write_text("return *static_cast<PGM_BASE*>( nullptr );\n", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "fail closed"):
                check_common_gal_reference(archive(texture), link, source, overlay)

    def test_serializable_requires_the_pinned_source_and_archive(self):
        source = Path("/reference")
        commands = [{"file": str(source / path), "arguments": [
            "g++", "-o", "CMakeFiles/serializable-reference.dir/object.o"]}
            for path in SERIALIZABLE_REFERENCE_SOURCES]
        link = ["g++ -o kicad-oracle libserializable-reference.a"]
        check_serializable_reference(commands, link, source)
        with self.assertRaisesRegex(ValueError, "compilation"):
            check_serializable_reference([], link, source)
        substitute = commands + [{"file": "/overlay/serializable.cpp", "arguments": [
            "g++", "-o", "CMakeFiles/serializable-reference.dir/extra.o"]}]
        with self.assertRaisesRegex(ValueError, "compilation"):
            check_serializable_reference(substitute, link, source)
        with self.assertRaisesRegex(ValueError, "archive"):
            check_serializable_reference(commands, ["g++ -o kicad-oracle"], source)

    def test_io_idf_requires_genuine_sources_unique_compilation_and_archive(self):
        from audit import check_io_idf_reference, IO_IDF_REFERENCE_SOURCES
        source = Path("/reference")
        commands = [{"file": str(source / path), "arguments": [
            "g++", "-o", "CMakeFiles/io-idf-reference.dir/object.o"]}
                    for path in IO_IDF_REFERENCE_SOURCES]
        link = ["g++ -o kicad-oracle libio-idf-reference.a"]
        check_io_idf_reference(commands, link, source)
        with self.assertRaisesRegex(ValueError, "genuine IDF"):
            check_io_idf_reference(commands[:-1], link, source)
        twice = commands + [{"file": str(source / IO_IDF_REFERENCE_SOURCES[0]),
                             "arguments": ["g++", "CMakeFiles/kicad-oracle.dir/duplicate.o"]}]
        with self.assertRaisesRegex(ValueError, "compiled only"):
            check_io_idf_reference(twice, link, source)
        with self.assertRaisesRegex(ValueError, "must link"):
            check_io_idf_reference(commands, ["g++ -o kicad-oracle"], source)

    def test_library_manager_requires_the_pinned_source_and_archive(self):
        source = Path("/reference")
        with tempfile.TemporaryDirectory() as directory:
            overlay = Path(directory)
            unreachable = overlay / LIBRARY_MANAGER_UNREACHABLE
            unreachable.parent.mkdir(parents=True)
            unreachable.write_text("std::abort();\n" * 3, encoding="utf-8")
            files = [source / path for path in LIBRARY_MANAGER_REFERENCE_SOURCES] + [unreachable]
            commands = [{"file": str(path), "arguments": [
                "g++", "-o", "CMakeFiles/library-manager-reference.dir/object.o"]} for path in files]
            link = ["g++ -o kicad-oracle liblibrary-manager-reference.a"]
            check_library_manager_reference(commands, link, source, overlay)
            with self.assertRaisesRegex(ValueError, "compilation"):
                check_library_manager_reference(commands[:-1], link, source, overlay)
            substitute = commands + [{"file": "/overlay/library_manager.cpp", "arguments": [
                "g++", "-o", "CMakeFiles/library-manager-reference.dir/extra.o"]}]
            with self.assertRaisesRegex(ValueError, "compilation"):
                check_library_manager_reference(substitute, link, source, overlay)
            twice = commands + [{"file": str(files[0]), "arguments": [
                "g++", "-o", "CMakeFiles/kicad-oracle.dir/object.o"]}]
            with self.assertRaisesRegex(ValueError, "compiled only"):
                check_library_manager_reference(twice, link, source, overlay)
            with self.assertRaisesRegex(ValueError, "archive"):
                check_library_manager_reference(commands, ["g++ -o kicad-oracle"], source, overlay)
            unreachable.write_text("std::abort();\nreturn {};\n", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "fail closed"):
                check_library_manager_reference(commands, link, source, overlay)

    @unittest.skipUnless(shutil.which("cmake"), "CMake regenerates the fixture lexer")
    def test_generated_reader_source_is_regenerated_and_byte_checked(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "source"
            build = root / "build"
            generator = source / "cmake/BuildSteps/TokenList2DsnLexer.cmake"
            generator.parent.mkdir(parents=True)
            generator.write_text('file(WRITE "${outHeaderFile}" "header\\n")\n'
                                 'file(WRITE "${outCppFile}" "source\\n")\n', encoding="utf-8")
            generated = build / "reader-generated"
            generated.mkdir(parents=True)
            header = generated / "pcb_calculator_datafile_lexer.h"
            cpp = generated / "pcb_calculator_datafile_keywords.cpp"
            header.write_bytes(b"header\n")
            cpp.write_bytes(b"source\n")
            verify_reader_generated(build, source)
            for path in (header, cpp):
                original = path.read_bytes()
                path.write_bytes(b"changed")
                with self.subTest(path=path), self.assertRaisesRegex(ValueError, "differs"):
                    verify_reader_generated(build, source)
                self.assertEqual(path.read_bytes(), b"changed", "audit must not repair a corrupted output")
                path.write_bytes(original)

    @unittest.skipUnless(shutil.which("cmake"), "CMake regenerates the fixture lexer")
    def test_include_thin_adapter_includes_the_regenerated_stroke_lexer(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source, build, overlay = (root / name for name in ("source", "build", "overlay"))
            generator = source / "cmake/BuildSteps/TokenList2DsnLexer.cmake"
            generator.parent.mkdir(parents=True)
            generator.write_text('file(WRITE "${outHeaderFile}" "header ${exportMacro}\\n")\n'
                                 'file(WRITE "${outCppFile}" "source ${enum}\\n")\n',
                                 encoding="utf-8")
            generated = build / "stroke-params-generated"
            generated.mkdir(parents=True)
            header = generated / "stroke_params_lexer.h"
            cpp = generated / "stroke_params_keywords.cpp"
            header.write_bytes(b"header KICOMMON_API\n")
            cpp.write_bytes(b"source STROKEPARAMS_T\n")
            shim = overlay / INCLUDE_THIN_P004_SHIM
            shim.parent.mkdir(parents=True)
            shim.write_text("#include <stroke_params_keywords.cpp>\n", encoding="utf-8")
            commands = [{"file": str(shim), "arguments": [
                "g++", "-o", "CMakeFiles/kicad-oracle.dir/shims/include_thin_p004.cpp.o"]}]
            self.assertIsNotNone(check_include_thin_p004(commands, build, source, overlay))
            self.assertIsNone(check_include_thin_p004([], build, source, overlay))
            for path in (header, cpp):
                original = path.read_bytes()
                path.write_bytes(b"changed")
                with self.subTest(path=path), self.assertRaisesRegex(ValueError, "differs"):
                    check_include_thin_p004(commands, build, source, overlay)
                path.write_bytes(original)
            separate = commands + [{"file": str(cpp), "arguments": [
                "g++", "-o", "CMakeFiles/kicad-oracle.dir/stroke_params_keywords.cpp.o"]}]
            with self.assertRaisesRegex(ValueError, "only through"):
                check_include_thin_p004(separate, build, source, overlay)
            shim.write_text("// no inclusion\n", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "does not include"):
                check_include_thin_p004(commands, build, source, overlay)

    def test_resistor_requires_both_reference_tus_and_archive_link(self):
        with tempfile.TemporaryDirectory() as directory:
            overlay = Path(directory)
            source = overlay / "reference-source"
            wrapper = overlay / "reference/resistors_access.cpp"
            wrapper.parent.mkdir()
            wrapper.write_text("#include <resistor_substitution_utils.cpp>\n", encoding="utf-8")
            commands = [{"file": str(path), "arguments": [
                "g++", "-o", "CMakeFiles/resistor-reference.dir/object.o"]}
                for path in (source / "pcb_calculator/eseries.cpp", wrapper)]
            link = ["g++ -o kicad-oracle libresistor-reference.a libfmt.a libkimath.a"]
            check_resistor_reference(commands, link, source, overlay)
            for missing in range(2):
                with self.subTest(missing=missing), self.assertRaisesRegex(ValueError, "compilation"):
                    check_resistor_reference(commands[:missing] + commands[missing + 1:], link, source, overlay)
            for archive in ("libresistor-reference.a", "libfmt.a"):
                with self.subTest(archive=archive), self.assertRaisesRegex(ValueError, "archives"):
                    check_resistor_reference(commands, [link[0].replace(archive, "")], source, overlay)
            wrapper.write_text("// no reference implementation\n", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "actual pinned"):
                check_resistor_reference(commands, link, source, overlay)

    @unittest.skipUnless(sys.platform == "linux", "WSL/Linux shell guards")
    def test_build_lock_and_job_limit(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            home = root / "home"
            stage = root / "stage"
            overlay = root / "overlay"
            for path in (home, stage, overlay):
                path.mkdir()
            script = Path(__file__).resolve().with_name("build.sh")
            env = dict(os.environ, HOME=str(home), ORACLE_JOBS="9")
            command = ["bash", str(script), str(stage), str(overlay)]
            result = subprocess.run(command, env=env, capture_output=True, text=True)
            self.assertEqual(result.returncode, 2, result.stderr)
            env["ORACLE_JOBS"] = "1"
            lock = home / "kicad-port.build-lock"
            lock.mkdir()
            result = subprocess.run(command, env=env, capture_output=True, text=True)
            self.assertEqual(result.returncode, 3, result.stderr)
            self.assertTrue(lock.is_dir())
            result = subprocess.run(command + [str(home / "kicad-live/child")],
                                    env=env, capture_output=True, text=True)
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertTrue(lock.is_dir())

    def test_conflicting_flags_even_when_overridden(self):
        for flag in ("-Ofast", "-ffast-math", "-ffp-contract=fast", "-ffp-contract=on",
                     "-ffinite-math-only", "-funsafe-math-optimizations", "-flto=thin",
                     "-fassociative-math", "-fno-signed-zeros", "-freciprocal-math",
                     "@hidden.rsp", "-Xclang", "-mllvm", "-ffp-model=fast"):
            with self.subTest(flag=flag), self.assertRaises(ValueError):
                check_flags([flag, "-fno-fast-math", "-ffp-contract=off"])
        check_flags(["-O3", "-DNDEBUG", "-fno-fast-math", "-ffp-contract=off"])

    def test_full_audit_rejects_conflicting_compile_command_before_build(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "source"
            build = root / "build"
            overlay = root / "overlay"
            for path in (source, build, overlay):
                path.mkdir()
            for relative in SOURCE_PATHS:
                path = source / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                if not path.suffix:
                    path.mkdir()
            (source / "source-manifest.json").write_text(json.dumps(
                {"kicad_pin": KICAD_PIN, "files": {}}), encoding="utf-8")
            (build / "compile_commands.json").write_text(json.dumps([{
                "file": str(source / "libs/kimath/bad.cpp"),
                "arguments": ["g++", "-Ofast", "-fno-fast-math", "-ffp-contract=off"],
            }]), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "Conflicting.*-Ofast"):
                audit(build, source, overlay)

    def test_source_mismatch_and_extra_files(self):
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory)
            files = {}
            for relative in SOURCE_PATHS:
                path = source / relative
                if path.suffix:
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(b"reference")
                    files[relative] = hashlib.sha256(b"reference").hexdigest()
                else:
                    path.mkdir(parents=True)
            (source / "source-manifest.json").write_text(json.dumps(
                {"kicad_pin": KICAD_PIN, "files": files}), encoding="utf-8")
            verify_source(source)
            changed = source / "cmake/config.h.cmake"
            changed.write_bytes(b"modified")
            with self.assertRaises(ValueError):
                verify_source(source)
            changed.write_bytes(b"reference")
            (source / "libs/kimath/stale.h").write_bytes(b"stale")
            with self.assertRaises(ValueError):
                verify_source(source)


if __name__ == "__main__":
    unittest.main()
