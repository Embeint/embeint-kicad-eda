# SPDX-License-Identifier: GPL-3.0-or-later
# 3.24: $<LINK_LIBRARY:WHOLE_ARCHIVE,...> links the eda-item-reference archive whole.
cmake_minimum_required( VERSION 3.24 )
project( kicad_oracle LANGUAGES C CXX )

if( NOT CMAKE_SYSTEM_NAME STREQUAL "Linux" OR NOT CMAKE_GENERATOR STREQUAL "Ninja" )
    message( FATAL_ERROR "The phase 0 oracle supports Linux with Ninja only" )
endif()

set( CMAKE_CXX_STANDARD 20 )
set( CMAKE_CXX_STANDARD_REQUIRED ON )
# No C++ modules are used. Keep Ninja's generated module-scan response files out
# of this audited source/link closure; hidden response files remain forbidden.
set( CMAKE_CXX_SCAN_FOR_MODULES OFF )
set( CMAKE_EXPORT_COMPILE_COMMANDS ON )
set( CMAKE_INTERPROCEDURAL_OPTIMIZATION OFF )
find_package( Python3 REQUIRED COMPONENTS Interpreter )
find_package( Boost 1.74 REQUIRED CONFIG )
# propgrid: wxPGChoices, which the include/properties/property.h adapter reaches.
find_package( wxWidgets 3.2 REQUIRED COMPONENTS propgrid core base )
include( ${wxWidgets_USE_FILE} )

if( NOT CMAKE_CXX_COMPILER_ID MATCHES "^(Clang|GNU)$" )
    message( FATAL_ERROR "Use Clang or GCC for the reference build" )
endif()

add_compile_options( -fno-fast-math -ffp-contract=off )
add_link_options( -fno-fast-math -ffp-contract=off )

get_filename_component( ORACLE_OVERLAY "${CMAKE_CURRENT_SOURCE_DIR}" ABSOLUTE )
get_filename_component( KICAD_REFERENCE_SOURCE "${KICAD_REFERENCE_SOURCE}" ABSOLUTE )
if( NOT EXISTS "${KICAD_REFERENCE_SOURCE}/source-manifest.json" )
    message( FATAL_ERROR "Run prepare.py and build.sh to provide the verified pin" )
endif()

# Supply the application's global include directory to the unmodified libraries.
include_directories( "${KICAD_REFERENCE_SOURCE}/include" )
include( "${KICAD_REFERENCE_SOURCE}/cmake/PerformFeatureChecks.cmake" )
perform_feature_checks()
set( PYTHON_VERSION_MAJOR 0 )
set( PYTHON_VERSION_MINOR 0 )
configure_file( "${KICAD_REFERENCE_SOURCE}/cmake/config.h.cmake"
                "${CMAKE_BINARY_DIR}/config.h" )

add_subdirectory( "${KICAD_REFERENCE_SOURCE}/libs/core" reference/core )
add_subdirectory( "${KICAD_REFERENCE_SOURCE}/thirdparty/clipper2" reference/clipper2 )
add_subdirectory( "${KICAD_REFERENCE_SOURCE}/thirdparty/rtree" reference/rtree )
add_subdirectory( "${KICAD_REFERENCE_SOURCE}/thirdparty/nlohmann_json" reference/json )
add_subdirectory( "${KICAD_REFERENCE_SOURCE}/libs/kimath" reference/kimath )
set( FMT_DOC OFF CACHE BOOL "" FORCE )
set( FMT_TEST OFF CACHE BOOL "" FORCE )
set( FMT_INSTALL OFF CACHE BOOL "" FORCE )
add_subdirectory( "${KICAD_REFERENCE_SOURCE}/thirdparty/fmt" reference/fmt )

add_library( resistor-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/pcb_calculator/eseries.cpp"
    "${ORACLE_OVERLAY}/reference/resistors_access.cpp" )
target_include_directories( resistor-reference PUBLIC "${KICAD_REFERENCE_SOURCE}/pcb_calculator"
                           "${ORACLE_OVERLAY}/reference" )
target_link_libraries( resistor-reference PUBLIC fmt::fmt )

# Compile the actual parser constructor and real in-memory line reader so the
# owned GetReader inline method is tested on a live defined-domain parser object.
# Unused GUI/parser bodies in the original TU are discarded by the final linker.
set( READER_GENERATED "${CMAKE_BINARY_DIR}/reader-generated" )
file( MAKE_DIRECTORY "${READER_GENERATED}" )
execute_process( COMMAND "${CMAKE_COMMAND}"
    -Denum=PCBCALC_DATA_T
    "-DinputFile=${KICAD_REFERENCE_SOURCE}/pcb_calculator/pcb_calculator_datafile.keywords"
    -DoutHeaderFile=pcb_calculator_datafile_lexer.h
    -DoutCppFile=pcb_calculator_datafile_keywords.cpp
    -P "${KICAD_REFERENCE_SOURCE}/cmake/BuildSteps/TokenList2DsnLexer.cmake"
    WORKING_DIRECTORY "${READER_GENERATED}" COMMAND_ERROR_IS_FATAL ANY )
add_library( calculator-reader-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/pcb_calculator/datafile_read_write.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/dsnlexer.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/richio.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/exceptions.cpp"
    "${READER_GENERATED}/pcb_calculator_datafile_keywords.cpp" )
target_include_directories( calculator-reader-reference PUBLIC
    "${READER_GENERATED}" "${KICAD_REFERENCE_SOURCE}/pcb_calculator"
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/include"
    "${KICAD_REFERENCE_SOURCE}/thirdparty/fast_float/include" "${CMAKE_BINARY_DIR}" )
