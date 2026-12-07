#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Refuse missing/substituted IEC60664 reference compilation and absent archive links."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from geometry_utils_outcode import extract as outcode_fragment
from geometry_utils_collision_guard import extract as collision_fragment

from audit import (audit, COMMON_GAL_PGM_DEFERRED, COMMON_GAL_REFERENCE_SOURCES,
                   FONT_REFERENCE_SOURCES, INCLUDE_UI_P010_UNREACHABLE,
                   IO_BASE_REFERENCE_SOURCES, KIPLATFORM_UNIX_UI_SOURCES,
                   LIBRARY_MANAGER_REFERENCE_SOURCES, LIBRARY_MANAGER_UNREACHABLE,
                   PAGE_INFO_REFERENCE_SOURCES, PROPERTIES_REFERENCE_SOURCES,
                   SERIALIZABLE_REFERENCE_SOURCES, PROPERTIES_BASELINE_TARGETS,
                   EDA_ITEM_REFERENCE_SOURCES, IO_IDF_REFERENCE_SOURCES,
                   COMMON_IO_WRAPPED_SYMBOLS)


# The integrated oracle also compiles the resistor, reader, kiplatform Unix, sexpr, font,
# kiplatform Unix ui, io_base, property system, page_info, common/gal (bitmap_texture.cpp;
# cursors.cpp only with the wxgtk ui adapter, absent here), serializable, library_manager and
# eda_item reference closures, and the properties bootstrap and probe executables. Every
# fixture supplies them completely, so each refusal below is caused only by the IEC60664
# compilation or archive under test.
OTHER_TARGETS = ("core", "clipper2", "kimath", "fmt", "kicad-oracle")
RESISTOR_SOURCES = ("pcb_calculator/eseries.cpp",)
READER_SOURCES = ("pcb_calculator/datafile_read_write.cpp", "common/dsnlexer.cpp",
                  "common/richio.cpp", "common/exceptions.cpp")
READER_GENERATED = "reader-generated/pcb_calculator_datafile_keywords.cpp"
KIPLATFORM_SOURCES = ("libs/kiplatform/os/unix/drivers.cpp", "libs/kiplatform/os/unix/sysinfo.cpp")
SEXPR_SOURCES = ("libs/sexpr/sexpr.cpp",)
OTHER_ARCHIVES = ("libresistor-reference.a", "libfmt.a", "libcalculator-reader-reference.a",
                  "libkiplatform-unix-reference.a", "libsexpr-reference.a", "libfont-reference.a",
                  "libkiplatform-unix-ui-reference.a", "-Wl,--wrap=g_file_trash",
                  "libio-base-reference.a", "libproperties-reference.a",
                  "libpage-info-reference.a", "libcommon-gal-reference.a",
                  "libserializable-reference.a",
                  "liblibrary-manager-reference.a", "libio-idf-reference.a", "libcommon-io-reference.a",
                  "-Wl,--whole-archive libeda-item-reference.a -Wl,--no-whole-archive")


