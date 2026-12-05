# Select live checks for tool fixture header changes

The preview integration review found an inherited selection gap in accepted
rust4b41f4b313: changes confined to either action_menu.h or conditional_menu.h
under port/oracle/shims/tool_framework_include/tool skipped the shared tool live
consumer and its outer PR filter. CMake uses this per-TU include root for genuine
owned headers' transitive angle includes; quoted-local-include discovery cannot
infer those paths.

The tool-framework member now explicitly names both exact fixture paths in
extra_paths, and the shared workflow filter is regenerated from those inputs.
The regression verifies each isolated change selects only tool-framework on
rust, enters the outer filter, excludes main and rejects .bak near-matches.
Implementation, fixture bytes, comparisons, controls and runtime checks are
unchanged. The parent applies this identical narrow policy correction to the
four remaining batch topics; no open topic implementation is imported.