target_compile_definitions( calculator-reader-reference PRIVATE PCB_CALCULATOR_BUILD )
target_compile_options( calculator-reader-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( calculator-reader-reference PUBLIC fmt::fmt nlohmann_json kimath )

# Compile the unchanged pinned calculator without any GUI panel implementation.
add_library( iec60664-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/pcb_calculator/calculator_panels/iec60664.cpp" )
target_include_directories( iec60664-reference PUBLIC
    "${KICAD_REFERENCE_SOURCE}/pcb_calculator/calculator_panels" )

# The genuine pinned Unix kiplatform drivers.cpp and sysinfo.cpp, unchanged.
add_library( kiplatform-unix-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/os/unix/drivers.cpp"
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/os/unix/sysinfo.cpp" )
target_include_directories( kiplatform-unix-reference PUBLIC
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/include" )

# The genuine pinned libs/sexpr data model (sexpr.cpp, unchanged) and its headers. The text
# parser (sexpr_parser.cpp) keeps a separate source owner below.
add_library( sexpr-reference STATIC "${KICAD_REFERENCE_SOURCE}/libs/sexpr/sexpr.cpp" )
target_include_directories( sexpr-reference PUBLIC "${KICAD_REFERENCE_SOURCE}/libs/sexpr/include" )
target_link_libraries( sexpr-reference PUBLIC fmt::fmt )

# The genuine pinned font sources the include/font header adapter needs, unchanged: font.cpp
# (FONT's constructor, Draw and METRICS::Default), outline_font.cpp (OUTLINE_FONT's constructor
# and vtable) and the bodies those keep reachable (glyph.cpp, outline_decomposer.cpp,
# text_attributes.cpp, markup_parser.cpp, string_utils.cpp, color4d.cpp). Each function is its
# own section, so the final link keeps only what the adapter reaches; ADVANCED_CFG stays the
# fail-closed reference/geometry_unreachable_config.cpp.
find_package( Freetype REQUIRED )
find_package( PkgConfig REQUIRED )
pkg_check_modules( ORACLE_HARFBUZZ REQUIRED IMPORTED_TARGET harfbuzz )
pkg_check_modules( ORACLE_FONTCONFIG REQUIRED IMPORTED_TARGET fontconfig )
add_library( font-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/font/font.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/font/outline_font.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/font/glyph.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/font/outline_decomposer.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/font/text_attributes.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/markup_parser.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/string_utils.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/gal/color4d.cpp" )
target_include_directories( font-reference PUBLIC "${KICAD_REFERENCE_SOURCE}/thirdparty/pegtl"
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/include" "${CMAKE_BINARY_DIR}" )
target_compile_options( font-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( font-reference PUBLIC kimath fmt::fmt nlohmann_json Freetype::Freetype
                       PkgConfig::ORACLE_HARFBUZZ PkgConfig::ORACLE_FONTCONFIG )

# The genuine pinned Linux kiplatform bodies of unit libs.kiplatform.os.unix.application.ui.p001,
# unchanged: app.cpp, environment.cpp, io.cpp, printing.cpp and secrets.cpp, with os/common/io.cpp
# (unit libs.kiplatform.os.common.application.ui.p001, which also supplies MAPPED_FILE's
# readIntoBuffer). Every call they make into the C library, GLib/GIO, GTK printing, libsecret,
# poppler and cairo is a --wrap fake in shims/kiplatform_unix_ui_p001.cpp. The libraries are linked for the real functions a fake
# forwards to outside a case, so another adapter that calls one is unaffected.
pkg_check_modules( ORACLE_UNIX_UI_LINKED REQUIRED IMPORTED_TARGET glib-2.0 gobject-2.0 gio-2.0
                   gtk+-3.0 libsecret-1 poppler-glib cairo )
add_library( kiplatform-unix-ui-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/os/unix/app.cpp"
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/os/unix/environment.cpp"
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/os/unix/io.cpp"
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/os/unix/printing.cpp"
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/os/unix/secrets.cpp"
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/os/common/io.cpp" )
target_include_directories( kiplatform-unix-ui-reference PUBLIC
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/include" )
target_compile_options( kiplatform-unix-ui-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( kiplatform-unix-ui-reference PUBLIC PkgConfig::ORACLE_UNIX_UI_LINKED )
# The calls the unix application ui adapter fakes: C functions by name, wxWidgets functions by
# their mangled names. Every fake forwards to the real function when no case is armed.
set( KIPLATFORM_UNIX_UI_WRAPPED
     _Z8wxGetEnvRK8wxStringPS_ _Z8wxSetEnvRK8wxStringS1_ _Z17wxGetActiveWindowv
     _Z19wxGetTopLevelParentP12wxWindowBase
     g_log_set_writer_func g_error_free g_clear_error g_object_unref g_free g_strfreev
     g_list_free_full g_hash_table_unref g_type_check_instance_cast g_get_user_data_dir
     g_get_user_config_dir g_get_user_cache_dir g_get_home_dir g_filename_to_uri
     g_signal_connect_data g_file_new_for_path g_file_new_for_uri g_file_trash
     g_file_find_enclosing_mount g_mount_get_drive g_drive_is_removable g_file_get_parent
     g_file_get_basename g_file_get_path g_proxy_resolver_get_default g_proxy_resolver_lookup
     syscall setpriority realpath free fopen fopen64 fileno posix_fadvise posix_fadvise64 fclose
     fflush fsync stat stat64 lstat lstat64 fstat fstat64 chmod opendir readdir readdir64 closedir
     readlink fnmatch open open64 close mmap mmap64 madvise munmap access fseek ftell fread
     secret_password_store_sync secret_password_store secret_password_store_finish
     secret_password_lookup_sync secret_password_lookup secret_password_lookup_finish
     secret_attributes_build secret_service_search_sync secret_item_get_locked
     secret_item_get_secret secret_value_get_text secret_value_unref secret_password_clear_sync
     poppler_document_new_from_file poppler_document_get_n_pages poppler_document_get_page
     poppler_page_get_size poppler_page_render
     gtk_print_operation_new gtk_print_operation_set_use_full_page gtk_print_operation_set_unit
     gtk_print_operation_set_print_settings gtk_print_operation_set_job_name
     gtk_print_operation_set_current_page gtk_print_operation_set_n_pages
     gtk_print_operation_cancel gtk_print_operation_run gtk_print_operation_get_print_settings
     gtk_print_settings_new gtk_print_settings_copy gtk_print_settings_get gtk_print_settings_set
     gtk_print_settings_unset gtk_print_settings_set_print_pages
     gtk_print_context_get_cairo_context gtk_print_context_get_width gtk_print_context_get_height
     gtk_page_setup_set_orientation gtk_widget_get_toplevel gtk_widget_is_toplevel
     cairo_save cairo_restore cairo_translate cairo_scale cairo_set_source_rgb cairo_paint
     __realpath_chk fdopen unlink rename getpid strerror fwrite flock lseek lseek64 read write
     ftruncate ftruncate64 _ZN10wxFileName10FileExistsERK8wxString _Z12wxRemoveFileRK8wxString )
set( KIPLATFORM_UNIX_UI_WRAPS )
foreach( symbol ${KIPLATFORM_UNIX_UI_WRAPPED} )
    list( APPEND KIPLATFORM_UNIX_UI_WRAPS "-Wl,--wrap=${symbol}" )
endforeach()

# The genuine pinned common/io/io_base.cpp, unchanged, for the include/io header adapter: it
# holds IO_BASE's key function (CanReadLibrary), so it emits the vtable and typeinfo the inline
# IO_BASE constructor installs, with the out-of-line virtual bodies the vtable names. Each
# function is its own section, so the final link keeps only what the adapter reaches
# (FileFilter, and with it AddFileExtListToFilter, is never reached). THROW_IO_ERROR and
# THROW_IO_CANCELLED resolve to the pinned exceptions.cpp of calculator-reader-reference.
add_library( io-base-reference STATIC "${KICAD_REFERENCE_SOURCE}/common/io/io_base.cpp" )
target_include_directories( io-base-reference PUBLIC "${CMAKE_BINARY_DIR}" )
target_compile_options( io-base-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( io-base-reference PUBLIC kimath calculator-reader-reference )

# The genuine VIEW_ITEM, VIEW_GROUP, VIEW_OVERLAY, VIEW and VIEW_CONTROLS classes, with the pinned
# common/trace_helpers.cpp for the wxLogTrace masks view.cpp names (traceGalGroups, traceRhi).
add_library( view-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/view/view_item.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/view/view_group.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/view/view_overlay.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/view/view.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/view/view_controls.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/trace_helpers.cpp"
    "${ORACLE_OVERLAY}/reference/view_unreachable.cpp" )
target_include_directories( view-reference PUBLIC
    "${KICAD_REFERENCE_SOURCE}/thirdparty/dynamic_bitset" "${CMAKE_BINARY_DIR}" )
target_compile_options( view-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( view-reference PUBLIC kimath nlohmann_json )

# The genuine pinned property system for the include/properties header adapter:
# common/properties/property_mgr.cpp (PROPERTY_MANAGER's destructor, TypeCast and the
# subscription's destructor, move assignment and reset) and std_optional_variants.cpp (the
# variant data constructors, vtables and Eq), with common/eda_units.cpp
# (EDA_UNIT_UTILS::UI::StringFromValue, which UNITS_PROVIDER::StringFromValue calls) and
# common/origin_transforms.cpp (ORIGIN_TRANSFORMS, whose vtable UNITS_PROVIDER's inline
# GetOriginTransforms reaches), and, for the include/properties/property.h adapter,
# common/properties/color4d_variant.cpp and eda_angle_variant.cpp (the COLOR4D and EDA_ANGLE
# variant data constructors, vtables, Eq, Read, Write and GetAsAny), whose COLOR4D members come
# from the font-reference archive's color4d.cpp (linked, not compiled again). All unchanged;
# each function is its own section, so the final link keeps only what the adapters reach.
add_library( properties-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/properties/property_mgr.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/properties/std_optional_variants.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/properties/wx_any_utils.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/kiid.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/eda_units.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/origin_transforms.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/properties/color4d_variant.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/properties/eda_angle_variant.cpp" )
target_include_directories( properties-reference PUBLIC "${CMAKE_BINARY_DIR}" )
target_compile_options( properties-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( properties-reference PUBLIC kimath fmt::fmt nlohmann_json font-reference )

# The genuine LIBRARY_TABLE buffer constructor for the include/libraries header adapter: the
# pinned common/libraries/library_table.cpp and the library_table_parser.cpp it calls, unchanged,
# with common/trace_helpers.cpp for traceLibraries. LIBRARY_TABLE has no inline constructor, so
# the adapter builds every table through this one. Each function is its own section, so the final
# link keeps only the buffer constructor, initFromIR, addRowFromIR, the parser's ParseBuffer and
# the TABLE_TYPE_NAME initializer; the file constructor, Format, Save and the other out-of-line
# members (and with them XNODE, the formatters, LIBRARY_MANAGER and KIPLATFORM::IO) are dropped.
add_library( library-table-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/libraries/library_table.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/libraries/library_table_parser.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/trace_helpers.cpp" )
target_include_directories( library-table-reference PRIVATE
    "${KICAD_REFERENCE_SOURCE}/thirdparty/expected/include" "${KICAD_REFERENCE_SOURCE}/thirdparty/pegtl"
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/include" "${CMAKE_BINARY_DIR}" )
target_compile_options( library-table-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( library-table-reference PUBLIC core kimath fmt::fmt )

# The genuine pinned common/gal/gal_display_options.cpp, unchanged, for the include/gal pure
# header adapter: GAL_DISPLAY_OPTIONS's constructor (whose DPI_SCALING::GetDefaultScaleFactor is
# the pinned common/dpi_scaling.cpp of the common.application.pure.p001 adapter) and
# NotifyChanged, which the common/gal application ui adapter calls. It includes the settings headers, which include
# nlohmann, so it links the vendored nlohmann_json target; OBSERVABLE_BASE comes from core.
add_library( gal-display-options-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/gal/gal_display_options.cpp" )
target_include_directories( gal-display-options-reference PUBLIC "${CMAKE_BINARY_DIR}" )
target_compile_options( gal-display-options-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( gal-display-options-reference PUBLIC kimath core nlohmann_json )

# The genuine pinned common/page_info.cpp, unchanged, shared by the include/page_info.h, printout.h
# and logging.h adapter (unit include.application.ui.p010) and the include/plotters header
# adapter: the PAGE_INFO constructors (the protected one builds the plotter requests' pages; the
# default one constructs PLOTTER::m_pageInfo), its static page list and custom size statics.
# EDA_UNIT_UTILS::Mm2mils, which the standard page table's static initialiser calls, is the genuine
# common/eda_units.cpp of properties-reference, linked after this archive.
# reference/printout_unreachable.cpp defines PRINTOUT_SETTINGS::Save and Load (common/printout.cpp,
# not compiled) as fail-closed aborts so the vtable the inline constructor installs exists; no
# request calls them. Each function is its own section, so the final link keeps only what the
# adapters and that initialiser reach (Format, with richio, is never reached).
add_library( page-info-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/page_info.cpp"
    "${ORACLE_OVERLAY}/reference/printout_unreachable.cpp" )
target_include_directories( page-info-reference PUBLIC "${CMAKE_BINARY_DIR}"
                            "${KICAD_REFERENCE_SOURCE}/thirdparty/magic_enum/include/magic_enum" )
target_compile_options( page-info-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( page-info-reference PUBLIC properties-reference kimath fmt::fmt
                       nlohmann_json )

# The genuine pinned common/api/serializable.cpp, unchanged, for the include/api header adapter:
# it holds SERIALIZABLE's key function (Serialize), so it emits the vtable and typeinfo the
# inline SERIALIZABLE constructor installs, with the out-of-line Serialize and Deserialize the
# vtable names. The adapter's subclass overrides both, so neither body runs; each function is its
# own section, so the final link keeps only what the vtable reaches.
add_library( serializable-reference STATIC "${KICAD_REFERENCE_SOURCE}/common/api/serializable.cpp" )
target_include_directories( serializable-reference PUBLIC "${CMAKE_BINARY_DIR}" )
target_compile_options( serializable-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( serializable-reference PUBLIC kimath nlohmann_json )
# The include.application.pure.p003 adapter's JSON_SCHEMA_VALIDATOR: the unchanged pinned
# common/json_schema_validator.cpp (unit common.application.ui.p024) over the unchanged pinned
# thirdparty json_schema_validator library, as KiCad builds it (nlohmann_json_schema_validator).
# Each function is its own section, so the final link keeps only what the adapter reaches.
set( JSON_SCHEMA_VALIDATOR_DIR "${KICAD_REFERENCE_SOURCE}/thirdparty/json_schema_validator" )
add_library( json-schema-validator-reference STATIC
    "${JSON_SCHEMA_VALIDATOR_DIR}/json-schema-draft7.json.cpp"
    "${JSON_SCHEMA_VALIDATOR_DIR}/json-uri.cpp"
    "${JSON_SCHEMA_VALIDATOR_DIR}/json-validator.cpp"
    "${JSON_SCHEMA_VALIDATOR_DIR}/json-patch.cpp"
    "${JSON_SCHEMA_VALIDATOR_DIR}/string-format-check.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/json_schema_validator.cpp" )
target_include_directories( json-schema-validator-reference PRIVATE "${CMAKE_BINARY_DIR}"
                            "${JSON_SCHEMA_VALIDATOR_DIR}" )
target_compile_options( json-schema-validator-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( json-schema-validator-reference PUBLIC kimath core nlohmann_json )

# The include.application.pure.p003 adapter's second ki::any module (a harness construct, not
# KiCad code). reference/include_pure_p003_any_module.cpp includes the unchanged pinned
# ki_any.h and is compiled once, with hidden visibility; its object is then partially linked
# with its COMDAT groups dissolved (ld -r --force-group-allocation) and every hidden symbol made
# local (objcopy --localize-hidden). Its any::Manager_Internal<T> / Manager_External<T>
# m_manage_fn, and its other hidden template copies, are therefore instantiations of its own
# that the final link never merges with the adapter's: the static equivalent of a shared library
# built with -fvisibility=hidden and linked -Wl,-Bsymbolic, where two managers of one type
# differ while the type's hash_code is equal, without making the oracle depend on a library
# beside it. Its anonymous-namespace Probe has internal linkage, so its RTTI and managers are
# local anyway. What stays global: its four extern "C" entry points, and the default-visibility
# weak definitions of libstdc++'s RTTI for std::vector<int> and its base std::_Vector_base<int>
# (typeinfo and typeinfo name: libstdc++ gives namespace std default visibility, and
# --localize-hidden localises only hidden symbols). Those are the identical standard-library
# definitions that earlier objects of both executables also make (the adapter's own
# std::vector<int> any among them), so the linker keeps the earlier definition and the module's
# weak copies select nothing; type_info comparison, name() and hash_code() read the same mangled
# name whichever copy is used. It defines no other global symbol, contributes no _Hash_bytes or
# global manager, and needs no nlohmann_json. The archive is linked after every earlier archive
# (json-schema-validator-reference) in both executables.
add_library( include-pure-p003-any-module OBJECT
    "${ORACLE_OVERLAY}/reference/include_pure_p003_any_module.cpp" )
target_compile_options( include-pure-p003-any-module PRIVATE -fvisibility=hidden
                        -fvisibility-inlines-hidden )
set( INCLUDE_PURE_P003_ANY_MODULE "${CMAKE_BINARY_DIR}/libinclude-pure-p003-any-module.a" )
add_custom_command( OUTPUT "${INCLUDE_PURE_P003_ANY_MODULE}"
    COMMAND "${CMAKE_LINKER}" -r --force-group-allocation -o include_pure_p003_any_module.r.o
            $<TARGET_OBJECTS:include-pure-p003-any-module>
    COMMAND "${CMAKE_OBJCOPY}" --localize-hidden include_pure_p003_any_module.r.o
            include_pure_p003_any_module.o
    COMMAND "${CMAKE_COMMAND}" -E rm -f "${INCLUDE_PURE_P003_ANY_MODULE}"
    COMMAND "${CMAKE_AR}" qc "${INCLUDE_PURE_P003_ANY_MODULE}" include_pure_p003_any_module.o
    BYPRODUCTS "${CMAKE_BINARY_DIR}/include_pure_p003_any_module.r.o"
               "${CMAKE_BINARY_DIR}/include_pure_p003_any_module.o"
    DEPENDS include-pure-p003-any-module $<TARGET_OBJECTS:include-pure-p003-any-module>
    WORKING_DIRECTORY "${CMAKE_BINARY_DIR}"
    COMMAND_EXPAND_LISTS VERBATIM )
add_custom_target( include-pure-p003-any-module-reference
                   DEPENDS "${INCLUDE_PURE_P003_ANY_MODULE}" )
# The genuine LIBRARY_MANAGER and LIBRARY_MANAGER_ADAPTER constructors and destructors for the
# include/libraries library_manager.h adapter: the pinned common/libraries/library_manager.cpp,
# unchanged. It holds LIBRARY_MANAGER_ADAPTER's key function (the destructor), so it emits the
# vtable and typeinfo the adapter's subclass installs, with the out-of-line virtual members the
# vtable names. Each function is its own section, so the final link keeps only those and what they
# reach; LIBRARY_TABLE_ROW::TABLE_TYPE_NAME and traceLibraries are library-table-reference's.
# reference/library_manager_unreachable.cpp defines Pgm(), SETTINGS_MANAGER::Prj() and
# ExpandEnvVarSubstitutions (pgm_base.cpp, settings_manager.cpp and common.cpp, not compiled) as
# fail-closed aborts: only LIBRARY_MANAGER::Project() and URI expansion reach them, and no request
# calls a member that reaches either.
add_library( library-manager-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/libraries/library_manager.cpp"
    "${ORACLE_OVERLAY}/reference/library_manager_unreachable.cpp" )
target_include_directories( library-manager-reference PRIVATE
    "${KICAD_REFERENCE_SOURCE}/thirdparty/expected/include"
    "${KICAD_REFERENCE_SOURCE}/thirdparty/thread-pool"
    "${KICAD_REFERENCE_SOURCE}/thirdparty/magic_enum/include/magic_enum"
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/include" "${CMAKE_BINARY_DIR}" )
target_compile_options( library-manager-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( library-manager-reference PUBLIC library-table-reference core kimath
                       fmt::fmt nlohmann_json )
# The genuine pinned common/eda_item.cpp, unchanged, as a reference dependency: its static
# initialiser registers EDA_ITEM, its Type property and ENUM_MAP<KICAD_T> with the genuine property
# system, as in KiCad, so every EDA_ITEM-based unit can be compared without a second oracle. No
# unit ports it yet and nothing references the object, so the executables link it whole, after
# every other archive (its weak copies are never selected ahead of an earlier object's). Each
# function is its own section, so the final link keeps only the static initialiser and what it
# reaches (the EDA_ITEM type info, PROPERTY_ENUM<EDA_ITEM, KICAD_T> and the KICAD_T wxAny
# conversion). eda_group.h, which it includes, lives in common/. The property adapters observe the
# registry relative to this initialised state (port/findings/properties-baseline-harness.md).
add_library( eda-item-reference STATIC "${KICAD_REFERENCE_SOURCE}/common/eda_item.cpp" )
target_include_directories( eda-item-reference PRIVATE "${KICAD_REFERENCE_SOURCE}/common"
                            "${CMAKE_BINARY_DIR}" )
target_compile_options( eda-item-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( eda-item-reference PUBLIC properties-reference view-reference kimath
                       nlohmann_json )
set( EDA_ITEM_REFERENCE_WHOLE "$<LINK_LIBRARY:WHOLE_ARCHIVE,eda-item-reference>" )
# The genuine pinned common/array_axis.cpp, common/array_options.cpp and common/increment.cpp,
# unchanged, for the include.application.pure.p001 header adapter: ARRAY_AXIS's constructor and
# members, which the inline ARRAY_GRID_OPTIONS and ARRAY_CIRCULAR_OPTIONS constructors call, the
# overrides of those options (their vtables are keyed to array_options.cpp, whose RotatePoint is
# kimath's) and increment.cpp's AlphabeticFromIndex, which ARRAY_AXIS::GetItemNumber calls. No
# other archive compiles them. Each function is its own section, so the final link keeps only
# what the adapter reaches; the archive links the vendored nlohmann_json target like the other
# reference archives.
add_library( array-options-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/array_axis.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/array_options.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/increment.cpp" )
target_include_directories( array-options-reference PUBLIC "${CMAKE_BINARY_DIR}" )
target_compile_options( array-options-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( array-options-reference PUBLIC kimath nlohmann_json )

# Source-owned common utilities and EasyEDA conversion; append one adapter archive
# to preserve all accepted direct-object and weak-template link ordering.
add_library( common-io-bucket-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/jumper_group.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/model_preview_manager.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/model_preview_manager_windows_classifier.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/io/easyeda/easyeda_parser_structs.cpp" )
target_include_directories( common-io-bucket-reference PUBLIC "${KICAD_REFERENCE_SOURCE}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( common-io-bucket-reference PUBLIC array-options-reference kimath nlohmann_json )

file( GLOB ORACLE_SHIMS CONFIGURE_DEPENDS "${ORACLE_OVERLAY}/shims/*.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${ORACLE_OVERLAY}/shims/text_parser.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${ORACLE_OVERLAY}/shims/camera_source.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${ORACLE_OVERLAY}/shims/camera_header.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${ORACLE_OVERLAY}/shims/gerber_values.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${ORACLE_OVERLAY}/shims/render_values.cpp" )
# Preserve accepted direct-object and weak-template selection order.
set( TRACK_WIDTH_SHIM "${ORACLE_OVERLAY}/shims/track_width.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${TRACK_WIDTH_SHIM}" )
add_library( track-width-adapter STATIC "${TRACK_WIDTH_SHIM}" )
target_include_directories( track-width-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( track-width-adapter PUBLIC track-width-reference nlohmann_json )
# Keep accepted adapter/template selection first in both final drivers.
set( TOOLBAR_REGISTRY_SHIM "${ORACLE_OVERLAY}/shims/toolbar_registry.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${TOOLBAR_REGISTRY_SHIM}" )
add_library( toolbar-registry-adapter STATIC "${TOOLBAR_REGISTRY_SHIM}" )
target_include_directories( toolbar-registry-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( toolbar-registry-adapter PUBLIC toolbar-registry-reference kimath nlohmann_json )
# Preserve accepted adapter and weak-template selection order.
set( BOM_SETTINGS_SHIM "${ORACLE_OVERLAY}/shims/bom_settings.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${BOM_SETTINGS_SHIM}" )
add_library( bom-settings-adapter STATIC "${BOM_SETTINGS_SHIM}" )
target_include_directories( bom-settings-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( bom-settings-adapter PUBLIC bom-settings-reference kimath nlohmann_json fmt )
# A final static adapter preserves every accepted direct-object/weak-template order.
set( CONVEX_HULL_SHIM "${ORACLE_OVERLAY}/shims/convex_hull_source.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${CONVEX_HULL_SHIM}" )
add_library( convex-hull-adapter STATIC "${CONVEX_HULL_SHIM}" )
target_include_directories( convex-hull-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( convex-hull-adapter PUBLIC kimath nlohmann_json )

set( VECTOR_UTILS_SHIM "${ORACLE_OVERLAY}/shims/vector_utils_source.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${VECTOR_UTILS_SHIM}" )
add_library( vector-utils-adapter STATIC "${VECTOR_UTILS_SHIM}" )
target_include_directories( vector-utils-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( vector-utils-adapter PUBLIC kimath nlohmann_json )
set( BEZIER_MANAGER_SHIM "${ORACLE_OVERLAY}/shims/bezier_geom_manager_source.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${BEZIER_MANAGER_SHIM}" )
add_library( bezier-manager-adapter STATIC "${BEZIER_MANAGER_SHIM}" )
target_include_directories( bezier-manager-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( bezier-manager-adapter PUBLIC kimath nlohmann_json )
set( VERTEX_SET_SHIM "${ORACLE_OVERLAY}/shims/vertex_set_source.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${VERTEX_SET_SHIM}" )
add_library( vertex-set-source-adapter STATIC "${VERTEX_SET_SHIM}" )
target_include_directories( vertex-set-source-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( vertex-set-source-adapter PUBLIC kimath nlohmann_json )
# Genuine evaluator source includes the exact mapped Lemon bytes, unchanged.
add_library( numeric-evaluator-reference STATIC "${ORACLE_OVERLAY}/shims/numeric_evaluator.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/libeval/numeric_evaluator.cpp" )
target_include_directories( numeric-evaluator-reference PUBLIC "${ORACLE_OVERLAY}"
    "${ORACLE_OVERLAY}/reference" "${CMAKE_BINARY_DIR}" )
target_compile_options( numeric-evaluator-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( numeric-evaluator-reference PUBLIC font-reference kimath nlohmann_json fmt::fmt )

# Keep the accepted complete string_utils.cpp owner; only the new adapter is compiled here.
set( STRING_UTILITIES_SHIM "${ORACLE_OVERLAY}/shims/string_utils.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${STRING_UTILITIES_SHIM}" )
add_library( string-utilities-adapter STATIC "${STRING_UTILITIES_SHIM}" )
target_include_directories( string-utilities-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( string-utilities-adapter PUBLIC font-reference numeric-evaluator-reference kimath nlohmann_json )

# Keep the complete parser and accepted node model in their own source owners.
set( SEXPR_PARSER_SHIM "${ORACLE_OVERLAY}/shims/sexpr_parser_source.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${SEXPR_PARSER_SHIM}" )
add_library( sexpr-parser-reference STATIC "${KICAD_REFERENCE_SOURCE}/libs/sexpr/sexpr_parser.cpp" )
target_link_libraries( sexpr-parser-reference PUBLIC sexpr-reference font-reference )
add_library( sexpr-parser-adapter STATIC "${SEXPR_PARSER_SHIM}" )
target_include_directories( sexpr-parser-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( sexpr-parser-adapter PUBLIC sexpr-parser-reference nlohmann_json )

# Complete unchanged owned material and palette sources; real headers supply row initialization.
add_library( materials-palettes-reference STATIC "${ORACLE_OVERLAY}/shims/materials_palettes.cpp"
    "${KICAD_REFERENCE_SOURCE}/pcb_calculator/common_data.cpp"
    "${KICAD_REFERENCE_SOURCE}/pcb_calculator/pcb_calculator_utils.cpp"
    "${KICAD_REFERENCE_SOURCE}/pcbnew/board_stackup_manager/stackup_predefined_prms.cpp" )
target_include_directories( materials-palettes-reference PUBLIC "${ORACLE_OVERLAY}"
    "${CMAKE_BINARY_DIR}" "${KICAD_REFERENCE_SOURCE}/pcb_calculator"
    "${KICAD_REFERENCE_SOURCE}/pcbnew" "${KICAD_REFERENCE_SOURCE}/common"
    "${KICAD_REFERENCE_SOURCE}/thirdparty/thread-pool"
    "${KICAD_REFERENCE_SOURCE}/thirdparty/dynamic_bitset" "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/include" )
target_compile_options( materials-palettes-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( materials-palettes-reference PUBLIC kimath nlohmann_json fmt::fmt )

# Complete native source for the TIME_LIMIT clock body and real mouse construction.
add_library( router-primitives-reference STATIC "${ORACLE_OVERLAY}/shims/router_primitives.cpp"
    "${KICAD_REFERENCE_SOURCE}/pcbnew/router/time_limit.cpp"
    "${KICAD_REFERENCE_SOURCE}/pcbnew/router/pns_mouse_trail_tracer.cpp" )
target_include_directories( router-primitives-reference PUBLIC "${ORACLE_OVERLAY}"
    "${KICAD_REFERENCE_SOURCE}/pcbnew" "${KICAD_REFERENCE_SOURCE}/common"
    "${KICAD_REFERENCE_SOURCE}/thirdparty/dynamic_bitset" "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/include" )
target_compile_options( router-primitives-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( router-primitives-reference PUBLIC kimath nlohmann_json fmt::fmt )

# The complete unchanged primitive sources and source constructor for header getters.
find_path( ORACLE_OCCT_INCLUDE NCollection_Vec4.hxx PATH_SUFFIXES opencascade REQUIRED )
find_library( ORACLE_OCCT_KERNEL TKernel REQUIRED )
find_library( ORACLE_OCCT_MATH TKMath REQUIRED )
add_library( u3d-reference STATIC "${ORACLE_OVERLAY}/shims/u3d.cpp"
    "${KICAD_REFERENCE_SOURCE}/pcbnew/exporters/u3d/bit_stream_writer.cpp"
    "${KICAD_REFERENCE_SOURCE}/pcbnew/exporters/u3d/context_manager.cpp"
    "${KICAD_REFERENCE_SOURCE}/pcbnew/exporters/u3d/constants.cpp"
    "${KICAD_REFERENCE_SOURCE}/pcbnew/exporters/u3d/data_block.cpp"
    "${KICAD_REFERENCE_SOURCE}/pcbnew/exporters/u3d/writer.cpp" )
target_include_directories( u3d-reference PUBLIC "${ORACLE_OVERLAY}"
    "${KICAD_REFERENCE_SOURCE}/pcbnew" "${ORACLE_OCCT_INCLUDE}" )
target_compile_options( u3d-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( u3d-reference PUBLIC kimath nlohmann_json "${ORACLE_OCCT_KERNEL}" "${ORACLE_OCCT_MATH}" )

set( EASYEDAPRO_SHIM "${ORACLE_OVERLAY}/shims/easyedapro.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${EASYEDAPRO_SHIM}" )
add_library( easyedapro-reference STATIC "${EASYEDAPRO_SHIM}"
    "${KICAD_REFERENCE_SOURCE}/common/io/easyedapro/easyedapro_parser.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/io/easyedapro/easyedapro_import_utils.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/io/easyedapro/easyedapro_v3_parser.cpp" )
target_include_directories( easyedapro-reference PRIVATE "${ORACLE_OVERLAY}" "${KICAD_REFERENCE_SOURCE}/common" "${CMAKE_BINARY_DIR}" )
target_compile_options( easyedapro-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( easyedapro-reference PUBLIC kimath core nlohmann_json )
set( FONT_DIVIDERS_SHIM "${ORACLE_OVERLAY}/shims/font_dividers.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${FONT_DIVIDERS_SHIM}" )
add_library( font-dividers-reference STATIC "${FONT_DIVIDERS_SHIM}"
    "${KICAD_REFERENCE_SOURCE}/common/newstroke_font.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/r_divider_solver.cpp" )
target_include_directories( font-dividers-reference PRIVATE "${ORACLE_OVERLAY}" )
target_link_libraries( font-dividers-reference PUBLIC nlohmann_json )
set( REPORT_SEVERITY_SHIM "${ORACLE_OVERLAY}/shims/report_severity.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${REPORT_SEVERITY_SHIM}" )
add_library( report-severity-reference STATIC "${REPORT_SEVERITY_SHIM}"
    "${KICAD_REFERENCE_SOURCE}/common/widgets/report_severity.cpp" )
target_include_directories( report-severity-reference PRIVATE "${ORACLE_OVERLAY}" )
target_link_libraries( report-severity-reference PUBLIC nlohmann_json ${wxWidgets_LIBRARIES} )
# Keep new weak-template instantiations after the accepted adapter closure.
set( OVAL_SOURCE_SHIM "${ORACLE_OVERLAY}/shims/oval_source.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${OVAL_SOURCE_SHIM}" )
add_library( oval-source-adapter STATIC "${OVAL_SOURCE_SHIM}" )
target_include_directories( oval-source-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( oval-source-adapter PUBLIC kimath nlohmann_json )
# Preserve accepted direct-object and template selection by linking the new adapter last.
set( TEARDROP_PARAMETERS_SHIM "${ORACLE_OVERLAY}/shims/teardrop_parameters.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${TEARDROP_PARAMETERS_SHIM}" )
add_library( teardrop-parameters-reference STATIC "${TEARDROP_PARAMETERS_SHIM}"
             "${KICAD_REFERENCE_SOURCE}/pcbnew/teardrop/teardrop_parameters.cpp" )
target_include_directories( teardrop-parameters-reference PRIVATE "${ORACLE_OVERLAY}"
    "${CMAKE_BINARY_DIR}" "${KICAD_REFERENCE_SOURCE}" "${KICAD_REFERENCE_SOURCE}/include" )
target_link_libraries( teardrop-parameters-reference PUBLIC kimath nlohmann_json )
# Genuine PNS source and board/router header prerequisites, after accepted adapters.
set( ROUTER_SIZES_SHIM "${ORACLE_OVERLAY}/shims/router_sizes.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${ROUTER_SIZES_SHIM}" )
add_library( router-sizes-reference STATIC "${ROUTER_SIZES_SHIM}"
             "${KICAD_REFERENCE_SOURCE}/pcbnew/router/pns_sizes_settings.cpp" )
target_include_directories( router-sizes-reference PRIVATE "${ORACLE_OVERLAY}"
    "${CMAKE_BINARY_DIR}" "${KICAD_REFERENCE_SOURCE}/pcbnew" "${KICAD_REFERENCE_SOURCE}/pcbnew/router"
    "${KICAD_REFERENCE_SOURCE}/common" "${KICAD_REFERENCE_SOURCE}/thirdparty/dynamic_bitset"
    "${KICAD_REFERENCE_SOURCE}/thirdparty/thread-pool" "${KICAD_REFERENCE_SOURCE}/thirdparty/expected/include"
    "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/include" )
target_link_libraries( router-sizes-reference PUBLIC kimath nlohmann_json )

set( GEOMETRY_PURE_P002_SHIM "${ORACLE_OVERLAY}/shims/geometry_pure_p002.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${GEOMETRY_PURE_P002_SHIM}" )
set( DIRECTION45_SOURCE_SHIM "${ORACLE_OVERLAY}/shims/direction45_source.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${DIRECTION45_SOURCE_SHIM}" )
# GNU ld keeps the first weak/COMDAT template definition. Preserve the measured
# matrix adapter's selection when the later hash adapter is present: alphabetical
# glob order would otherwise put kimath_header_hash before kimath_math and select
# differently compiled JSON/string helpers. Both executables use the same order.
set( COMMON_IO_BUCKET_SHIM "${ORACLE_OVERLAY}/shims/common_io_bucket.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${COMMON_IO_BUCKET_SHIM}" )
add_library( common-io-bucket-adapter STATIC "${COMMON_IO_BUCKET_SHIM}" )
target_include_directories( common-io-bucket-adapter PRIVATE "${ORACLE_OVERLAY}" "${KICAD_REFERENCE_SOURCE}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( common-io-bucket-adapter PUBLIC common-io-bucket-reference kimath nlohmann_json )

set( MATRIX_SHIM "${ORACLE_OVERLAY}/shims/kimath_math.cpp" )
set( HASH_SHIM "${ORACLE_OVERLAY}/shims/kimath_header_hash.cpp" )
if( MATRIX_SHIM IN_LIST ORACLE_SHIMS AND HASH_SHIM IN_LIST ORACLE_SHIMS )
    list( REMOVE_ITEM ORACLE_SHIMS "${HASH_SHIM}" )
    list( FIND ORACLE_SHIMS "${MATRIX_SHIM}" MATRIX_SHIM_INDEX )
    math( EXPR HASH_SHIM_INDEX "${MATRIX_SHIM_INDEX} + 1" )
    list( INSERT ORACLE_SHIMS ${HASH_SHIM_INDEX} "${HASH_SHIM}" )
endif()
# Add the utility/box adapter after already qualified weak template definitions.
set( UTIL_BOX_SHIM "${ORACLE_OVERLAY}/shims/util_box.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${UTIL_BOX_SHIM}" )
list( APPEND ORACLE_SHIMS "${UTIL_BOX_SHIM}" )
# Adapters for out-of-line kimath sources (shims/kimath_src_*.cpp) follow every
# previously qualified adapter, in name order, so their weak template copies are
# never selected ahead of an earlier adapter's.
file( GLOB KIMATH_SRC_SHIMS CONFIGURE_DEPENDS "${ORACLE_OVERLAY}/shims/kimath_src_*.cpp" )
if( KIMATH_SRC_SHIMS )
    list( SORT KIMATH_SRC_SHIMS )
    list( REMOVE_ITEM ORACLE_SHIMS ${KIMATH_SRC_SHIMS} )
    list( APPEND ORACLE_SHIMS ${KIMATH_SRC_SHIMS} )
endif()
# Keep previously qualified adapters first when selecting weak template bodies: the
# Clipper2 header adapter follows them, and the geometry adapter stays last.
set( CLIPPER2_SHIM "${ORACLE_OVERLAY}/shims/clipper2_core_engine.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${CLIPPER2_SHIM}" )
list( APPEND ORACLE_SHIMS "${CLIPPER2_SHIM}" )
# The libs/core header adapter follows every previously qualified adapter too.
set( CORE_INCLUDE_SHIM "${ORACLE_OVERLAY}/shims/core_include_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${CORE_INCLUDE_SHIM}" )
list( APPEND ORACLE_SHIMS "${CORE_INCLUDE_SHIM}" )
# The engine source adapter compiles the pinned clipper.engine.cpp itself into its translation
# unit (in a renamed namespace) to reach its private and file-local bodies; it follows the
# header adapter so no earlier weak definition changes.
set( CLIPPER2_ENGINE_P001_SHIM "${ORACLE_OVERLAY}/shims/clipper2_engine_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${CLIPPER2_ENGINE_P001_SHIM}" )
list( APPEND ORACLE_SHIMS "${CLIPPER2_ENGINE_P001_SHIM}" )
set_source_files_properties( "${CLIPPER2_ENGINE_P001_SHIM}" PROPERTIES INCLUDE_DIRECTORIES
                             "${KICAD_REFERENCE_SOURCE}/thirdparty/clipper2/Clipper2Lib/src" )
# The vector2wx adapter follows every previously qualified adapter, so none of its weak
# template copies (VECTOR2, JSON helpers) is selected ahead of an earlier adapter's.
set( VECTOR2WX_SHIM "${ORACLE_OVERLAY}/shims/vector2wx.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${VECTOR2WX_SHIM}" )
list( APPEND ORACLE_SHIMS "${VECTOR2WX_SHIM}" )
# The kiplatform Unix adapter follows every previously qualified adapter, vector2wx included.
set( KIPLATFORM_UNIX_SHIM "${ORACLE_OVERLAY}/shims/kiplatform_unix_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${KIPLATFORM_UNIX_SHIM}" )
list( APPEND ORACLE_SHIMS "${KIPLATFORM_UNIX_SHIM}" )
set( GEOMETRY_SHIM "${ORACLE_OVERLAY}/shims/geometry_headers.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${GEOMETRY_SHIM}" )
list( APPEND ORACLE_SHIMS "${GEOMETRY_SHIM}" )
# The rectangle clipping adapter follows every earlier adapter, so its weak template copies
# are never selected ahead of theirs.
set( RECTCLIP_SHIM "${ORACLE_OVERLAY}/shims/clipper2_rectclip.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${RECTCLIP_SHIM}" )
list( APPEND ORACLE_SHIMS "${RECTCLIP_SHIM}" )
# Two extra compilations of the pinned, unmodified clipper.rectclip.cpp for that adapter
# (reference/clipper2_rectclip_replay.h): an uninstrumented copy for the file's inline helpers
# and a UB replay with UBSan in trap mode and _GLIBCXX_ASSERTIONS. Each renames namespace
# Clipper2Lib in its own translation unit; neither replaces the genuine archive's code.
add_library( clipper2-rectclip-replay STATIC
    "${ORACLE_OVERLAY}/reference/clipper2_rectclip_copy.cpp"
    "${ORACLE_OVERLAY}/reference/clipper2_rectclip_guard.cpp" )
target_include_directories( clipper2-rectclip-replay PRIVATE "${ORACLE_OVERLAY}/reference"
    "${KICAD_REFERENCE_SOURCE}/thirdparty/clipper2/Clipper2Lib/src" )
target_link_libraries( clipper2-rectclip-replay PRIVATE clipper2 )
if( CMAKE_CXX_COMPILER_ID STREQUAL "GNU" )
    set( RECTCLIP_TRAP -fsanitize-undefined-trap-on-error )
else()
    set( RECTCLIP_TRAP -fsanitize-trap=all )
endif()
set_source_files_properties( "${ORACLE_OVERLAY}/reference/clipper2_rectclip_guard.cpp"
    PROPERTIES COMPILE_OPTIONS
    "-fsanitize=undefined;-fsanitize=float-cast-overflow;-fno-sanitize=vptr;${RECTCLIP_TRAP};-D_GLIBCXX_ASSERTIONS" )
# The map_helpers adapter follows every previously qualified adapter, so its weak
# wxString/std::map/JSON template copies are never selected ahead of theirs.
set( MAP_HELPERS_SHIM "${ORACLE_OVERLAY}/shims/core_map_helpers.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${MAP_HELPERS_SHIM}" )
list( APPEND ORACLE_SHIMS "${MAP_HELPERS_SHIM}" )
# The application include/core adapter follows every previously qualified adapter, so none
# of its weak template copies (VECTOR2, EDA_ANGLE, JSON helpers) is selected ahead of theirs.
set( CORE_APP_INCLUDE_SHIM "${ORACLE_OVERLAY}/shims/core_app_include_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${CORE_APP_INCLUDE_SHIM}" )
list( APPEND ORACLE_SHIMS "${CORE_APP_INCLUDE_SHIM}" )
# The policy adapter and the unchanged pinned Unix policy source it calls across
# the TU boundary follow every previously qualified object, the map_helpers adapter,
# geometry adapter and reference config included, so they can supply only weak
# definitions none of those provide and every earlier template selection is unchanged.
set( KIPLATFORM_POLICY_SHIM "${ORACLE_OVERLAY}/shims/kiplatform_policy.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${KIPLATFORM_POLICY_SHIM}" )
set( KIPLATFORM_POLICY_SOURCE "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/os/unix/policy.cpp" )
# The engine source p002 adapter compiles the pinned clipper.engine.cpp and clipper.offset.cpp
# into its own translation unit (in a renamed namespace). It follows every previously
# qualified object, the policy adapter and source included, so every earlier weak template
# selection is unchanged.
set( CLIPPER2_ENGINE_P002_SHIM "${ORACLE_OVERLAY}/shims/clipper2_engine_p002.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${CLIPPER2_ENGINE_P002_SHIM}" )
set_source_files_properties( "${CLIPPER2_ENGINE_P002_SHIM}" PROPERTIES INCLUDE_DIRECTORIES
                             "${KICAD_REFERENCE_SOURCE}/thirdparty/clipper2/Clipper2Lib/src" )
# The wx_stl_compat adapter follows every previously qualified object, the policy adapter
# and its pinned source included, so none of its weak wxString/std::map/JSON template
# copies is selected ahead of an earlier adapter's and every accepted selection is unchanged.
set( WX_STL_COMPAT_SHIM "${ORACLE_OVERLAY}/shims/core_wx_stl_compat.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${WX_STL_COMPAT_SHIM}" )
# The libs/sexpr adapter follows every previously qualified object, the wx_stl_compat adapter
# included, so none of its weak JSON/std::string template copies is selected ahead of theirs.
set( SEXPR_SHIM "${ORACLE_OVERLAY}/shims/libs_sexpr.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${SEXPR_SHIM}" )
# The seg.h / shape header adapter follows every previously qualified object, the wx_stl_compat
# and libs/sexpr adapters included, so none of its weak template copies (VECTOR2, SEG,
# EDA_ANGLE, BOX2, JSON helpers) is selected ahead of an earlier adapter's and every accepted
# selection is unchanged.
set( SHAPE_HEADERS_P003_SHIM "${ORACLE_OVERLAY}/shims/kimath_include_geometry_p003.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${SHAPE_HEADERS_P003_SHIM}" )
# The clipper.h/clipper.minkowski.h header adapter follows every previously qualified object,
# the wx_stl_compat, libs/sexpr and shape header adapters included, so none of its weak
# template copies (the inline Clipper2 headers, JSON helpers) is selected ahead of an earlier
# adapter's.
set( CLIPPER2_INCLUDE_P002_SHIM "${ORACLE_OVERLAY}/shims/clipper2_include_p002.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${CLIPPER2_INCLUDE_P002_SHIM}" )
# The trigo.cpp source adapter follows every previously qualified object, the clipper.h header
# adapter included, so none of its weak template copies (VECTOR2, SEG, EDA_ANGLE, JSON helpers)
# is selected ahead of an earlier adapter's and every accepted selection is unchanged.
set( TRIGO_SOURCE_P001_SHIM "${ORACLE_OVERLAY}/shims/trigo_source_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${TRIGO_SOURCE_P001_SHIM}" )
# The kiplatform public header adapter and its probe follow every previously qualified object,
# the clipper.h header and trigo.cpp source adapters included, so none of their weak template
# copies (wxString, std::function, JSON helpers) is selected ahead of an earlier adapter's.
# The probe compiles the pinned io.h, secrets.h and ui.h with namespace KIPLATFORM renamed and
# defines only symbols in that renamed namespace, never a genuine KIPLATFORM function.
set( KIPLATFORM_INCLUDE_P001_SHIM "${ORACLE_OVERLAY}/shims/kiplatform_include_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${KIPLATFORM_INCLUDE_P001_SHIM}" )
set( KIPLATFORM_INCLUDE_P001_PROBE "${ORACLE_OVERLAY}/reference/kiplatform_include_probe.cpp" )
# The include/font header adapter follows every previously qualified object, the trigo.cpp
# source adapter and the kiplatform public header adapter and probe included, so none of its
# weak template copies (wxString, VECTOR2, BOX2, EDA_ANGLE, JSON helpers) is selected ahead of
# an earlier adapter's; its font-reference archive is linked after every earlier archive.
set( FONT_P001_SHIM "${ORACLE_OVERLAY}/shims/include_font_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${FONT_P001_SHIM}" )
# The trigo.h inline body adapter follows every previously qualified object, the include/font
# header adapter included, so none of its weak template copies (VECTOR2, EDA_ANGLE, the trigo.h
# inline bodies, JSON helpers) is selected ahead of an earlier adapter's.
set( TRIGO_HEADER_P001_SHIM "${ORACLE_OVERLAY}/shims/trigo_header_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${TRIGO_HEADER_P001_SHIM}" )
# The kimath geometry pure p001 header adapter follows every previously qualified object, the
# trigo.h inline body adapter included, so none of its weak template copies (VECTOR2, SEG,
# SHAPE_ARC, DIRECTION_45, the geometry_utils.h templates, JSON helpers) is selected ahead of an
# earlier adapter's.
set( GEOMETRY_P001_SHIM "${ORACLE_OVERLAY}/shims/kimath_include_geometry_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${GEOMETRY_P001_SHIM}" )
# The line.cpp source adapter follows every previously qualified object, the geometry pure p001
# header adapter included, so none of its weak template copies (VECTOR2, SEG, LINE, JSON helpers) is
# selected ahead of an earlier adapter's.
set( LINE_SOURCE_P001_SHIM "${ORACLE_OVERLAY}/shims/line_source_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${LINE_SOURCE_P001_SHIM}" )
# The shape_line_chain.h / shape_index.h / shape_index_list.h adapter follows every previously
# qualified object, the line.cpp source adapter included, so none of its weak template
# copies (VECTOR2, SEG, BOX2, SHAPE_LINE_CHAIN, the COW R-tree, JSON helpers) is selected ahead of
# an earlier adapter's.
set( SHAPE_LINE_CHAIN_P004_SHIM "${ORACLE_OVERLAY}/shims/kimath_include_geometry_p004.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${SHAPE_LINE_CHAIN_P004_SHIM}" )
# The transform_trs.cpp source adapter follows every previously qualified object, the
# transform_trs.cpp source adapter included, so none of its weak template copies (VECTOR2,
# EDA_ANGLE, TRANSFORM_TRS, JSON helpers) is selected ahead of an earlier adapter's.
set( TRANSFORM_TRS_P001_SHIM "${ORACLE_OVERLAY}/shims/transform_trs_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${TRANSFORM_TRS_P001_SHIM}" )
# The grid_geometry.cpp source adapter follows every previously qualified object, the
# transform_trs.cpp source adapter included, so none of its weak template copies (VECTOR2,
# EDA_ANGLE, the trigo.h inline bodies, wxString, JSON helpers) is selected ahead of an earlier
# adapter's.
set( GRID_GEOMETRY_P001_SHIM "${ORACLE_OVERLAY}/shims/grid_geometry_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${GRID_GEOMETRY_P001_SHIM}" )
# The half_line.cpp source adapter follows every previously qualified object, the
# grid_geometry.cpp source adapter included, so none of its weak template copies (VECTOR2, SEG,
# HALF_LINE, JSON helpers) is selected ahead of an earlier adapter's.
set( HALF_LINE_SOURCE_P001_SHIM "${ORACLE_OVERLAY}/shims/half_line_source_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${HALF_LINE_SOURCE_P001_SHIM}" )
# The shape_arc.cpp source adapter follows every previously qualified object, the
# half_line.cpp source adapter included, so none of its weak template copies (VECTOR2, SEG, BOX2,
# CIRCLE, SHAPE_ARC, SHAPE_LINE_CHAIN, JSON helpers) is selected ahead of an earlier adapter's.
set( SHAPE_ARC_SOURCE_P001_SHIM "${ORACLE_OVERLAY}/shims/kimath_src_shape_arc.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${SHAPE_ARC_SOURCE_P001_SHIM}" )
# The bezier_curves.cpp adapter follows every previously qualified object, the shape_arc.cpp
# source adapter included, so none of its weak template copies (VECTOR2, EDA_ANGLE, ELLIPSE,
# BEZIER, JSON and wxString helpers) is selected ahead of an earlier adapter's.
set( BEZIER_CURVES_P001_SHIM "${ORACLE_OVERLAY}/shims/kimath_src_bezier_curves.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${BEZIER_CURVES_P001_SHIM}" )
# The unix application ui adapter follows every previously qualified object, the
# bezier_curves.cpp adapter included, so none of its weak template copies (wxString,
# std::function, JSON helpers) is selected ahead of an earlier adapter's; its
# kiplatform-unix-ui-reference archive is linked after every earlier archive.
set( KIPLATFORM_UNIX_UI_P001_SHIM "${ORACLE_OVERLAY}/shims/kiplatform_unix_ui_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${KIPLATFORM_UNIX_UI_P001_SHIM}" )
# The wxgtk Wayland pointer-constraints adapter follows every previously qualified object, the
# unix application ui adapter included, so none of its weak template copies (JSON helpers)
# is selected ahead of an earlier adapter's. It compiles the pinned wayland-scanner header, and
# the executable compiles the pinned, unchanged .c, against the system libwayland-client headers
# (libwayland-dev, locked in the reference environment since candidate-3 as a GTK 3 dependency).
# Both are built only when pkg-config finds wayland-client; without it the oracle omits this one
# unit, every other adapter is unchanged, and the unit's own live workflow (which installs
# libwayland-dev) and the rust-port gate compare it.
set( KIPLATFORM_WXGTK_P001_SHIM "${ORACLE_OVERLAY}/shims/kiplatform_wxgtk_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${KIPLATFORM_WXGTK_P001_SHIM}" )
pkg_check_modules( ORACLE_WAYLAND_CLIENT QUIET IMPORTED_TARGET wayland-client )
set( KIPLATFORM_WXGTK_P001_SOURCES )
if( ORACLE_WAYLAND_CLIENT_FOUND )
    set( KIPLATFORM_WXGTK_P001_SOURCE
         "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/port/wxgtk/wayland-pointer-constraints-unstable-v1.c" )
    set( KIPLATFORM_WXGTK_P001_SOURCES "${KIPLATFORM_WXGTK_P001_SHIM}" "${KIPLATFORM_WXGTK_P001_SOURCE}" )
    set_source_files_properties( "${KIPLATFORM_WXGTK_P001_SHIM}" PROPERTIES INCLUDE_DIRECTORIES
                                 "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/port/wxgtk" )
    set_source_files_properties( registry.cpp PROPERTIES COMPILE_DEFINITIONS
                                 ORACLE_KIPLATFORM_WXGTK_P001 )
    message( STATUS "wxgtk Wayland pointer-constraints adapter: wayland-client ${ORACLE_WAYLAND_CLIENT_VERSION}" )
else()
    message( STATUS "wxgtk Wayland pointer-constraints adapter omitted: wayland-client not found" )
endif()
# The libs/snap header adapter follows every previously qualified object, the wxgtk Wayland
# pointer-constraints adapter included, so none of its weak template copies (VECTOR2, BOX2, SEG,
# LINE, HALF_LINE, std::function, JSON helpers) is selected ahead of an earlier adapter's. Only
# this adapter reads the pinned libs/snap headers.
set( SNAP_HEADERS_P001_SHIM "${ORACLE_OVERLAY}/shims/snap_headers_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${SNAP_HEADERS_P001_SHIM}" )
set_source_files_properties( "${SNAP_HEADERS_P001_SHIM}" PROPERTIES INCLUDE_DIRECTORIES
                             "${KICAD_REFERENCE_SOURCE}/libs/snap/include" )
# The printing.h header adapter and its probe follow every previously qualified object, the
# libs/snap header adapter included, so none of their weak template copies (wxString,
# JSON helpers) is selected ahead of an earlier adapter's. The probe compiles the pinned
# printing.h with namespace KIPLATFORM renamed and defines only symbols in that renamed
# namespace, never a genuine KIPLATFORM function.
set( KIPLATFORM_PRINTING_P001_SHIM "${ORACLE_OVERLAY}/shims/kiplatform_printing_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${KIPLATFORM_PRINTING_P001_SHIM}" )
set( KIPLATFORM_PRINTING_P001_PROBE "${ORACLE_OVERLAY}/reference/kiplatform_printing_probe.cpp" )
# The policy.h header adapter and its probe follow every previously qualified object, the
# printing.h header adapter included, so none of their weak template copies (wxString,
# std::optional, JSON helpers) is selected ahead of an earlier adapter's. The adapter
# instantiates the genuine GetPolicyEnum<T> over the linked Unix policy.cpp; the probe compiles
# the pinned policy.h with namespace KIPLATFORM renamed and defines only symbols in that renamed
# namespace, never a genuine KIPLATFORM function.
set( KIPLATFORM_POLICY_HEADER_P001_SHIM "${ORACLE_OVERLAY}/shims/kiplatform_policy_header_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${KIPLATFORM_POLICY_HEADER_P001_SHIM}" )
set( KIPLATFORM_POLICY_HEADER_P001_PROBE
     "${ORACLE_OVERLAY}/reference/kiplatform_policy_header_probe.cpp" )
# The include/gal/color4d.h header adapter follows every previously qualified object, the
# policy.h header adapter and its probe included, so none of its weak template copies (wxString,
# the shared_ptr control blocks, JSON helpers) is selected ahead of an earlier adapter's.
set( COLOR4D_P001_SHIM "${ORACLE_OVERLAY}/shims/color4d_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${COLOR4D_P001_SHIM}" )
# The include/io header adapter follows every previously qualified object, the
# include/gal/color4d.h header adapter included, so none of its weak template copies (wxString,
# std::vector, std::string, JSON helpers) is selected ahead of an earlier adapter's; its
# io-base-reference archive is linked after every earlier archive.
set( IO_P001_SHIM "${ORACLE_OVERLAY}/shims/include_io_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${IO_P001_SHIM}" )
set( VIEW_HEADERS_P001_SHIM "${ORACLE_OVERLAY}/shims/view_headers_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${VIEW_HEADERS_P001_SHIM}" )
# The common.application.pure.p001 adapter follows every previously qualified object, the
# include/view header adapter included, so none of its weak template copies (wxString, JSON
# helpers) is selected ahead of an earlier adapter's. It brings the genuine pinned
# common/dpi_scaling.cpp, executable_names.cpp and lseq.cpp, and two overlay translation units
# that include the unchanged locale_io.cpp (Linux configuration) and the Windows configurations
# of executable_names.cpp and locale_io.cpp (reference/common_p001_access.h).
set( COMMON_PURE_P001_SHIM "${ORACLE_OVERLAY}/shims/common_pure_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${COMMON_PURE_P001_SHIM}" )
set( COMMON_PURE_P001_REFERENCE
    "${KICAD_REFERENCE_SOURCE}/common/dpi_scaling.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/executable_names.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/lseq.cpp"
    "${ORACLE_OVERLAY}/reference/common_p001_locale_io.cpp"
    "${ORACLE_OVERLAY}/reference/common_p001_windows.cpp" )
set_source_files_properties( "${ORACLE_OVERLAY}/reference/common_p001_locale_io.cpp"
    "${ORACLE_OVERLAY}/reference/common_p001_windows.cpp" PROPERTIES INCLUDE_DIRECTORIES
    "${KICAD_REFERENCE_SOURCE}" )
# The libs/kinng adapter follows every previously qualified object, the
# common.application.pure.p001 adapter included, so none of its weak template copies (JSON helpers)
# is selected ahead of an earlier adapter's. reference/kinng_recorded.cpp compiles the pinned,
# unchanged libs/kinng/src/kinng.cpp against the system nng headers (libnng-dev) with its nng calls
# and wxLogTrace renamed to recorders; nothing of libnng is linked. That package is locked in the
# reference environment since candidate-4. Both are built only when its headers are found; without
# them the oracle omits the kinng units, every other adapter is unchanged, and the units' own live
# workflow (which installs libnng-dev and requires the adapter) and the rust-port gate compare
# them.
set( KINNG_INCLUDE_P001_SHIM "${ORACLE_OVERLAY}/shims/kinng_include_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${KINNG_INCLUDE_P001_SHIM}" )
set( KINNG_SRC_P001_SHIM "${ORACLE_OVERLAY}/shims/kinng_src_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${KINNG_SRC_P001_SHIM}" )
find_path( ORACLE_NNG_INCLUDE_DIR nng/nng.h )
set( KINNG_SOURCES )
if( ORACLE_NNG_INCLUDE_DIR AND EXISTS "${ORACLE_NNG_INCLUDE_DIR}/nng/protocol/reqrep0/rep.h" )
    set( KINNG_RECORDED "${ORACLE_OVERLAY}/reference/kinng_recorded.cpp" )
    set( KINNG_SOURCES "${KINNG_INCLUDE_P001_SHIM}" "${KINNG_SRC_P001_SHIM}" "${KINNG_RECORDED}" )
    set_property( SOURCE ${KINNG_SOURCES} APPEND PROPERTY INCLUDE_DIRECTORIES
                  "${ORACLE_OVERLAY}/reference" "${KICAD_REFERENCE_SOURCE}/libs/kinng/include"
                  "${KICAD_REFERENCE_SOURCE}/libs/kinng/src" )
    set_property( SOURCE registry.cpp APPEND PROPERTY COMPILE_DEFINITIONS ORACLE_KINNG )
    message( STATUS "kinng adapter: nng headers in ${ORACLE_NNG_INCLUDE_DIR}" )
else()
    message( STATUS "kinng adapter omitted: nng headers (libnng-dev) not found" )
endif()
# The shape_poly_set.h / shape_poly_tri_index.h header adapter follows every previously qualified
# object, the libs/kinng adapter included, so none of its weak template copies (VECTOR2, SEG, BOX2,
# SHAPE_LINE_CHAIN, SHAPE_POLY_SET, the packed R-tree, JSON helpers) is selected ahead of an
# earlier adapter's.
set( SHAPE_POLY_SET_P005_SHIM "${ORACLE_OVERLAY}/shims/kimath_include_geometry_p005.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${SHAPE_POLY_SET_P005_SHIM}" )
# The os/common/io.cpp adapter follows every previously qualified object, the shape_poly_set.h
# header adapter included, so none of its weak template copies (wxString, std::optional,
# std::function, JSON helpers) is selected ahead of an earlier adapter's. It compiles no reference
# source of its own: the pinned os/common/io.cpp is in kiplatform-unix-ui-reference, and its calls
# reach the unix application ui adapter's --wrap fakes, which it arms through
# shims/kiplatform_unix_ui_p001_fakes.h.
set( KIPLATFORM_OS_COMMON_UI_P001_SHIM "${ORACLE_OVERLAY}/shims/kiplatform_os_common_ui_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${KIPLATFORM_OS_COMMON_UI_P001_SHIM}" )
# The include/view view.h and view_controls.h adapter follows every previously qualified object,
# the os/common/io.cpp adapter included, so none of its weak template copies (JSON helpers,
# wxString) is selected ahead of an earlier adapter's. Its VIEW and VIEW_CONTROLS are the genuine
# pinned common/view/view.cpp and view_controls.cpp of the view-reference archive.
set( VIEW_P001_SHIM "${ORACLE_OVERLAY}/shims/view_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${VIEW_P001_SHIM}" )
# The include/properties header adapter follows every previously qualified object, the
# include/view view.h and view_controls.h adapter included, so none of its weak template copies
# (wxString, wxAny value types, JSON helpers) is selected ahead of an earlier adapter's; its
# properties-reference archive is linked after every earlier archive.
set( PROPERTIES_P002_SHIM "${ORACLE_OVERLAY}/shims/properties_p002.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${PROPERTIES_P002_SHIM}" )
# The wxgtk application ui adapter follows every previously qualified object, the
# include/properties header adapter included, so none of its weak template copies (wxString,
# std::function, JSON helpers) is selected ahead of an earlier adapter's. It compiles the pinned,
# unchanged libs/kiplatform/port/wxgtk/{ui,touchpad,webview}.cpp by inclusion, with every GTK,
# GDK, GLib, X11, libwayland-client, dlsym and wxWidgets call they make bound to a recorder, so
# nothing of those libraries runs. It needs the system GTK 3 and libwayland-client headers and the
# pointer-constraints interface tables of the wxgtk Wayland adapter, so it is built exactly when
# that adapter is.
set( KIPLATFORM_WXGTK_UI_P001_SHIM "${ORACLE_OVERLAY}/shims/kiplatform_wxgtk_ui_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${KIPLATFORM_WXGTK_UI_P001_SHIM}" )
set( KIPLATFORM_WXGTK_UI_P001_SOURCES )
if( ORACLE_WAYLAND_CLIENT_FOUND )
    set( KIPLATFORM_WXGTK_UI_P001_SOURCES "${KIPLATFORM_WXGTK_UI_P001_SHIM}" )
    set_property( SOURCE "${KIPLATFORM_WXGTK_UI_P001_SHIM}" APPEND PROPERTY INCLUDE_DIRECTORIES
                  "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/port/wxgtk" )
    set_property( SOURCE registry.cpp APPEND PROPERTY COMPILE_DEFINITIONS
                  ORACLE_KIPLATFORM_WXGTK_UI_P001 )
    message( STATUS "wxgtk application ui adapter: built with the Wayland adapter" )
else()
    message( STATUS "wxgtk application ui adapter omitted: wayland-client not found" )
endif()
# The include/libraries header adapter follows every previously qualified object, the wxgtk
# application ui adapter included, so none of its weak template copies (wxString, std::deque,
# JSON helpers) is selected ahead of an earlier adapter's; its library-table-reference archive is
# linked after every earlier archive.
set( LIBRARY_TABLE_P001_SHIM "${ORACLE_OVERLAY}/shims/library_table_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${LIBRARY_TABLE_P001_SHIM}" )
set_source_files_properties( "${LIBRARY_TABLE_P001_SHIM}" PROPERTIES INCLUDE_DIRECTORIES
                             "${KICAD_REFERENCE_SOURCE}/thirdparty/expected/include" )
# The include/gal pure header adapter follows every previously qualified object, the
# include/libraries header adapter included, so none of its weak template copies (wxString,
# std::unique_ptr, JSON helpers) is selected ahead of an earlier adapter's.
# reference/gal_pure_cursor_probe.cpp compiles the pinned cursors.h with CURSOR_STORE renamed and
# defines only the renamed class's recording GetCursor, never a genuine CURSOR_STORE symbol (the
# genuine cursors.cpp is in the later common-gal-reference archive, with the wxgtk ui adapter,
# and the renamed class shares none of its symbols); the gal-display-options-reference archive is
# linked after every earlier archive.
set( GAL_PURE_P001_SHIM "${ORACLE_OVERLAY}/shims/gal_pure_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${GAL_PURE_P001_SHIM}" )
set( GAL_PURE_P001_PROBE "${ORACLE_OVERLAY}/reference/gal_pure_cursor_probe.cpp" )
# The libs/core UI-class header adapter (kicad_algo.h, multivector.h, raii.h, utf8.h and
# json_serializers.h) follows every previously qualified object, the include/gal pure header
# adapter included, so none of its weak template copies (wxString, nlohmann::json,
# boost::ptr_vector, std::sort, std::unique) is selected ahead of an earlier adapter's. It compiles
# the five pinned headers unchanged; utf8.h's out-of-line members are the genuine
# libs/core/utf8.cpp of the core archive kimath links.
set( CORE_UI_HEADERS_P001_SHIM "${ORACLE_OVERLAY}/shims/core_ui_headers_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${CORE_UI_HEADERS_P001_SHIM}" )
# The include/page_info.h, printout.h and logging.h adapter follows every previously qualified
# object, the libs/core UI-class header adapter included, so none of its weak template copies
# (wxString, JSON helpers, VECTOR2) is selected ahead of an earlier adapter's. Its PAGE_INFO is the
# genuine pinned common/page_info.cpp of page-info-reference, and the wxWidgets calls of
# WX_LOG_TRACE_ONLY's base class are its --wrap recorders: the base constructor (recorded and
# forwarded) and wxLogChain::DoLogRecord (recorded while a case is armed, forwarded otherwise).
set( INCLUDE_UI_P010_SHIM "${ORACLE_OVERLAY}/shims/include_ui_p010.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${INCLUDE_UI_P010_SHIM}" )
set( INCLUDE_UI_P010_WRAPS -Wl,--wrap=_ZN19wxLogInterposerTempC2Ev
     -Wl,--wrap=_ZN10wxLogChain11DoLogRecordEmRK8wxStringRK15wxLogRecordInfo )
# The include/plotters header adapter follows every previously qualified object, the
# include/page_info.h, printout.h and logging.h adapter included, so none of its weak template
# copies (wxString, VECTOR2, BOX2, EDA_ANGLE, COLOR4D, std::vector, JSON helpers) is selected ahead
# of an earlier adapter's; the page-info-reference archive it shares with that adapter is linked
# after every earlier archive. It compiles the pinned plotter headers with the plotter class names
# renamed (see the adapter), and plotter_png.h needs the Cairo headers, already required by the
# kiplatform Unix ui reference.
set( PLOTTERS_P001_SHIM "${ORACLE_OVERLAY}/shims/include_plotters_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${PLOTTERS_P001_SHIM}" )
pkg_check_modules( ORACLE_CAIRO REQUIRED cairo )
# The system include directory stays implicit: naming it with -I would hide libstdc++'s
# #include_next targets.
set( PLOTTERS_P001_CAIRO_INCLUDE_DIRS ${ORACLE_CAIRO_INCLUDE_DIRS} )
list( FILTER PLOTTERS_P001_CAIRO_INCLUDE_DIRS EXCLUDE REGEX "^/usr(/local)?/include/?$" )
set_source_files_properties( "${PLOTTERS_P001_SHIM}" PROPERTIES INCLUDE_DIRECTORIES
                             "${PLOTTERS_P001_CAIRO_INCLUDE_DIRS}" )
# The common/gal application ui adapter follows every previously qualified object, the
# include/plotters header adapter included, so none of its weak template copies (wxString, the
# shared_ptr control blocks, JSON helpers) is selected ahead of an earlier adapter's. It calls
# the genuine pinned common/gal/color4d.cpp of the font-reference archive, which already
# compiles it (no second copy), and scripts the wxColour::FromString that SetFromWxString calls
# through ORACLE_COLOUR_WRAPS.
set( COMMON_GAL_P001_SHIM "${ORACLE_OVERLAY}/shims/common_gal_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${COMMON_GAL_P001_SHIM}" )
# The same adapter calls the unit's other sources. GAL_DISPLAY_OPTIONS is the genuine
# gal_display_options.cpp of gal-display-options-reference (no second copy). The new
# common-gal-reference archive, linked after every earlier archive, compiles the genuine pinned
# common/gal/bitmap_texture.cpp and, with the wxgtk application ui adapter (whose recording unit
# compiles the pinned ui.cpp and so defines KIPLATFORM::UI::IsStockCursorOk), the genuine
# common/gal/cursors.cpp with reference/common_gal_pgm_deferred.cpp, the fail-closed Pgm() that
# is GetCursor's deferral boundary. ORACLE_COMMON_GAL_WRAPS scripts the wxImage::Scale that
# FitImageToTexture calls and the wxCursor( const wxImage& ) of CURSOR_STORE's constructor (no
# display); unarmed calls reach wxWidgets.
set( COMMON_GAL_REFERENCE_SOURCES "${KICAD_REFERENCE_SOURCE}/common/gal/bitmap_texture.cpp" )
if( ORACLE_WAYLAND_CLIENT_FOUND )
    list( APPEND COMMON_GAL_REFERENCE_SOURCES "${KICAD_REFERENCE_SOURCE}/common/gal/cursors.cpp"
          "${ORACLE_OVERLAY}/reference/common_gal_pgm_deferred.cpp" )
    set_source_files_properties( "${COMMON_GAL_P001_SHIM}" PROPERTIES COMPILE_DEFINITIONS
                                 ORACLE_COMMON_GAL_CURSORS )
    # The program's single Pgm() is then common_gal_pgm_deferred.cpp's; library-manager-reference
    # omits its own unreachable one (see reference/library_manager_unreachable.cpp).
    set_source_files_properties( "${ORACLE_OVERLAY}/reference/library_manager_unreachable.cpp"
                                 PROPERTIES COMPILE_DEFINITIONS ORACLE_COMMON_GAL_PGM )
endif()
add_library( common-gal-reference STATIC ${COMMON_GAL_REFERENCE_SOURCES} )
target_include_directories( common-gal-reference PUBLIC "${CMAKE_BINARY_DIR}"
    "${KICAD_REFERENCE_SOURCE}/resources/bitmaps_png" "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/include" )
target_compile_options( common-gal-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( common-gal-reference PUBLIC kimath core nlohmann_json )
set( ORACLE_COMMON_GAL_WRAPS -Wl,--wrap=_ZNK7wxImage5ScaleEii20wxImageResizeQuality
     -Wl,--wrap=_ZN8wxCursorC1ERK7wxImage )
# The shape_line_chain.cpp p002 source adapter follows every previously qualified object, the
# common/gal application ui adapter included, so none of its weak template copies (VECTOR2, SEG,
# BOX2, SHAPE_ARC, SHAPE_LINE_CHAIN, SHAPE_POLY_SET, std::sort, JSON helpers) is selected ahead of
# an earlier adapter's. It compiles no reference source: shape_line_chain.cpp is in the kimath
# archive.
set( SHAPE_LINE_CHAIN_P002_SHIM "${ORACLE_OVERLAY}/shims/kimath_src_shape_line_chain_p002.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${SHAPE_LINE_CHAIN_P002_SHIM}" )
# The include/preview_items header adapter follows every previously qualified object, the
# shape_line_chain.cpp p002 source adapter included, so none of its weak template copies (wxString,
# std::unique_ptr, JSON helpers) is selected ahead of an earlier adapter's. It compiles no
# reference source and links no archive of its own: the header bodies it runs are inline.
set( PREVIEW_ITEMS_P001_SHIM "${ORACLE_OVERLAY}/shims/preview_items_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${PREVIEW_ITEMS_P001_SHIM}" )
# The include/properties property.h and variant header adapter follows every previously qualified
# object, the include/preview_items header adapter included, so none of its weak template copies
# (wxString, wxAny value types, std::function, JSON helpers) is selected ahead of an earlier
# adapter's. Its variant data classes are the genuine pinned color4d_variant.cpp and
# eda_angle_variant.cpp of the properties-reference archive, and wxPGChoices is wx's propgrid.
set( PROPERTIES_P001_SHIM "${ORACLE_OVERLAY}/shims/properties_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${PROPERTIES_P001_SHIM}" )
# The libs/core/utf8.cpp adapter follows every previously qualified object, the include/properties
# property.h and variant header adapter included, so none of its weak template copies (wxString,
# std::optional, JSON helpers) is selected ahead of an earlier adapter's. It calls the genuine
# pinned libs/core/utf8.cpp of the core archive kimath links, which already compiles it (no second
# copy).
set( CORE_UTF8_P001_SHIM "${ORACLE_OVERLAY}/shims/core_utf8_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${CORE_UTF8_P001_SHIM}" )
# The include/richio.h, stroke_params.h, stroke_params_parser.h and template_fieldnames.h adapter
# follows every previously qualified object, the libs/core/utf8.cpp adapter included, so none of its
# weak template copies (wxString, std::vector, std::unique_ptr, the shared_ptr control blocks, JSON
# helpers) is selected ahead of an earlier adapter's. Its out-of-line bodies are the genuine
# richio.cpp, dsnlexer.cpp and exceptions.cpp of calculator-reader-reference and color4d.cpp of
# font-reference (no second copy). STROKE_PARAMS_PARSER's base is the generated
# stroke_params_lexer.h, written here by the pinned generator with the arguments
# common/CMakeLists.txt's make_lexer_export passes; the adapter includes the generated
# stroke_params_keywords.cpp, and audit.py regenerates and compares both byte for byte.
set( INCLUDE_THIN_P004_SHIM "${ORACLE_OVERLAY}/shims/include_thin_p004.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${INCLUDE_THIN_P004_SHIM}" )
set( STROKE_PARAMS_GENERATED "${CMAKE_BINARY_DIR}/stroke-params-generated" )
file( MAKE_DIRECTORY "${STROKE_PARAMS_GENERATED}" )
execute_process( COMMAND "${CMAKE_COMMAND}"
    -Denum=STROKEPARAMS_T
    "-DinputFile=${KICAD_REFERENCE_SOURCE}/common/stroke_params.keywords"
    -DoutHeaderFile=stroke_params_lexer.h
    -DoutCppFile=stroke_params_keywords.cpp
    -DexportMacro=KICOMMON_API
    -DexportMacroInclude=kicommon.h
    -P "${KICAD_REFERENCE_SOURCE}/cmake/BuildSteps/TokenList2DsnLexer.cmake"
    WORKING_DIRECTORY "${STROKE_PARAMS_GENERATED}" COMMAND_ERROR_IS_FATAL ANY )
set_source_files_properties( "${INCLUDE_THIN_P004_SHIM}" PROPERTIES INCLUDE_DIRECTORIES
                             "${STROKE_PARAMS_GENERATED}" )
# The include/api header adapter follows every previously qualified object, the include/richio.h,
# stroke_params.h, stroke_params_parser.h and template_fieldnames.h adapter included, so none of its
# weak template copies (std::string, std::shared_ptr control blocks, JSON helpers) is selected ahead
# of an earlier adapter's; its serializable-reference archive is linked after every earlier archive.
set( INCLUDE_API_P001_SHIM "${ORACLE_OVERLAY}/shims/include_api_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${INCLUDE_API_P001_SHIM}" )
# The include.application.pure.p003 header adapter (frame_type.h, gr_basic.h, hashtables.h,
# hotkeys_basic.h, id.h, increment.h, item_realignment.h, json_common.h, ki_any.h and their
# siblings) follows every previously qualified object, the include/api header adapter included, so
# none of its weak template copies (wxString, std::optional, std::vector, JSON helpers) is selected
# ahead of an earlier adapter's; its json-schema-validator-reference archive is linked after every
# earlier archive. reference/include_pure_p003_defaults.cpp compiles gr_basic.h and hotkeys_basic.h
# with the declarations that carry default arguments renamed and defines only the renamed recording
# functions (no gr_basic.cpp or hotkeys_basic.cpp symbol);
# reference/include_pure_p003_char_traits.cpp compiles import_export.h with COMPILING_DLL and
# json_common.h with its libc++ branch selected.
set( INCLUDE_PURE_P003_SHIM "${ORACLE_OVERLAY}/shims/include_pure_p003.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${INCLUDE_PURE_P003_SHIM}" )
set( INCLUDE_PURE_P003_PROBES "${ORACLE_OVERLAY}/reference/include_pure_p003_defaults.cpp"
     "${ORACLE_OVERLAY}/reference/include_pure_p003_char_traits.cpp" )
set_source_files_properties( "${INCLUDE_PURE_P003_SHIM}" PROPERTIES INCLUDE_DIRECTORIES
                             "${KICAD_REFERENCE_SOURCE}/thirdparty/json_schema_validator" )
# The include/libraries library_manager.h adapter follows every previously qualified object, the
# include.application.pure.p003 header adapter included, so none of its weak template copies
# (wxString, std::optional, std::map, JSON helpers) is selected ahead of an earlier adapter's; its
# library-manager-reference archive is linked after every earlier archive.
set( LIBRARY_MANAGER_P001_SHIM "${ORACLE_OVERLAY}/shims/library_manager_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${LIBRARY_MANAGER_P001_SHIM}" )
set_source_files_properties( "${LIBRARY_MANAGER_P001_SHIM}" PROPERTIES INCLUDE_DIRECTORIES
                             "${KICAD_REFERENCE_SOURCE}/thirdparty/expected/include" )
# The include.application.pure.p001 header adapter (3d_enums.h, array_axis.h, array_options.h,
# base_set.h, base_units.h, board_design_settings_defaults.h, config_map.h and their siblings)
# follows every previously qualified object, the include/libraries library_manager.h adapter
# included, so none of its weak template copies (wxString, std::optional, std::vector, VECTOR2,
# EDA_ANGLE, dynamic_bitset, JSON helpers) is selected ahead of an earlier adapter's; its
# array-options-reference archive is linked after every earlier archive.
# reference/include_pure_p001_defaults.cpp compiles build_version.h, clipboard.h and common.h with
# the declarations that carry default arguments renamed and defines only the renamed recording
# functions; reference/include_pure_p001_formatter.cpp compiles column_formatter.h with REPORTER and
# COLUMN_FORMATTER renamed and defines only the renamed REPORTER's Report( const KI_ERROR& ) (no
# genuine symbol of common/build_version.cpp, clipboard.cpp, common.cpp, column_formatter.cpp or
# reporter.cpp).
set( INCLUDE_PURE_P001_SHIM "${ORACLE_OVERLAY}/shims/include_pure_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${INCLUDE_PURE_P001_SHIM}" )
set( INCLUDE_PURE_P001_PROBES "${ORACLE_OVERLAY}/reference/include_pure_p001_defaults.cpp"
     "${ORACLE_OVERLAY}/reference/include_pure_p001_formatter.cpp" )
# The include/settings application header adapter (unit include.settings.application.ui.p001)
# follows every previously qualified object, the include.application.pure.p001 header adapter
# included, so none of its weak template copies (wxString, nlohmann::json, COLOR4D, the std
# containers) is selected ahead of an earlier adapter's. It compiles the pinned settings headers
# with the settings class names renamed (see the adapter) and links no reference archive: every
# out-of-line member it reaches is a renamed stand-in. cvpcb_settings.h includes pcbnew's
# pcbnew_settings.h, whose closure needs glm and common/io/idf; the adapter alone searches
# shims/include_settings_p001_include for its documented stand-in.
set( INCLUDE_SETTINGS_P001_SHIM "${ORACLE_OVERLAY}/shims/include_settings_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${INCLUDE_SETTINGS_P001_SHIM}" )
set_source_files_properties( "${INCLUDE_SETTINGS_P001_SHIM}" PROPERTIES INCLUDE_DIRECTORIES
                             "${ORACLE_OVERLAY}/shims/include_settings_p001_include" )
# The include/ pure header adapter of unit include.application.pure.p005 follows every previously
# qualified object, the include/settings application header adapter included, so none of its weak
# template copies (wxString, std::any, std::unordered_map, VECTOR2, JSON helpers) is selected ahead
# of an earlier adapter's. Its genuine ORIGIN_TRANSFORMS is common/origin_transforms.cpp of
# properties-reference, which already compiles it (no second copy).
# reference/include_pure_p005_probe.cpp compiles notifications_manager.h, paths.h and project_pcb.h
# with their class names renamed and defines only the renamed classes' recording bodies
# (common/notifications_manager.cpp, paths.cpp and pcbnew/project_pcb.cpp are not linked), and
# pcb_display_options.h over the three board_project_settings.h enumerations it uses, which are
# extracted here byte for byte from the pinned header (the header's other includes, glm and
# common/io/idf, are outside the reference environment).
set( INCLUDE_PURE_P005_SHIM "${ORACLE_OVERLAY}/shims/include_pure_p005.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${INCLUDE_PURE_P005_SHIM}" )
set( INCLUDE_PURE_P005_PROBE "${ORACLE_OVERLAY}/reference/include_pure_p005_probe.cpp" )
file( READ "${KICAD_REFERENCE_SOURCE}/include/project/board_project_settings.h"
      INCLUDE_PURE_P005_BOARD_SETTINGS )
set( INCLUDE_PURE_P005_BOARD_ENUMS
     "// Generated at configure time: three definitions copied from the pinned\n// include/project/board_project_settings.h.\n#pragma once\n" )
foreach( enum HIGH_CONTRAST_MODE ZONE_DISPLAY_MODE NET_COLOR_MODE )
    # The definition ends with ';', so count the heads (a list) and take the text separately.
    string( REGEX MATCHALL "enum class ${enum}[^A-Za-z0-9_]" INCLUDE_PURE_P005_HEADS
            "${INCLUDE_PURE_P005_BOARD_SETTINGS}" )
    list( LENGTH INCLUDE_PURE_P005_HEADS INCLUDE_PURE_P005_MATCHES )
    string( REGEX MATCH "enum class ${enum}[^{;]*{[^}]*};" INCLUDE_PURE_P005_MATCH
            "${INCLUDE_PURE_P005_BOARD_SETTINGS}" )
    if( NOT INCLUDE_PURE_P005_MATCHES EQUAL 1 OR NOT INCLUDE_PURE_P005_MATCH )
        message( FATAL_ERROR "board_project_settings.h must define enum class ${enum} once" )
    endif()
    string( APPEND INCLUDE_PURE_P005_BOARD_ENUMS "\n${INCLUDE_PURE_P005_MATCH}\n" )
endforeach()
set( INCLUDE_PURE_P005_GENERATED "${CMAKE_BINARY_DIR}/include_pure_p005" )
file( MAKE_DIRECTORY "${INCLUDE_PURE_P005_GENERATED}" )
file( WRITE "${INCLUDE_PURE_P005_GENERATED}/board_enums.h.new" "${INCLUDE_PURE_P005_BOARD_ENUMS}" )
file( COPY_FILE "${INCLUDE_PURE_P005_GENERATED}/board_enums.h.new"
      "${INCLUDE_PURE_P005_GENERATED}/include_pure_p005_board_enums.h" ONLY_IF_DIFFERENT )
set_source_files_properties( "${INCLUDE_PURE_P005_PROBE}" PROPERTIES INCLUDE_DIRECTORIES
                             "${INCLUDE_PURE_P005_GENERATED}" )
# The shape_file_io.cpp source adapter follows every previously qualified object, the include/ pure
# header adapter of unit include.application.pure.p005 included, so none of its weak template copies
# (VECTOR2, SHAPE_LINE_CHAIN, SHAPE_ARC, SHAPE_CIRCLE, std::filesystem helpers, JSON helpers) is
# selected ahead of an earlier adapter's. It compiles no reference source: shape_file_io.cpp is in
# the kimath archive.
set( SHAPE_FILE_IO_P001_SHIM "${ORACLE_OVERLAY}/shims/shape_file_io_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${SHAPE_FILE_IO_P001_SHIM}" )
# The IDF header adapter follows shape_file_io_p001.cpp in both executables. Its
# fixture constructors come from these unchanged pinned sources, compiled exactly once.
set( IO_IDF_P001_SHIM "${ORACLE_OVERLAY}/shims/io_idf_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${IO_IDF_P001_SHIM}" )
set_source_files_properties( "${IO_IDF_P001_SHIM}" PROPERTIES INCLUDE_DIRECTORIES
                             "${KICAD_REFERENCE_SOURCE}/common" )
add_library( io-idf-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/io/idf/idf_common.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/io/idf/idf_helpers.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/io/idf/idf_outlines.cpp" )
target_include_directories( io-idf-reference PRIVATE "${KICAD_REFERENCE_SOURCE}/common"
                           "${KICAD_REFERENCE_SOURCE}/libs/kimath/include" )
target_link_libraries( io-idf-reference PUBLIC nlohmann_json font-reference )
target_compile_options( io-idf-reference PRIVATE -ffunction-sections -fdata-sections )
# The shape_line_chain.cpp p001 source adapter follows every previously qualified object, the
# IDF header adapter included, so none of its weak template
# copies (VECTOR2, SEG, BOX2, SHAPE_ARC, SHAPE_LINE_CHAIN, SHAPE_POLY_SET, Clipper2's Point64,
# std::sort, JSON helpers) is selected ahead of an earlier adapter's. It compiles no reference
# source: shape_line_chain.cpp is in the kimath archive.
set( SHAPE_LINE_CHAIN_P001_SHIM "${ORACLE_OVERLAY}/shims/kimath_src_shape_line_chain_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${SHAPE_LINE_CHAIN_P001_SHIM}" "${COMMON_IO_P001_SHIM}" )
# Preserve the accepted tool adapter before newly integrated adapters in both
# executables. Its foreign GUI interfaces and renamed boundaries stay TU-local.
set( TOOL_FRAMEWORK_P005_SHIM "${ORACLE_OVERLAY}/shims/tool_framework_p005.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${TOOL_FRAMEWORK_P005_SHIM}" )
set_source_files_properties( "${TOOL_FRAMEWORK_P005_SHIM}" PROPERTIES INCLUDE_DIRECTORIES
    "${ORACLE_OVERLAY}/shims/tool_framework_include" )
# p006 is last in both executables, preserving all earlier weak-header and archive selection.
set( SHAPE_BASIC_P006_SHIM "${ORACLE_OVERLAY}/shims/kimath_include_geometry_p006.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${SHAPE_BASIC_P006_SHIM}" )
# Clipper2's undefined-behaviour replay: the adapter's request evaluation compiled against the pinned,
# unmodified clipper.engine.cpp, clipper.offset.cpp and clipper.rectclip.cpp (renamed
# namespace) with UBSan in trap mode and _GLIBCXX_ASSERTIONS, run only in a forked child. It
# does not replace the genuine archive's code, which produces every reply.
add_library( clipper2-include-p002-guard STATIC
    "${ORACLE_OVERLAY}/reference/clipper2_include_p002_guard.cpp" )
target_include_directories( clipper2-include-p002-guard PRIVATE "${ORACLE_OVERLAY}"
    "${ORACLE_OVERLAY}/reference" "${KICAD_REFERENCE_SOURCE}/thirdparty/clipper2/Clipper2Lib/src" )
target_link_libraries( clipper2-include-p002-guard PRIVATE clipper2 nlohmann_json )
target_compile_options( clipper2-include-p002-guard PRIVATE -fsanitize=undefined
    -fsanitize=float-cast-overflow -fno-sanitize=vptr ${RECTCLIP_TRAP} -D_GLIBCXX_ASSERTIONS )
# Keep the accepted property and CSV/I/O adapters before the new unit in both drivers.
set( PROPERTIES_SOURCE_P002_SHIM "${ORACLE_OVERLAY}/shims/properties_source_p002.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${PROPERTIES_SOURCE_P002_SHIM}" )
# Keep the accepted CSV/I/O adapter before the newly integrated adapter.
set( COMMON_IO_P001_SHIM "${ORACLE_OVERLAY}/shims/common_io_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${COMMON_IO_P001_SHIM}" )
set_source_files_properties( "${COMMON_IO_P001_SHIM}" PROPERTIES INCLUDE_DIRECTORIES
                             "${KICAD_REFERENCE_SOURCE}/common" )
set( COMMON_IO_WRAPPED_SYMBOLS
    _ZN18wxFFileInputStreamC1ERK8wxStringS2_ _ZN18wxFFileInputStreamD1Ev
    _ZNK18wxFFileInputStream4IsOkEv _ZNK13wxInputStream3EofEv
    _ZNK18wxFFileInputStream9GetLengthEv _ZN13wxInputStream5SeekIEl10wxSeekMode
    _ZN13wxInputStream4ReadEPvm _ZN13wxInputStream7ReadAllEPvm
    _ZN17wxTextInputStream8ReadLineEv _ZN8wxString4TrimEb )
foreach( symbol IN LISTS COMMON_IO_WRAPPED_SYMBOLS )
    list( APPEND COMMON_IO_WRAPS "-Wl,--wrap=${symbol}" )
endforeach()
add_library( common-io-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/io/csv.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/io/io_utils.cpp" )
target_include_directories( common-io-reference PRIVATE "${KICAD_REFERENCE_SOURCE}/thirdparty/rapidcsv"
                           "${KICAD_REFERENCE_SOURCE}/libs/kimath/include" )

# The pure preview adapter is last in both executables; its sole new reference closure is
# linked after every accepted archive. Native source bodies supply real vtables/constructors,
# without duplicated references, patched headers or replacement source definitions.
set( PREVIEW_ITEMS_PURE_P001_SHIM "${ORACLE_OVERLAY}/shims/preview_items_pure_p001.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${PREVIEW_ITEMS_PURE_P001_SHIM}" )
add_library( preview-items-pure-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/preview_items/arc_geom_manager.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/preview_items/bezier_geom_manager.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/preview_items/ellipse_geom_manager.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/preview_items/polygon_geom_manager.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/preview_items/simple_overlay_item.cpp" )
# The accepted properties archive owns the one genuine KIID compilation for both closures.
target_compile_options( preview-items-pure-reference PRIVATE -ffunction-sections -fdata-sections )
target_include_directories( preview-items-pure-reference PRIVATE
    "${KICAD_REFERENCE_SOURCE}/thirdparty/dynamic_bitset" )
target_link_libraries( preview-items-pure-reference PUBLIC properties-reference kimath nlohmann_json )
# Source-local inline definition, copied verbatim from the verified pin. Its
# private namespace cannot alter weak selection in any accepted adapter.
execute_process(COMMAND "${Python3_EXECUTABLE}"
    "${ORACLE_OVERLAY}/geometry_utils_outcode.py"
    "${KICAD_REFERENCE_SOURCE}/libs/kimath/src/geometry/geometry_utils.cpp"
    "${CMAKE_BINARY_DIR}/geometry-utils-outcode.inc"
    COMMAND_ERROR_IS_FATAL ANY)
execute_process(COMMAND "${Python3_EXECUTABLE}"
    "${ORACLE_OVERLAY}/geometry_utils_collision_guard.py"
    "${KICAD_REFERENCE_SOURCE}/libs/kimath/src/geometry/shape_collisions.cpp"
    "${CMAKE_BINARY_DIR}/geometry-utils-collision-guard.inc"
    COMMAND_ERROR_IS_FATAL ANY)
set(GEOMETRY_UTILS_SHIM "${ORACLE_OVERLAY}/shims/geometry_utils_source.cpp")
list(REMOVE_ITEM ORACLE_SHIMS "${GEOMETRY_UTILS_SHIM}")
add_library(geometry-utils-source-adapter STATIC "${GEOMETRY_UTILS_SHIM}")
target_include_directories(geometry-utils-source-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}")
target_link_libraries(geometry-utils-source-adapter PUBLIC kimath nlohmann_json)

add_library( geometry-pure-p002-adapter STATIC "${GEOMETRY_PURE_P002_SHIM}" )
target_include_directories( geometry-pure-p002-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( geometry-pure-p002-adapter PUBLIC kimath nlohmann_json )
# Keep every accepted direct object and archive ahead of the new source adapter.
# The renamed, guarded inclusion of the unchanged source is preflight-only; genuine replies
# still come from DIRECTION_45 in the one kimath source compilation.
set( DIRECTION45_GUARD "${ORACLE_OVERLAY}/reference/direction45_guard.cpp" )
add_library( direction45-source-adapter STATIC "${DIRECTION45_SOURCE_SHIM}" "${DIRECTION45_GUARD}" )
target_include_directories( direction45-source-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}"
    "${KICAD_REFERENCE_SOURCE}/libs/kimath/src" )
target_link_libraries( direction45-source-adapter PUBLIC kimath nlohmann_json )
set_source_files_properties( "${DIRECTION45_GUARD}" PROPERTIES COMPILE_OPTIONS
    "-fsanitize=undefined;-fsanitize=float-cast-overflow;-fno-sanitize=vptr;${RECTCLIP_TRAP}" )
add_library( pads-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/io/pads/pads_attribute_mapper.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/io/pads/pads_unit_converter.cpp" )
target_include_directories( pads-reference PUBLIC "${KICAD_REFERENCE_SOURCE}/common" )
add_library( fab-model-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/pcbnew/exporters/fab_model/fab_drill.cpp" )
target_include_directories( fab-model-reference PUBLIC "${KICAD_REFERENCE_SOURCE}/common"
    "${KICAD_REFERENCE_SOURCE}/pcbnew/exporters"
    "${KICAD_REFERENCE_SOURCE}/libs/kimath/include" )
add_library( identity-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/diff_merge/identity_reconciler.cpp" )
target_include_directories( identity-reference PRIVATE "${KICAD_REFERENCE_SOURCE}/libs/kimath/include" )
target_link_libraries( identity-reference PUBLIC kimath nlohmann_json )

add_library( pdf-unicode-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/plotters/pdf_unicode.cpp" )
target_include_directories( pdf-unicode-reference PRIVATE "${KICAD_REFERENCE_SOURCE}/include" )
target_link_libraries( pdf-unicode-reference PUBLIC fmt )
add_library( track-width-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/track_width_calculations.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/ui_events.cpp" )
target_include_directories( track-width-reference PRIVATE "${KICAD_REFERENCE_SOURCE}/include" )
target_link_libraries( track-width-reference PUBLIC ${wxWidgets_LIBRARIES} )
add_library( toolbar-registry-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/common/tool/ui/toolbar_context_menu_registry.cpp" )
target_include_directories( toolbar-registry-reference PRIVATE "${KICAD_REFERENCE_SOURCE}/include" )
add_library( bom-settings-reference STATIC "${KICAD_REFERENCE_SOURCE}/common/settings/bom_settings.cpp" )
target_include_directories( bom-settings-reference PRIVATE "${KICAD_REFERENCE_SOURCE}/include" )
target_link_libraries( bom-settings-reference PUBLIC kimath nlohmann_json fmt )
# Keep new weak template instantiations after all accepted adapters and archives.
set( BOARD_EDGES_SHIM "${ORACLE_OVERLAY}/shims/board_edges.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${BOARD_EDGES_SHIM}" )
add_library( board-edges-reference STATIC "${BOARD_EDGES_SHIM}"
    "${KICAD_REFERENCE_SOURCE}/pcbnew/zone_manager/board_edges_bounding_item.cpp" )
target_include_directories( board-edges-reference PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}"
    "${KICAD_REFERENCE_SOURCE}/pcbnew/zone_manager" )
target_link_libraries( board-edges-reference PUBLIC view-reference kimath nlohmann_json )

list( REMOVE_ITEM ORACLE_SHIMS "${ORACLE_OVERLAY}/shims/idf_common_source.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${ORACLE_OVERLAY}/shims/cadstar_parts_source.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${ORACLE_OVERLAY}/shims/text_eval_foundation.cpp" )
list( REMOVE_ITEM ORACLE_SHIMS "${ORACLE_OVERLAY}/shims/ray_box3d.cpp" )
add_executable( kicad-oracle main.cpp protocol.cpp registry.cpp ${ORACLE_SHIMS}
                reference/geometry_unreachable_config.cpp "${KIPLATFORM_POLICY_SHIM}"
                "${KIPLATFORM_POLICY_SOURCE}" "${CLIPPER2_ENGINE_P002_SHIM}"
                "${WX_STL_COMPAT_SHIM}" "${SEXPR_SHIM}" "${SHAPE_HEADERS_P003_SHIM}"
                "${CLIPPER2_INCLUDE_P002_SHIM}" "${TRIGO_SOURCE_P001_SHIM}"
                "${KIPLATFORM_INCLUDE_P001_SHIM}" "${KIPLATFORM_INCLUDE_P001_PROBE}"
                "${FONT_P001_SHIM}" "${TRIGO_HEADER_P001_SHIM}" "${GEOMETRY_P001_SHIM}"
                "${LINE_SOURCE_P001_SHIM}"
                "${SHAPE_LINE_CHAIN_P004_SHIM}"
                "${TRANSFORM_TRS_P001_SHIM}"
                "${GRID_GEOMETRY_P001_SHIM}"
                "${HALF_LINE_SOURCE_P001_SHIM}"
                "${SHAPE_ARC_SOURCE_P001_SHIM}"
                "${BEZIER_CURVES_P001_SHIM}"
                "${KIPLATFORM_UNIX_UI_P001_SHIM}"
                ${KIPLATFORM_WXGTK_P001_SOURCES}
                "${SNAP_HEADERS_P001_SHIM}"
                "${KIPLATFORM_PRINTING_P001_SHIM}"
                "${KIPLATFORM_PRINTING_P001_PROBE}"
                "${KIPLATFORM_POLICY_HEADER_P001_SHIM}"
                "${KIPLATFORM_POLICY_HEADER_P001_PROBE}"
                "${COLOR4D_P001_SHIM}"
                "${IO_P001_SHIM}"
                "${VIEW_HEADERS_P001_SHIM}"
                "${COMMON_PURE_P001_SHIM}" ${COMMON_PURE_P001_REFERENCE}
                ${KINNG_SOURCES}
                "${SHAPE_POLY_SET_P005_SHIM}"
                "${KIPLATFORM_OS_COMMON_UI_P001_SHIM}"
                "${VIEW_P001_SHIM}"
                "${PROPERTIES_P002_SHIM}"
                ${KIPLATFORM_WXGTK_UI_P001_SOURCES}
                "${LIBRARY_TABLE_P001_SHIM}"
                "${GAL_PURE_P001_SHIM}" "${GAL_PURE_P001_PROBE}"
                "${CORE_UI_HEADERS_P001_SHIM}"
                "${INCLUDE_UI_P010_SHIM}"
                "${PLOTTERS_P001_SHIM}"
                "${COMMON_GAL_P001_SHIM}"
                "${SHAPE_LINE_CHAIN_P002_SHIM}"
                "${PREVIEW_ITEMS_P001_SHIM}"
                "${PROPERTIES_P001_SHIM}"
                "${CORE_UTF8_P001_SHIM}"
                "${INCLUDE_THIN_P004_SHIM}"
                "${INCLUDE_API_P001_SHIM}"
                # After the include/api header adapter (INCLUDE_API_P001_SHIM).
                "${INCLUDE_PURE_P003_SHIM}" ${INCLUDE_PURE_P003_PROBES}
                "${LIBRARY_MANAGER_P001_SHIM}"
                # After the include/libraries library_manager.h adapter (LIBRARY_MANAGER_P001_SHIM).
                "${INCLUDE_PURE_P001_SHIM}" ${INCLUDE_PURE_P001_PROBES}
                "${INCLUDE_SETTINGS_P001_SHIM}"
                # After the include/settings application header adapter (INCLUDE_SETTINGS_P001_SHIM).
                "${INCLUDE_PURE_P005_SHIM}" "${INCLUDE_PURE_P005_PROBE}"
                "${SHAPE_FILE_IO_P001_SHIM}"
                # After the shape_file_io.cpp adapter (SHAPE_FILE_IO_P001_SHIM).
                "${IO_IDF_P001_SHIM}"
                # After the accepted IDF header adapter (IO_IDF_P001_SHIM).
                "${SHAPE_LINE_CHAIN_P001_SHIM}"
                "${ORACLE_OVERLAY}/reference/tool_framework_calls.cpp"
                "${TOOL_FRAMEWORK_P005_SHIM}"
                "${PROPERTIES_SOURCE_P002_SHIM}"

                "${COMMON_IO_P001_SHIM}"

                "${SHAPE_BASIC_P006_SHIM}"

                "${PREVIEW_ITEMS_PURE_P001_SHIM}" )
target_include_directories( kicad-oracle PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}"
                            "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/include" )
target_link_libraries( kicad-oracle PRIVATE kimath nlohmann_json iec60664-reference resistor-reference
                       calculator-reader-reference clipper2-rectclip-replay
                       kiplatform-unix-reference sexpr-parser-adapter sexpr-reference clipper2-include-p002-guard
                       font-reference kiplatform-unix-ui-reference io-base-reference
                       view-reference properties-reference library-table-reference
                       gal-display-options-reference page-info-reference
                       # The common/gal adapter's archive follows every accepted archive.
                       common-gal-reference
                       serializable-reference
                       json-schema-validator-reference
                       # After json-schema-validator-reference: the p003 second ki::any module.
                       "${INCLUDE_PURE_P003_ANY_MODULE}"
                       library-manager-reference
                       # After library-manager-reference: the include.application.pure.p001 archive.
                       array-options-reference
                       io-idf-reference common-io-reference pads-reference pdf-unicode-reference fab-model-reference identity-reference
                       # Linked whole, after every other archive.
                       "${EDA_ITEM_REFERENCE_WHOLE}"
                       preview-items-pure-reference convex-hull-adapter geometry-pure-p002-adapter direction45-source-adapter geometry-utils-source-adapter vector-utils-adapter bezier-manager-adapter vertex-set-source-adapter report-severity-reference oval-source-adapter teardrop-parameters-reference router-sizes-reference track-width-adapter toolbar-registry-adapter bom-settings-adapter
                       board-edges-reference common-io-bucket-adapter font-dividers-reference easyedapro-reference u3d-reference router-primitives-reference materials-palettes-reference string-utilities-adapter numeric-evaluator-reference )
add_dependencies( kicad-oracle include-pure-p003-any-module-reference )
target_link_options( kicad-oracle PRIVATE ${COMMON_IO_WRAPS} )
if( ORACLE_WAYLAND_CLIENT_FOUND )
    target_link_libraries( kicad-oracle PRIVATE PkgConfig::ORACLE_WAYLAND_CLIENT )
endif()
# shims/core_p001.cpp scripts the clock that the reference GetRunningMicroSecs reads,
# and shims/core_include_p001.cpp the std::chrono::system_clock::now() that the
# profile.h timers read (libstdc++'s high_resolution_clock), and
# shims/core_app_include_p001.cpp the std::chrono::steady_clock::now() that THROTTLE
# reads. --wrap redirects only
# static objects' references (unarmed calls forward to the real functions); shared
# libraries keep the system clocks.
set( ORACLE_CLOCK_WRAPS -Wl,--wrap=clock_gettime
     -Wl,--wrap=_ZNSt6chrono3_V212system_clock3nowEv
     -Wl,--wrap=_ZNSt6chrono3_V212steady_clock3nowEv )
# shims/common_pure_p001.cpp scripts the setlocale replies the pinned locale_io.cpp reads;
# only static objects' references are redirected, and unarmed calls reach the C library.
set( ORACLE_LOCALE_WRAPS -Wl,--wrap=setlocale )
# shims/common_gal_p001.cpp scripts the wxColour::FromString that the pinned color4d.cpp's
# SetFromWxString calls directly; only static objects' references are redirected, and unarmed
# calls reach wxWidgets.
set( ORACLE_COLOUR_WRAPS -Wl,--wrap=_ZN8wxColour10FromStringERK8wxString )
target_link_options( kicad-oracle PRIVATE -Wl,--gc-sections ${ORACLE_CLOCK_WRAPS}
                     ${KIPLATFORM_UNIX_UI_WRAPS} ${ORACLE_LOCALE_WRAPS}
                     ${INCLUDE_UI_P010_WRAPS} ${ORACLE_COLOUR_WRAPS} ${ORACLE_COMMON_GAL_WRAPS} -Wl,--wrap=_Znwm )

# The property registry baseline (port/findings/properties-baseline-harness.md). kicad-oracle keeps
# KiCad's genuine static initialisers, so the include/properties adapter observes the registry
# relative to the initialised state. Two small executables, never registered in kicad-oracle and
# built with it so build.sh and ctest always have them, keep the rest of that evidence:
#
# - oracle-properties-bootstrap: PROPERTY_MANAGER's private constructor, observed absolutely, each
#   request in a forked child of a parent that never constructed the manager. It compiles only the
#   driver, registry.cpp (with ORACLE_SUBSET_REGISTRY, which registers only the bootstrap adapter)
#   and properties_baseline/, and links only the properties foundation: properties-reference and
#   what that archive needs, never an EDA_ITEM-derived source.
# - oracle-properties-probe: the include/properties adapters (the same files kicad-oracle compiles)
#   with a probe class registered at static initialisation, the pinned eda_item.cpp as in
#   kicad-oracle, and a harness-only lookup and leak control unit; test_properties_baseline.py
#   requires its replies to equal kicad-oracle's.
add_executable( oracle-properties-bootstrap main.cpp protocol.cpp registry.cpp
                properties_baseline/properties_p002_bootstrap.cpp
                properties_baseline/instance_guard.cpp )
target_compile_definitions( oracle-properties-bootstrap PRIVATE ORACLE_SUBSET_REGISTRY )
target_include_directories( oracle-properties-bootstrap PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( oracle-properties-bootstrap PRIVATE nlohmann_json properties-reference )
target_link_options( oracle-properties-bootstrap PRIVATE -Wl,--gc-sections )
add_dependencies( kicad-oracle oracle-properties-bootstrap )
add_executable( oracle-properties-probe main.cpp protocol.cpp registry.cpp "${PROPERTIES_P002_SHIM}"
                "${PROPERTIES_P001_SHIM}" properties_baseline/properties_baseline_probe.cpp )
target_compile_definitions( oracle-properties-probe PRIVATE ORACLE_SUBSET_REGISTRY )
target_include_directories( oracle-properties-probe PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_link_libraries( oracle-properties-probe PRIVATE kimath nlohmann_json properties-reference
                       font-reference "${EDA_ITEM_REFERENCE_WHOLE}" )
target_link_options( oracle-properties-probe PRIVATE -Wl,--gc-sections )
add_dependencies( kicad-oracle oracle-properties-probe )

# Audit every build, including direct cmake --build calls and warm cache builds.
add_custom_target( oracle-audit
    BYPRODUCTS "${CMAKE_BINARY_DIR}/oracle_provenance.h"
               "${CMAKE_BINARY_DIR}/oracle-provenance.json"
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/audit.py"
            --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}"
            --overlay "${ORACLE_OVERLAY}"
    VERBATIM )
foreach( target core clipper2 kimath fmt iec60664-reference resistor-reference
         calculator-reader-reference clipper2-rectclip-replay
         kiplatform-unix-reference sexpr-reference clipper2-include-p002-guard font-reference
         kiplatform-unix-ui-reference io-base-reference view-reference properties-reference
         library-table-reference gal-display-options-reference page-info-reference
         common-gal-reference serializable-reference json-schema-validator-reference
         include-pure-p003-any-module include-pure-p003-any-module-reference
         library-manager-reference array-options-reference
                       eda-item-reference io-idf-reference common-io-reference pads-reference pdf-unicode-reference kicad-oracle fab-model-reference identity-reference track-width-reference toolbar-registry-reference bom-settings-reference board-edges-reference common-io-bucket-reference
         oracle-properties-bootstrap oracle-properties-probe )
    add_dependencies( ${target} oracle-audit )
endforeach()

enable_testing()
add_test( NAME oracle-preview-items-pure-source-audit
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/check_preview_items_pure.py"
        --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" )
set_tests_properties( oracle-preview-items-pure-source-audit PROPERTIES TIMEOUT 120 )
add_test( NAME oracle-protocol
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_protocol.py"
            "$<TARGET_FILE:kicad-oracle>" )
add_test( NAME oracle-build-guards
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_guards.py" )
add_test( NAME oracle-iec60664-build-guards
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_iec60664_guards.py" )
add_executable( oracle-dispatch-test EXCLUDE_FROM_ALL test_dispatch.cpp protocol.cpp registry.cpp
                ${ORACLE_SHIMS} reference/geometry_unreachable_config.cpp
                "${KIPLATFORM_POLICY_SHIM}" "${KIPLATFORM_POLICY_SOURCE}"
                "${CLIPPER2_ENGINE_P002_SHIM}" "${WX_STL_COMPAT_SHIM}" "${SEXPR_SHIM}"
                "${SHAPE_HEADERS_P003_SHIM}"
                "${CLIPPER2_INCLUDE_P002_SHIM}" "${TRIGO_SOURCE_P001_SHIM}"
                "${KIPLATFORM_INCLUDE_P001_SHIM}" "${KIPLATFORM_INCLUDE_P001_PROBE}"
                "${FONT_P001_SHIM}" "${TRIGO_HEADER_P001_SHIM}" "${GEOMETRY_P001_SHIM}"
                "${LINE_SOURCE_P001_SHIM}"
                "${SHAPE_LINE_CHAIN_P004_SHIM}"
                "${TRANSFORM_TRS_P001_SHIM}"
                "${GRID_GEOMETRY_P001_SHIM}"
                "${HALF_LINE_SOURCE_P001_SHIM}"
                "${SHAPE_ARC_SOURCE_P001_SHIM}"
                "${BEZIER_CURVES_P001_SHIM}"
                "${KIPLATFORM_UNIX_UI_P001_SHIM}"
                ${KIPLATFORM_WXGTK_P001_SOURCES}
                "${SNAP_HEADERS_P001_SHIM}"
                "${KIPLATFORM_PRINTING_P001_SHIM}"
                "${KIPLATFORM_PRINTING_P001_PROBE}"
                "${KIPLATFORM_POLICY_HEADER_P001_SHIM}"
                "${KIPLATFORM_POLICY_HEADER_P001_PROBE}"
                "${COLOR4D_P001_SHIM}"
                "${IO_P001_SHIM}"
                "${VIEW_HEADERS_P001_SHIM}"
                "${COMMON_PURE_P001_SHIM}" ${COMMON_PURE_P001_REFERENCE}
                ${KINNG_SOURCES}
                "${SHAPE_POLY_SET_P005_SHIM}"
                "${KIPLATFORM_OS_COMMON_UI_P001_SHIM}"
                "${VIEW_P001_SHIM}"
                "${PROPERTIES_P002_SHIM}"
                ${KIPLATFORM_WXGTK_UI_P001_SOURCES}
                "${LIBRARY_TABLE_P001_SHIM}"
                "${GAL_PURE_P001_SHIM}" "${GAL_PURE_P001_PROBE}"
                "${CORE_UI_HEADERS_P001_SHIM}"
                "${INCLUDE_UI_P010_SHIM}"
                "${PLOTTERS_P001_SHIM}"
                "${COMMON_GAL_P001_SHIM}"
                "${SHAPE_LINE_CHAIN_P002_SHIM}"
                "${PREVIEW_ITEMS_P001_SHIM}"
                "${PROPERTIES_P001_SHIM}"
                "${CORE_UTF8_P001_SHIM}"
                "${INCLUDE_THIN_P004_SHIM}"
                "${INCLUDE_API_P001_SHIM}"
                # After the include/api header adapter (INCLUDE_API_P001_SHIM).
                "${INCLUDE_PURE_P003_SHIM}" ${INCLUDE_PURE_P003_PROBES}
                "${LIBRARY_MANAGER_P001_SHIM}"
                # After the include/libraries library_manager.h adapter (LIBRARY_MANAGER_P001_SHIM).
                "${INCLUDE_PURE_P001_SHIM}" ${INCLUDE_PURE_P001_PROBES}
                "${INCLUDE_SETTINGS_P001_SHIM}"
                # After the include/settings application header adapter (INCLUDE_SETTINGS_P001_SHIM).
                "${INCLUDE_PURE_P005_SHIM}" "${INCLUDE_PURE_P005_PROBE}"
                "${SHAPE_FILE_IO_P001_SHIM}"
                # After the shape_file_io.cpp adapter (SHAPE_FILE_IO_P001_SHIM).
                "${IO_IDF_P001_SHIM}"
                # After the accepted IDF header adapter (IO_IDF_P001_SHIM).
                "${SHAPE_LINE_CHAIN_P001_SHIM}"
                "${ORACLE_OVERLAY}/reference/tool_framework_calls.cpp"
                "${TOOL_FRAMEWORK_P005_SHIM}"
                "${PROPERTIES_SOURCE_P002_SHIM}"

                "${COMMON_IO_P001_SHIM}"

                "${SHAPE_BASIC_P006_SHIM}"

                "${PREVIEW_ITEMS_PURE_P001_SHIM}" )
target_include_directories( oracle-dispatch-test PRIVATE "${ORACLE_OVERLAY}"
                            "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/include" )
target_link_libraries( oracle-dispatch-test PRIVATE kimath nlohmann_json iec60664-reference
                       resistor-reference calculator-reader-reference clipper2-rectclip-replay
                       kiplatform-unix-reference sexpr-parser-adapter sexpr-reference clipper2-include-p002-guard
                       font-reference kiplatform-unix-ui-reference io-base-reference
                       view-reference properties-reference library-table-reference
                       gal-display-options-reference page-info-reference
                       # The common/gal adapter's archive follows every accepted archive.
                       common-gal-reference
                       serializable-reference
                       json-schema-validator-reference
                       # After json-schema-validator-reference: the p003 second ki::any module.
                       "${INCLUDE_PURE_P003_ANY_MODULE}"
                       library-manager-reference
                       # After library-manager-reference: the include.application.pure.p001 archive.
                       array-options-reference
                       io-idf-reference common-io-reference pads-reference pdf-unicode-reference fab-model-reference identity-reference
                       # Linked whole, after every other archive.
                       "${EDA_ITEM_REFERENCE_WHOLE}"
                       preview-items-pure-reference convex-hull-adapter geometry-pure-p002-adapter direction45-source-adapter geometry-utils-source-adapter vector-utils-adapter bezier-manager-adapter vertex-set-source-adapter report-severity-reference oval-source-adapter teardrop-parameters-reference router-sizes-reference track-width-adapter toolbar-registry-adapter bom-settings-adapter
                       board-edges-reference common-io-bucket-adapter font-dividers-reference easyedapro-reference u3d-reference router-primitives-reference materials-palettes-reference string-utilities-adapter numeric-evaluator-reference )
add_dependencies( oracle-dispatch-test include-pure-p003-any-module-reference )
target_link_options( oracle-dispatch-test PRIVATE ${COMMON_IO_WRAPS} )
if( ORACLE_WAYLAND_CLIENT_FOUND )
    target_link_libraries( oracle-dispatch-test PRIVATE PkgConfig::ORACLE_WAYLAND_CLIENT )
endif()
target_link_options( oracle-dispatch-test PRIVATE -Wl,--gc-sections ${ORACLE_CLOCK_WRAPS}
                     ${KIPLATFORM_UNIX_UI_WRAPS} ${ORACLE_LOCALE_WRAPS}
                     ${INCLUDE_UI_P010_WRAPS} ${ORACLE_COLOUR_WRAPS} ${ORACLE_COMMON_GAL_WRAPS} -Wl,--wrap=_Znwm )
add_dependencies( oracle-dispatch-test oracle-audit )
add_test( NAME oracle-dispatch COMMAND oracle-dispatch-test )
add_test( NAME oracle-tool-framework-instantiations
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_tool_framework_instantiations.py"
            --source "${KICAD_REFERENCE_SOURCE}" --build "${CMAKE_BINARY_DIR}"
            --report "${CMAKE_BINARY_DIR}/tool-framework-instantiations.json" )
set_tests_properties( oracle-tool-framework-instantiations PROPERTIES TIMEOUT 120 )
add_test( NAME oracle-tool-framework-child
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_tool_framework_child.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-tool-framework-child PROPERTIES TIMEOUT 45 )
add_test( NAME oracle-md5-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_md5_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-md5-inputs PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-iec60664-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_iec60664_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-iec60664-inputs PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-resistor-inputs
    COMMAND "${Python3_EXECUTABLE}"
            "${ORACLE_OVERLAY}/test_resistor_collector_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
add_test( NAME oracle-resistor-private-keys
    COMMAND "${Python3_EXECUTABLE}"
            "${ORACLE_OVERLAY}/test_resistor_private_keys.py" --byte-identical
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-protocol oracle-build-guards oracle-iec60664-build-guards
                      oracle-dispatch oracle-resistor-inputs oracle-resistor-private-keys
                      PROPERTIES TIMEOUT 60 )
# The property registry baseline: the bootstrap executable's absolute constructor state, and the
# probe's replies against kicad-oracle's (invariance under an extra static registration, and
# request isolation with its leak control).
add_test( NAME oracle-properties-bootstrap
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_properties_bootstrap.py"
            "$<TARGET_FILE:oracle-properties-bootstrap>" )
add_test( NAME oracle-properties-baseline
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_properties_baseline.py"
            --oracle "$<TARGET_FILE:kicad-oracle>" --probe "$<TARGET_FILE:oracle-properties-probe>"
            --expect-eda-item )
set_tests_properties( oracle-properties-bootstrap oracle-properties-baseline PROPERTIES TIMEOUT 120 )

add_test( NAME oracle-vector-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_vector_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-vector-inputs PROPERTIES TIMEOUT 60 )

add_test( NAME oracle-math-util-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_math_util_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-math-util-inputs PROPERTIES TIMEOUT 60 )

add_test( NAME oracle-core-p001-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_core_p001_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-core-p001-inputs PROPERTIES TIMEOUT 120 )

add_test( NAME oracle-core-include-p001-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_core_include_p001_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-core-include-p001-inputs PROPERTIES TIMEOUT 120 )
add_test( NAME oracle-vector2wx-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_vector2wx_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-vector2wx-inputs PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-kiplatform-policy-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_kiplatform_policy_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-kiplatform-policy-inputs PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-kiplatform-unix-p001-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_kiplatform_unix_p001_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-kiplatform-unix-p001-inputs PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-kiplatform-include-p001-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_kiplatform_include_p001_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-kiplatform-include-p001-inputs PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-kiplatform-unix-ui-p001-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_kiplatform_unix_ui_p001_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-kiplatform-unix-ui-p001-inputs PROPERTIES TIMEOUT 120 )
# The unix application ui adapter linked with the oracle's wraps, every wrapped function called
# outside a case: each must reach the real function. The static check requires that test, and
# an unarmed forward in the adapter, for every wrapped symbol.
add_executable( oracle-kiplatform-unix-ui-p001-unarmed EXCLUDE_FROM_ALL
                test_kiplatform_unix_ui_p001_unarmed.cpp "${KIPLATFORM_UNIX_UI_P001_SHIM}" )
target_include_directories( oracle-kiplatform-unix-ui-p001-unarmed PRIVATE "${ORACLE_OVERLAY}"
                            "${KICAD_REFERENCE_SOURCE}/libs/kiplatform/include" )
target_link_libraries( oracle-kiplatform-unix-ui-p001-unarmed PRIVATE kimath nlohmann_json
                       kiplatform-unix-ui-reference )
target_link_options( oracle-kiplatform-unix-ui-p001-unarmed PRIVATE -Wl,--gc-sections
                     ${KIPLATFORM_UNIX_UI_WRAPS} )
add_test( NAME oracle-kiplatform-unix-ui-p001-unarmed
          COMMAND oracle-kiplatform-unix-ui-p001-unarmed )
set_tests_properties( oracle-kiplatform-unix-ui-p001-unarmed PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-kiplatform-unix-ui-p001-forwarding
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_kiplatform_unix_ui_p001_forwarding.py" )
add_test( NAME oracle-kiplatform-os-common-ui-p001-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_kiplatform_os_common_ui_p001_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-kiplatform-os-common-ui-p001-inputs PROPERTIES TIMEOUT 120 )
add_test( NAME oracle-kiplatform-printing-p001-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_kiplatform_printing_p001_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-kiplatform-printing-p001-inputs PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-kiplatform-policy-header-p001-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_kiplatform_policy_header_p001_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-kiplatform-policy-header-p001-inputs PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-wx-stl-compat-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_wx_stl_compat_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-wx-stl-compat-inputs PROPERTIES TIMEOUT 60 )
if( ORACLE_WAYLAND_CLIENT_FOUND )
    add_test( NAME oracle-kiplatform-wxgtk-p001-inputs
        COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_kiplatform_wxgtk_p001_inputs.py"
                "$<TARGET_FILE:kicad-oracle>" )
    set_tests_properties( oracle-kiplatform-wxgtk-p001-inputs PROPERTIES TIMEOUT 60 )
endif()
if( KINNG_SOURCES )
    add_test( NAME oracle-kinng-inputs
        COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_kinng_inputs.py"
                "$<TARGET_FILE:kicad-oracle>" )
    set_tests_properties( oracle-kinng-inputs PROPERTIES TIMEOUT 120 )
    # The C++ side of a recorded coverage gap of libs.kinng.include.application.pure.p001:
    # SetCallback takes its std::function by value, so a copy of a target whose destructor
    # replies is destroyed at the call boundary and its reply overwrites the one before it
    # (test_kinng_setcallback_copy.cpp). Built with kicad-oracle so ctest always runs it; it is
    # no corpus case and has no golden.
    add_executable( oracle-kinng-setcallback-copy test_kinng_setcallback_copy.cpp "${KINNG_RECORDED}" )
    target_include_directories( oracle-kinng-setcallback-copy PRIVATE "${ORACLE_OVERLAY}/reference"
                                "${KICAD_REFERENCE_SOURCE}/libs/kinng/include" )
    target_link_libraries( oracle-kinng-setcallback-copy PRIVATE nlohmann_json ${wxWidgets_LIBRARIES} )
    add_dependencies( kicad-oracle oracle-kinng-setcallback-copy )
    add_test( NAME oracle-kinng-setcallback-copy COMMAND oracle-kinng-setcallback-copy )
    set_tests_properties( oracle-kinng-setcallback-copy PROPERTIES TIMEOUT 60 )
    # The C++ side of a recorded coverage gap of libs.kinng.src.application.ui.p001: a target
    # whose destructor replies, clearing itself, is destroyed inside SetCallback, so the listener
    # sends the reply written after it (test_kinng_destructor_order.cpp). Built with kicad-oracle
    # so ctest always runs it; it is no corpus case and has no golden.
    add_executable( oracle-kinng-destructor-order test_kinng_destructor_order.cpp "${KINNG_RECORDED}" )
    target_include_directories( oracle-kinng-destructor-order PRIVATE "${ORACLE_OVERLAY}/reference"
                                "${KICAD_REFERENCE_SOURCE}/libs/kinng/include" )
    target_link_libraries( oracle-kinng-destructor-order PRIVATE nlohmann_json ${wxWidgets_LIBRARIES} )
    add_dependencies( kicad-oracle oracle-kinng-destructor-order )
    add_test( NAME oracle-kinng-destructor-order COMMAND oracle-kinng-destructor-order )
    set_tests_properties( oracle-kinng-destructor-order PROPERTIES TIMEOUT 60 )
endif()

add_test( NAME oracle-properties-source-audit
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_properties_source_audit.py" )
# A liveness test in its own owned process: never dispatch a nonterminating
# directory+ignore-whitespace request through the corpus oracle.
add_executable( oracle-common-io-liveness test_common_io_liveness.cpp )
target_include_directories( oracle-common-io-liveness PRIVATE "${KICAD_REFERENCE_SOURCE}/common"
    "${KICAD_REFERENCE_SOURCE}/libs/kimath/include" )
target_link_libraries( oracle-common-io-liveness PRIVATE common-io-reference nlohmann_json ${wxWidgets_LIBRARIES} )
add_dependencies( oracle-common-io-liveness oracle-audit )
add_dependencies( kicad-oracle oracle-common-io-liveness )
add_test( NAME oracle-common-io-liveness COMMAND "${Python3_EXECUTABLE}"
    "${ORACLE_OVERLAY}/test_common_io_liveness.py" "$<TARGET_FILE:oracle-common-io-liveness>"
    --report "${CMAKE_BINARY_DIR}/common-io-liveness.json" )
add_test( NAME oracle-shape-basic-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_shape_basic_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-shape-basic-inputs PROPERTIES TIMEOUT 120 )

add_test( NAME oracle-convex-hull-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_convex_hull_closure.py"
            --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-convex-hull-closure PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-geometry-pure-p002-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_geometry_pure_p002_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-geometry-pure-p002-inputs PROPERTIES TIMEOUT 45 )
add_test( NAME oracle-geometry-pure-p002-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_geometry_pure_p002_closure.py"
            --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-geometry-pure-p002-closure PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-direction45-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_direction45_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-direction45-inputs PROPERTIES TIMEOUT 45 )

add_test( NAME oracle-direction45-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_direction45_closure.py"
            --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-direction45-closure PROPERTIES TIMEOUT 60 )

add_test(NAME oracle-geometry-utils-source
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_geometry_utils_source.py"
        "$<TARGET_FILE:kicad-oracle>" --source "${KICAD_REFERENCE_SOURCE}" --build "${CMAKE_BINARY_DIR}")
set_tests_properties(oracle-geometry-utils-source PROPERTIES TIMEOUT 60)

add_test( NAME oracle-vector-utils-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_vector_utils_closure.py"
        --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-vector-utils-closure PROPERTIES TIMEOUT 60 )

add_test( NAME oracle-vector-utils-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_vector_utils_inputs.py" --oracle "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-vector-utils-inputs PROPERTIES TIMEOUT 60 )

add_test( NAME oracle-bezier-manager-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_bezier_manager_closure.py"
        --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-bezier-manager-closure PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-bezier-manager-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_bezier_manager_inputs.py" --oracle "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-bezier-manager-inputs PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-pdf-unicode-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_pdf_unicode_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-pdf-unicode-inputs PROPERTIES TIMEOUT 120 )

add_test( NAME oracle-pdf-unicode-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_pdf_unicode_closure.py"
            --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-pdf-unicode-closure PROPERTIES TIMEOUT 60 )

add_test( NAME oracle-vertex-set-source-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_vertex_set_source_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-vertex-set-source-inputs PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-vertex-set-source-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_vertex_set_source_closure.py"
            --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-vertex-set-source-closure PROPERTIES TIMEOUT 60 )

add_test( NAME oracle-vertex-set-sort-domain
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_vertex_set_sort_domain.py"
            "$<TARGET_FILE:kicad-oracle>" --report "${CMAKE_BINARY_DIR}/vertex-sort-domain.json" )
set_tests_properties( oracle-vertex-set-sort-domain PROPERTIES TIMEOUT 90 )
add_test( NAME oracle-report-severity-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_report_severity_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-report-severity-inputs PROPERTIES TIMEOUT 60 )

add_test( NAME oracle-report-severity-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_report_severity_closure.py"
            --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-report-severity-closure PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-oval-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_oval_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-oval-inputs PROPERTIES TIMEOUT 120 )
add_test( NAME oracle-oval-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_oval_closure.py"
            --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-oval-closure PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-teardrop-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_teardrop_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-teardrop-inputs PROPERTIES TIMEOUT 120 )
add_test( NAME oracle-teardrop-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_teardrop_closure.py"
            --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-teardrop-closure PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-router-sizes-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_router_sizes_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-router-sizes-inputs PROPERTIES TIMEOUT 120 )
add_test( NAME oracle-router-sizes-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_router_sizes_closure.py"
            --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-router-sizes-closure PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-pads-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_pads_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
add_test( NAME oracle-pads-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_pads_closure.py"
        --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
add_test( NAME oracle-fab-model-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_fab_model_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
add_test( NAME oracle-fab-model-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_fab_model_closure.py"
        --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
add_test( NAME oracle-identity-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_identity_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
add_test( NAME oracle-identity-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_identity_closure.py"
        --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
add_test( NAME oracle-track-width-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_track_width_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-track-width-inputs PROPERTIES TIMEOUT 120 )
add_test( NAME oracle-track-width-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_track_width_closure.py"
            --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-track-width-closure PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-toolbar-registry-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_toolbar_registry_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-toolbar-registry-inputs PROPERTIES TIMEOUT 180 )
add_test( NAME oracle-toolbar-registry-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_toolbar_registry_closure.py"
        --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-toolbar-registry-closure PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-bom-settings-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_bom_settings_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-bom-settings-inputs PROPERTIES TIMEOUT 180 )
add_test( NAME oracle-bom-settings-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_bom_settings_closure.py"
        --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-bom-settings-closure PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-board-edges-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_board_edges_inputs.py"
        "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-board-edges-inputs PROPERTIES TIMEOUT 120 )
add_test( NAME oracle-board-edges-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_board_edges_closure.py"
        --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-board-edges-closure PROPERTIES TIMEOUT 60 )

add_test( NAME oracle-common-io-bucket-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_common_io_bucket_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-common-io-bucket-inputs PROPERTIES TIMEOUT 120 )
add_test( NAME oracle-common-io-bucket-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_common_io_bucket_closure.py"
        --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-common-io-bucket-closure PROPERTIES TIMEOUT 60 )

add_test( NAME oracle-font-dividers-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_font_dividers_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-font-dividers-inputs PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-font-dividers-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_font_dividers_closure.py"
            --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-font-dividers-closure PROPERTIES TIMEOUT 60 )

add_test( NAME oracle-easyedapro-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_easyedapro_inputs.py"
            "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-easyedapro-inputs PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-easyedapro-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_easyedapro_closure.py"
            --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-easyedapro-closure PROPERTIES TIMEOUT 60 )

add_test( NAME oracle-u3d-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_u3d_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-u3d-inputs PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-u3d-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_u3d_closure.py"
        --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-u3d-closure PROPERTIES TIMEOUT 60 )

# Native host clock script, unarmed calls forward to genuine wx time.
target_link_options( kicad-oracle PRIVATE -Wl,--wrap=_Z20wxGetLocalTimeMillisv )
target_link_options( oracle-dispatch-test PRIVATE -Wl,--wrap=_Z20wxGetLocalTimeMillisv )

add_test( NAME oracle-router-primitives-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_router_primitives_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-router-primitives-inputs PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-router-primitives-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_router_primitives_closure.py"
        --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-router-primitives-closure PROPERTIES TIMEOUT 60 )
add_test( NAME oracle-router-range-instantiation
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_router_range_instantiation.py"
        --source "${KICAD_REFERENCE_SOURCE}" --compiler "${CMAKE_CXX_COMPILER}" )
set_tests_properties( oracle-router-range-instantiation PROPERTIES TIMEOUT 60 )

add_test( NAME oracle-materials-palettes-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_materials_palettes_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
add_test( NAME oracle-materials-palettes-source-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_materials_palettes_closure.py"
    --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )

add_test( NAME oracle-numeric-evaluator-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_numeric_evaluator_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
add_test( NAME oracle-numeric-evaluator-source-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_numeric_evaluator_closure.py"
    --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )

# A missing project resolver must fail only if its source branch is reached.
foreach( driver kicad-oracle oracle-dispatch-test )
    target_link_options( ${driver} PRIVATE -Wl,--wrap=_Z19ResolveUriByEnvVarsRK8wxStringPK7PROJECT
        -Wl,--wrap=_ZN10wxDateTime8GetTmNowEP2tm )
endforeach()

add_test( NAME oracle-string-utilities-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_string_utilities_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
add_test( NAME oracle-string-utilities-source-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_string_utilities_closure.py"
    --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )

add_test( NAME oracle-sexpr-parser-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_sexpr_parser_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
add_test( NAME oracle-sexpr-parser-source-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_sexpr_parser_closure.py"
    --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )

# The source adapter follows every accepted object/archive. The two owned sources keep
# their existing unique owner; only their __FILE__ diagnostics receive a stable mapping.
set_source_files_properties(
    "${KICAD_REFERENCE_SOURCE}/common/io/idf/idf_common.cpp"
    "${KICAD_REFERENCE_SOURCE}/common/io/idf/idf_helpers.cpp"
    PROPERTIES COMPILE_OPTIONS "-ffile-prefix-map=${KICAD_REFERENCE_SOURCE}/=reference/" )
add_library( idf-common-source-adapter STATIC "${ORACLE_OVERLAY}/shims/idf_common_source.cpp" )
target_include_directories( idf-common-source-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" "${KICAD_REFERENCE_SOURCE}/common" )
target_link_libraries( idf-common-source-adapter PUBLIC io-idf-reference kimath nlohmann_json )
target_link_libraries( kicad-oracle PRIVATE idf-common-source-adapter )
target_link_libraries( oracle-dispatch-test PRIVATE idf-common-source-adapter )

add_test( NAME oracle-idf-common-inputs COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_idf_common_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-idf-common-inputs PROPERTIES TIMEOUT 120 )
add_test( NAME oracle-idf-common-source-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_idf_common_closure.py"
    --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-idf-common-source-closure PROPERTIES TIMEOUT 120 )

# Complete raw CADSTAR source inclusion and its genuine action templates follow every
# accepted object/archive. No second source owner or replacement parser is linked.
add_library( cadstar-parts-source-adapter STATIC "${ORACLE_OVERLAY}/shims/cadstar_parts_source.cpp" )
target_include_directories( cadstar-parts-source-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" "${KICAD_REFERENCE_SOURCE}/common" "${KICAD_REFERENCE_SOURCE}/thirdparty/pegtl" )
target_link_libraries( cadstar-parts-source-adapter PUBLIC kimath nlohmann_json fmt )
target_link_libraries( kicad-oracle PRIVATE cadstar-parts-source-adapter )
target_link_libraries( oracle-dispatch-test PRIVATE cadstar-parts-source-adapter )

add_test( NAME oracle-cadstar-parts-inputs COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_cadstar_parts_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-cadstar-parts-inputs PROPERTIES TIMEOUT 120 )
add_test( NAME oracle-cadstar-parts-source-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_cadstar_parts_closure.py"
    --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-cadstar-parts-source-closure PROPERTIES TIMEOUT 120 )

# The unchanged two source TUs remain unique owners of the genuine box classes.
find_package( glm CONFIG REQUIRED )
add_library( ray-box3d-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/3d-viewer/3d_rendering/raytracing/shapes3D/bbox_3d.cpp"
    "${KICAD_REFERENCE_SOURCE}/3d-viewer/3d_rendering/raytracing/shapes3D/bbox_3d_ray.cpp" )
target_include_directories( ray-box3d-reference PUBLIC "${KICAD_REFERENCE_SOURCE}/3d-viewer" )
target_link_libraries( ray-box3d-reference PUBLIC glm::glm )
add_library( ray-box3d-adapter STATIC "${ORACLE_OVERLAY}/shims/ray_box3d.cpp" )
target_include_directories( ray-box3d-adapter PRIVATE "${ORACLE_OVERLAY}" )
target_link_libraries( ray-box3d-adapter PUBLIC ray-box3d-reference nlohmann_json )
target_link_libraries( kicad-oracle PRIVATE ray-box3d-adapter )
target_link_libraries( oracle-dispatch-test PRIVATE ray-box3d-adapter )

add_test( NAME oracle-ray-box3d-inputs COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_ray_box3d_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-ray-box3d-inputs PROPERTIES TIMEOUT 120 )
add_test( NAME oracle-ray-box3d-source-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_ray_box3d_closure.py"
    --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-ray-box3d-source-closure PROPERTIES TIMEOUT 120 )

# The native callback pointer is supplied by the complete unchanged original TU.
add_library( text-eval-reference STATIC "${KICAD_REFERENCE_SOURCE}/common/text_eval/text_eval_parser.cpp" )
target_include_directories( text-eval-reference PUBLIC "${KICAD_REFERENCE_SOURCE}/common" "${KICAD_REFERENCE_SOURCE}/thirdparty/fast_float/include" "${CMAKE_BINARY_DIR}" )
target_compile_options( text-eval-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( text-eval-reference PUBLIC fmt::fmt kimath )
add_library( text-eval-adapter STATIC "${ORACLE_OVERLAY}/shims/text_eval_foundation.cpp" )
target_include_directories( text-eval-adapter PRIVATE "${ORACLE_OVERLAY}" "${KICAD_REFERENCE_SOURCE}/thirdparty/magic_enum/include/magic_enum" )
target_link_libraries( text-eval-adapter PUBLIC text-eval-reference nlohmann_json )
target_link_libraries( kicad-oracle PRIVATE text-eval-adapter )
target_link_libraries( oracle-dispatch-test PRIVATE text-eval-adapter )

add_test( NAME oracle-text-eval-inputs COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_text_eval_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-text-eval-inputs PROPERTIES TIMEOUT 180 )
add_test( NAME oracle-text-eval-source-closure COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_text_eval_closure.py" --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-text-eval-source-closure PROPERTIES TIMEOUT 180 )

# The complete pinned wrapper includes the exact canonical generated C once.
# Uncalled tokenizer/wrapper bodies are discarded; text-eval-reference remains
# the sole owner of the parser callback TLS object in both final executables.
add_library( text-parser-adapter STATIC "${ORACLE_OVERLAY}/shims/text_parser.cpp" )
target_include_directories( text-parser-adapter PRIVATE
    "${ORACLE_OVERLAY}"
    "${KICAD_REFERENCE_SOURCE}/thirdparty/magic_enum/include/magic_enum" )
target_include_directories( text-parser-adapter BEFORE PRIVATE "${ORACLE_OVERLAY}/reference" )
target_compile_definitions( text-parser-adapter PRIVATE
    KICAD_TEXT_EVAL_WRAPPER_SOURCE="${KICAD_REFERENCE_SOURCE}/common/text_eval/text_eval_wrapper.cpp" )
target_compile_options( text-parser-adapter PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( text-parser-adapter PUBLIC text-eval-reference nlohmann_json )
target_link_libraries( kicad-oracle PRIVATE text-parser-adapter )
target_link_libraries( oracle-dispatch-test PRIVATE text-parser-adapter )

add_test( NAME oracle-text-parser-inputs
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_text_parser_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-text-parser-inputs PROPERTIES TIMEOUT 180 )
add_test( NAME oracle-text-parser-source-closure
    COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_text_parser_closure.py"
    --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-text-parser-source-closure PROPERTIES TIMEOUT 180 )

# The camera adapter includes the complete unchanged source once to expose the
# TU-local normalizer alongside all real class methods and virtual dispatch.
add_library( camera-source-adapter STATIC "${ORACLE_OVERLAY}/shims/camera_source.cpp" )
target_include_directories( camera-source-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_compile_definitions( camera-source-adapter PRIVATE
    KICAD_CAMERA_SOURCE="${KICAD_REFERENCE_SOURCE}/common/gal/3d/camera.cpp" )
target_compile_options( camera-source-adapter PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( camera-source-adapter PUBLIC glm::glm nlohmann_json ${wxWidgets_LIBRARIES} )
# Both final drivers receive this archive once through camera-header-adapter.
add_test( NAME oracle-camera-inputs COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_camera_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-camera-inputs PROPERTIES TIMEOUT 180 )
add_test( NAME oracle-camera-source-closure COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_camera_closure.py" --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-camera-source-closure PROPERTIES TIMEOUT 180 )

# Header inline bodies have their own real compilation; camera.cpp is owned
# solely by camera-source-adapter, shared by both units without an amalgamation.
add_library( camera-header-adapter STATIC "${ORACLE_OVERLAY}/shims/camera_header.cpp" )
target_include_directories( camera-header-adapter PRIVATE "${ORACLE_OVERLAY}" "${CMAKE_BINARY_DIR}" )
target_compile_options( camera-header-adapter PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( camera-header-adapter PUBLIC camera-source-adapter )
target_link_libraries( kicad-oracle PRIVATE camera-header-adapter )
target_link_libraries( oracle-dispatch-test PRIVATE camera-header-adapter )
add_test( NAME oracle-camera-header-inputs COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_camera_header_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-camera-header-inputs PROPERTIES TIMEOUT 180 )
add_test( NAME oracle-camera-header-source-closure COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_camera_header_closure.py" --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-camera-header-source-closure PROPERTIES TIMEOUT 180 )

# Complete genuine color and IMAGE construction sources. Trackball is included
# exactly once in its adapter to expose the two TU-local helpers as well.
add_library( render-values-reference STATIC
    "${KICAD_REFERENCE_SOURCE}/3d-viewer/3d_rendering/color_rgba.cpp"
    "${KICAD_REFERENCE_SOURCE}/3d-viewer/3d_rendering/image.cpp" )
target_include_directories( render-values-reference PUBLIC "${KICAD_REFERENCE_SOURCE}/3d-viewer/3d_rendering" )
target_compile_options( render-values-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( render-values-reference PUBLIC glm::glm ${wxWidgets_LIBRARIES} )
add_library( render-values-adapter STATIC "${ORACLE_OVERLAY}/shims/render_values.cpp" )
target_include_directories( render-values-adapter PRIVATE "${ORACLE_OVERLAY}" )
target_compile_definitions( render-values-adapter PRIVATE
    KICAD_TRACKBALL_SOURCE="${KICAD_REFERENCE_SOURCE}/3d-viewer/3d_rendering/trackball.cpp" )
target_compile_options( render-values-adapter PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( render-values-adapter PUBLIC render-values-reference nlohmann_json )
target_link_libraries( kicad-oracle PRIVATE render-values-adapter )
target_link_libraries( oracle-dispatch-test PRIVATE render-values-adapter )

add_test( NAME oracle-render-values-inputs COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_render_values_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-render-values-inputs PROPERTIES TIMEOUT 180 )
add_test( NAME oracle-render-values-source-closure COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_render_values_closure.py" --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-render-values-source-closure PROPERTIES TIMEOUT 180 )

# Include the genuine constructor source in its own compilation. Other aperture
# parsing/evaluation functions are retained in source and discarded if uncalled.
add_library( gerber-values-reference STATIC "${KICAD_REFERENCE_SOURCE}/gerbview/am_param.cpp" )
target_include_directories( gerber-values-reference PUBLIC "${KICAD_REFERENCE_SOURCE}/gerbview" )
target_compile_options( gerber-values-reference PRIVATE -ffunction-sections -fdata-sections )
target_link_libraries( gerber-values-reference PUBLIC kimath nlohmann_json ${wxWidgets_LIBRARIES} )
add_library( gerber-values-adapter STATIC "${ORACLE_OVERLAY}/shims/gerber_values.cpp" )
target_include_directories( gerber-values-adapter PRIVATE "${ORACLE_OVERLAY}" )
target_link_libraries( gerber-values-adapter PUBLIC gerber-values-reference nlohmann_json )
target_link_libraries( kicad-oracle PRIVATE gerber-values-adapter )
target_link_libraries( oracle-dispatch-test PRIVATE gerber-values-adapter )
add_test( NAME oracle-gerber-values-inputs COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_gerber_values_inputs.py" "$<TARGET_FILE:kicad-oracle>" )
set_tests_properties( oracle-gerber-values-inputs PROPERTIES TIMEOUT 180 )
add_test( NAME oracle-gerber-values-source-closure COMMAND "${Python3_EXECUTABLE}" "${ORACLE_OVERLAY}/test_gerber_values_closure.py" --build "${CMAKE_BINARY_DIR}" --source "${KICAD_REFERENCE_SOURCE}" --overlay "${ORACLE_OVERLAY}" )
set_tests_properties( oracle-gerber-values-source-closure PROPERTIES TIMEOUT 180 )