class CalculatorReferenceGuards(unittest.TestCase):
    def fixture(self, root, *, reference=True, archive=True, substitute=False, omit=()):
        root = root.resolve()
        source, build, overlay = (root / name for name in ("source", "build", "overlay"))
        for path in (source, build, overlay):
            path.mkdir()
        (build / "config.h").write_text("config", encoding="utf-8")
        wrapper = overlay / "reference/resistors_access.cpp"
        wrapper.parent.mkdir()
        wrapper.write_text("#include <resistor_substitution_utils.cpp>\n", encoding="utf-8")
        relative = "pcb_calculator/calculator_panels/iec60664.cpp"
        compiled = [(target, overlay / (target + ".cpp")) for target in OTHER_TARGETS]
        compiled += [("resistor-reference", source / path) for path in RESISTOR_SOURCES]
        compiled.append(("resistor-reference", wrapper))
        compiled += [("calculator-reader-reference", source / path) for path in READER_SOURCES]
        compiled.append(("calculator-reader-reference", build / READER_GENERATED))
        compiled += [("kiplatform-unix-reference", source / path) for path in KIPLATFORM_SOURCES]
        compiled += [("sexpr-reference", source / path) for path in SEXPR_SOURCES]
        compiled += [("font-reference", source / path) for path in FONT_REFERENCE_SOURCES]
        compiled += [("kiplatform-unix-ui-reference", source / path)
                     for path in KIPLATFORM_UNIX_UI_SOURCES]
        compiled += [("io-base-reference", source / path) for path in IO_BASE_REFERENCE_SOURCES]
        compiled += [("properties-reference", source / path) for path in PROPERTIES_REFERENCE_SOURCES]
        compiled += [("eda-item-reference", source / path) for path in EDA_ITEM_REFERENCE_SOURCES]
        unreachable = overlay / INCLUDE_UI_P010_UNREACHABLE
        unreachable.write_text("std::abort();\n", encoding="utf-8")
        compiled += [("page-info-reference", source / path)
                     for path in PAGE_INFO_REFERENCE_SOURCES]
        compiled.append(("page-info-reference", unreachable))
        pgm = overlay / COMMON_GAL_PGM_DEFERRED
        pgm.write_text("throw COMMON_GAL_PGM_DEFERRED{};\n", encoding="utf-8")
        compiled += [("common-gal-reference", source / path)
                     for path in COMMON_GAL_REFERENCE_SOURCES]
        compiled += [("serializable-reference", source / path)
                     for path in SERIALIZABLE_REFERENCE_SOURCES]
        manager_unreachable = overlay / LIBRARY_MANAGER_UNREACHABLE
        manager_unreachable.write_text("std::abort();\n" * 3, encoding="utf-8")
        compiled += [("library-manager-reference", source / path)
                     for path in LIBRARY_MANAGER_REFERENCE_SOURCES]
        compiled.append(("library-manager-reference", manager_unreachable))
        compiled += [("io-idf-reference", source / path) for path in IO_IDF_REFERENCE_SOURCES]
        common_sources = ('common/io/csv.cpp', 'common/io/io_utils.cpp')
        compiled += [('common-io-reference', source / path) for path in common_sources]
        for target in ('kicad-oracle', 'oracle-dispatch-test'):
            compiled.append((target, overlay / 'shims/common_io_p001.cpp'))
        compiled.append(('oracle-common-io-liveness', overlay / 'test_common_io_liveness.cpp'))
        geometry_sources = ('libs/kimath/src/geometry/geometry_utils.cpp',
                            'libs/kimath/src/geometry/shape_collisions.cpp')
        compiled += [('kimath', source / path) for path in geometry_sources]
        compiled.append(('geometry-utils-source-adapter', overlay / 'shims/geometry_utils_source.cpp'))
        # Synthetic audit fixtures only, never compiled or behavioral evidence.
        # They satisfy the source-interval contract of the integrated guard so
        # these tests continue to isolate IEC60664 omissions/substitutions.
        fragments = (
            ('geometry-utils-outcode.inc', geometry_sources[0], outcode_fragment,
             b'inline int clipOutCode( const BOX2I*, int, int ) { return 0; }\n\nbool ClipLine('),
            ('geometry-utils-collision-guard.inc', geometry_sources[1], collision_fragment,
             b'static inline bool Collide( const SHAPE_LINE_CHAIN_BASE& aA, const SHAPE_LINE_CHAIN_BASE& aB,\n'
             + b'a_seg.Collide( b_seg, aClearance );\n' * 6
             + b'static inline bool Collide( const SHAPE_RECT& aA, const SHAPE_LINE_CHAIN_BASE& aB,'))
        for generated, path, extract, raw in fragments:
            native = source / path
            native.parent.mkdir(parents=True, exist_ok=True)
            native.write_bytes(raw)
            (build / generated).write_bytes(extract(raw))
        if reference:
            compiled.append(("iec60664-reference",
                             overlay / "iec60664.cpp" if substitute else source / relative))
        source_adapter = overlay / "shims/properties_source_p002.cpp"
        source_adapter.parent.mkdir(parents=True)
        source_adapter.write_text("// synthetic fixture adapter; no behavioural evidence\n", encoding="utf-8")
        compiled += [(target, source_adapter) for target in ("kicad-oracle", "oracle-dispatch-test")]
        compiled += [(target, overlay / "shims/kimath_include_geometry_p006.cpp")
                     for target in ("kicad-oracle", "oracle-dispatch-test")]
        compiled += [(target, overlay / "shims/preview_items_pure_p001.cpp")
                     for target in ("kicad-oracle", "oracle-dispatch-test")]
        database = [{"file": str(path), "arguments": [
            "g++", "-fno-fast-math", "-ffp-contract=off", "-c", str(path),
            "-o", f"CMakeFiles/{target}.dir/impl.cpp.o"]}
            for target, path in compiled if target not in omit]
        database += [{"file": str(overlay / path), "arguments": [
            "g++", "-fno-fast-math", "-ffp-contract=off", "-DORACLE_SUBSET_REGISTRY", "-c",
            str(overlay / path), "-o", f"CMakeFiles/{target}.dir/impl.cpp.o"]}
            for target, paths in PROPERTIES_BASELINE_TARGETS.items() for path in paths]
        (build / "compile_commands.json").write_text(json.dumps(database), encoding="utf-8")
        pinned = ((relative,) + RESISTOR_SOURCES + READER_SOURCES + KIPLATFORM_SOURCES + SEXPR_SOURCES
                  + FONT_REFERENCE_SOURCES + KIPLATFORM_UNIX_UI_SOURCES + IO_BASE_REFERENCE_SOURCES
                  + PROPERTIES_REFERENCE_SOURCES + PAGE_INFO_REFERENCE_SOURCES
                  + COMMON_GAL_REFERENCE_SOURCES + SERIALIZABLE_REFERENCE_SOURCES
                  + LIBRARY_MANAGER_REFERENCE_SOURCES
                  + EDA_ITEM_REFERENCE_SOURCES + IO_IDF_REFERENCE_SOURCES + common_sources
                  + geometry_sources)
        manifest = {"files": {path: "test-hash" for path in pinned},
                    "overlay_revision": "test-revision", "overlay_dirty_at_export": False}
        link = ("g++ -fno-fast-math -ffp-contract=off shims/kimath_src_shape_line_chain_p001.cpp.o "
                "shims/properties_source_p002.cpp.o -o kicad-oracle libkimath.a libproperties-reference.a")
        if archive:
            link += " libiec60664-reference.a"
        link += " CMakeFiles/kicad-oracle.dir/shims/common_io_p001.cpp.o CMakeFiles/kicad-oracle.dir/shims/kimath_include_geometry_p006.cpp.o CMakeFiles/kicad-oracle.dir/shims/preview_items_pure_p001.cpp.o " + " ".join(OTHER_ARCHIVES)
        link += ' ' + ' '.join('-Wl,--wrap=' + symbol for symbol in COMMON_IO_WRAPPED_SYMBOLS)
        link += (' libpreview-items-pure-reference.a libconvex-hull-adapter.a'
                 ' libgeometry-pure-p002-adapter.a libgeometry-utils-source-adapter.a libkimath.a')

        bootstrap = ("g++ -fno-fast-math -ffp-contract=off -o oracle-properties-bootstrap "
                     " libproperties-reference.a libkimath.a")

        def output(args, **_kwargs):
            if args[0] != "ninja":
                return "test-toolchain"
            if args[-1] == 'oracle-properties-bootstrap':
                return bootstrap
            if args[-1] == 'oracle-dispatch-test':
                return link.replace('-o kicad-oracle ', '-o oracle-dispatch-test ')
            if args[-1] == 'oracle-common-io-liveness':
                return 'g++ -fno-fast-math -ffp-contract=off -o oracle-common-io-liveness libcommon-io-reference.a'
            return link

        return build, source, overlay, manifest, output

    def run_audit(self, root, **kwargs):
        build, source, overlay, manifest, output = self.fixture(root, **kwargs)
        with patch("audit.verify_source", return_value=(manifest, "manifest-test-hash")), \
                patch("audit.verify_reader_generated", return_value={"test": "generated"}), \
                patch("audit.subprocess.check_output", side_effect=output):
            audit(build, source, overlay)
        return build

    def test_missing_calculator_compilation_is_refused_even_with_archive_link(self):
        with tempfile.TemporaryDirectory() as directory, \
                self.assertRaisesRegex(ValueError, "Unexpected reference target closure"):
            self.run_audit(Path(directory), reference=False)

    def test_shim_under_reference_target_name_is_refused(self):
        with tempfile.TemporaryDirectory() as directory, \
                self.assertRaisesRegex(ValueError, "must compile the actual pinned source"):
            self.run_audit(Path(directory), substitute=True)

    def test_missing_calculator_archive_link_is_refused_even_with_compilation(self):
        with tempfile.TemporaryDirectory() as directory, \
                self.assertRaisesRegex(ValueError, "does not link the actual IEC60664 archive"):
            self.run_audit(Path(directory), archive=False)

    def test_actual_reference_target_and_link_are_recorded(self):
        with tempfile.TemporaryDirectory() as directory:
            build = self.run_audit(Path(directory))
            record = json.loads((build / "oracle-provenance.json").read_text(encoding="utf-8"))
            self.assertEqual(len(record["compile_commands"]),
                             30 + len(FONT_REFERENCE_SOURCES) + len(KIPLATFORM_UNIX_UI_SOURCES)
                             + len(IO_BASE_REFERENCE_SOURCES) + len(PROPERTIES_REFERENCE_SOURCES)
                             + len(PAGE_INFO_REFERENCE_SOURCES) + 1
                             + len(COMMON_GAL_REFERENCE_SOURCES)
                             + len(SERIALIZABLE_REFERENCE_SOURCES)
                             + len(LIBRARY_MANAGER_REFERENCE_SOURCES) + 1
                             + len(EDA_ITEM_REFERENCE_SOURCES) + len(IO_IDF_REFERENCE_SOURCES)
                             + sum(len(paths) for paths in PROPERTIES_BASELINE_TARGETS.values()))
            self.assertIn("libiec60664-reference.a", record["build_commands"][0])

    def test_other_reference_closures_remain_required_with_calculator_present(self):
        for target in ("fmt", "resistor-reference", "calculator-reader-reference",
                       "kiplatform-unix-reference", "sexpr-reference", "font-reference",
                       "kiplatform-unix-ui-reference", "io-base-reference",
                       "page-info-reference", "common-gal-reference", "serializable-reference",
                       "library-manager-reference", "io-idf-reference"):
            with self.subTest(target=target), tempfile.TemporaryDirectory() as directory, \
                    self.assertRaisesRegex(ValueError, "Unexpected reference target closure"):
                self.run_audit(Path(directory), omit=(target,))


if __name__ == "__main__":
    unittest.main()
