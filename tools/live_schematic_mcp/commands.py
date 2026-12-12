# SPDX-License-Identifier: GPL-3.0-or-later
"""Every IPC command the schematic and PCB editors register, for the generic execute/batch tools.

Kinds: "read" never changes anything; "edit" changes the design (one undo step each, or part of a
batch's single step); "view" changes only the editor's selection, view or highlighting; "file"
touches files on disk or discards unsaved state; "job" writes an export.  Mirrors the
registerHandler calls in eeschema/api/api_handler_sch.cpp, pcbnew/api/api_handler_pcb.cpp,
pcbnew/api/api_handler_board.cpp and common/api/api_handler_editor.cpp.
"""

from google.protobuf import descriptor_pool, empty_pb2, json_format, symbol_database  # noqa: F401

C = "kiapi.common.commands."
S = "kiapi.schematic.commands."
J = "kiapi.schematic.jobs."
B = "kiapi.board.commands."
BJ = "kiapi.board.jobs."
T = "kiapi.common.types."
# Cross-probe messages, which upstream KiCad keeps in its internal package
I = "kiapi.internal."
EMPTY = "google.protobuf.Empty"

COMMANDS = {
    # Documents and files
    C + "GetOpenDocuments": (C + "GetOpenDocumentsResponse", "read"),
    C + "GetDocumentModifiedState": (C + "GetDocumentModifiedStateResponse", "read"),
    # Revisions and operation outcomes (REVISIONS.md)
    C + "GetDocumentRevision": (C + "DocumentRevisionResponse", "read"),
    C + "GetOperationStatus": (C + "OperationStatusResponse", "read"),
    C + "SaveDocument": (EMPTY, "file"),
    C + "SaveDocumentAs": (EMPTY, "file"),
    C + "SaveCopyOfDocument": (EMPTY, "file"),
    C + "RevertDocument": (EMPTY, "file"),
    C + "SaveDocumentToString": (C + "SavedDocumentResponse", "read"),
    C + "SaveSelectionToString": (C + "SavedSelectionResponse", "read"),
    # Items
    C + "GetItems": (C + "GetItemsResponse", "read"),
    C + "GetItemsById": (C + "GetItemsResponse", "read"),
    C + "HitTest": (C + "HitTestResponse", "read"),
    C + "CreateItems": (C + "CreateItemsResponse", "edit"),
    C + "UpdateItems": (C + "UpdateItemsResponse", "edit"),
    C + "DeleteItems": (C + "DeleteItemsResponse", "edit"),
    S + "PlaceSymbolFromLibrary": (C + "PlaceFromLibraryResponse", "edit"),
    S + "AnnotateSchematic": (S + "AnnotateSchematicResponse", "edit"),
    S + "UpdateSymbolsFromLibrary": (S + "UpdateSymbolsFromLibraryResponse", "edit"),
    S + "AutoplaceFields": (EMPTY, "edit"),
    S + "TransformItems": (S + "TransformItemsResponse", "edit"),
    C + "UndoLastChange": (C + "UndoRedoResponse", "edit"),
    C + "RedoLastChange": (C + "UndoRedoResponse", "edit"),
    # Structure and connectivity
    S + "GetSchematicHierarchy": (S + "SchematicHierarchyResponse", "read"),
    S + "GetSchematicNetlist": (S + "SchematicNetlistResponse", "read"),
    S + "GetSymbolPins": (S + "SymbolPinsResponse", "read"),
    C + "GetPageLayout": (C + "PageLayoutResponse", "read"),
    "kiapi.schematic.tasks.StartErcTask": ("kiapi.common.tasks.StartTaskResponse", "read"),
    "kiapi.schematic.tasks.GetErcTaskResult": ("kiapi.schematic.tasks.ErcTaskResult", "read"),
    "kiapi.common.tasks.GetTaskStatus": ("kiapi.common.tasks.TaskStatusResponse", "read"),
    # Selection and view
    C + "GetSelection": (C + "SelectionResponse", "read"),
    C + "ClearSelection": (EMPTY, "view"),
    C + "AddToSelection": (C + "SelectionResponse", "view"),
    C + "RemoveFromSelection": (C + "SelectionResponse", "view"),
    C + "FocusOnItems": (EMPTY, "view"),
    I + "HighlightNets": (I + "HighlightNetsResponse", "view"),
    I + "SyncSelection": (I + "SyncSelectionResponse", "view"),
    I + "CrossProbeAnnounce": (I + "CrossProbeAnnounceResponse", "view"),
    # Page, title block, variables, net classes
    C + "GetPageSettings": (T + "PageSettings", "read"),
    C + "SetPageSettings": (T + "PageSettings", "edit"),
    C + "GetTitleBlockInfo": (T + "TitleBlockInfo", "read"),
    C + "GetGridSettings": (C + "GridSettings", "read"),
    C + "SetGridSettings": (C + "GridSettings", "view"),
    C + "SetTitleBlockInfo": (EMPTY, "edit"),
    C + "ExpandTextVariables": (C + "ExpandTextVariablesResponse", "read"),
    C + "GetTextVariables": ("kiapi.common.project.TextVariables", "read"),
    C + "SetTextVariables": (EMPTY, "edit"),
    C + "GetNetClasses": (C + "NetClassesResponse", "read"),
    C + "GetNetClassAssignments": (C + "NetClassAssignmentsResponse", "read"),
    C + "SetNetClasses": (EMPTY, "edit"),
    C + "SetNetClassAssignments": (EMPTY, "edit"),
    # Design variants
    C + "GetVariants": (C + "VariantsResponse", "read"),
    C + "GetCurrentVariant": (C + "CurrentVariantResponse", "read"),
    C + "AddVariant": (EMPTY, "edit"),
    C + "DeleteVariant": (EMPTY, "edit"),
    C + "RenameVariant": (EMPTY, "edit"),
    C + "CopyVariant": (EMPTY, "edit"),
    C + "SetVariantDescription": (EMPTY, "edit"),
    C + "SetCurrentVariant": (EMPTY, "edit"),
    # Symbol libraries and the Symbol Editor
    C + "GetLibraryTable": (C + "LibraryTableResponse", "read"),
    C + "AddLibraryTableEntry": (T + "LibraryCommandStatus", "file"),
    C + "UpdateLibraryTableEntry": (T + "LibraryCommandStatus", "file"),
    C + "DeleteLibraryTableEntry": (T + "LibraryCommandStatus", "file"),
    C + "GetLibraryStatuses": (C + "LibraryStatusResponse", "read"),
    C + "ReloadLibrary": (T + "LibraryCommandStatus", "view"),
    C + "GetLibraryItems": (C + "LibraryItemsResponse", "read"),
    C + "GetItemsFromLibrary": (C + "GetItemsResponse", "read"),
    C + "SearchLibraries": (C + "SearchLibrariesResponse", "read"),
    S + "NewLibrarySymbol": (S + "LibrarySymbolResponse", "view"),
    S + "EditLibrarySymbol": (S + "LibrarySymbolResponse", "view"),
    S + "SetLibrarySymbolProperties": (EMPTY, "edit"),
    S + "RenderLibrarySymbol": (S + "RenderLibrarySymbolResponse", "read"),
    # Footprint Editor and embedded files
    S + "OpenFootprintEditor": (EMPTY, "view"),
    B + "NewLibraryFootprint": (B + "LibraryFootprintResponse", "view"),
    B + "EditLibraryFootprint": (B + "LibraryFootprintResponse", "view"),
    B + "SetLibraryFootprintProperties": (EMPTY, "edit"),
    B + "RenderLibraryFootprint": (B + "RenderLibraryFootprintResponse", "read"),
    C + "EmbedFileFromPath": (C + "EmbedFileFromPathResponse", "edit"),
    C + "GetEmbeddedFileList": (C + "EmbeddedFileListResponse", "read"),
    C + "RemoveEmbeddedFile": (EMPTY, "edit"),
    # Exports (from the unsaved model)
    J + "RunSchematicJobExportSvg": (T + "RunJobResponse", "job"),
    J + "RunSchematicJobExportPdf": (T + "RunJobResponse", "job"),
    J + "RunSchematicJobExportDxf": (T + "RunJobResponse", "job"),
    J + "RunSchematicJobExportPs": (T + "RunJobResponse", "job"),
    J + "RunSchematicJobExportPng": (T + "RunJobResponse", "job"),
    J + "RunSchematicJobExportNetlist": (T + "RunJobResponse", "job"),
    J + "RunSchematicJobExportBOM": (T + "RunJobResponse", "job"),
    # Opening documents (project manager mode)
    "kiapi.common.commands.OpenDocument": (C + "OpenDocumentResponse", "file"),
    # PCB editor: board structure, connectivity and rules
    B + "GetBoardStackup": (B + "BoardStackupResponse", "read"),
    B + "UpdateBoardStackup": (B + "BoardStackupResponse", "edit"),
    B + "GetBoardEnabledLayers": (B + "BoardEnabledLayersResponse", "read"),
    B + "SetBoardEnabledLayers": (B + "BoardEnabledLayersResponse", "edit"),
    B + "GetGraphicsDefaults": (B + "GraphicsDefaultsResponse", "read"),
    # Stored board payloads, not the symbol/footprint EmbeddedFileListResponse metadata.
    B + "GetEmbeddedFiles": (T + "EmbeddedFiles", "read"),
    B + "GetBoardOrigin": (T + "Vector2", "read"),
    B + "SetBoardOrigin": (EMPTY, "edit"),
    B + "GetBoardLayerName": (B + "BoardLayerNameResponse", "read"),
    B + "GetBoardLayerByName": (B + "BoardLayerResponse", "read"),
    B + "GetNets": (B + "NetsResponse", "read"),
    B + "GetConnectedItems": (C + "GetItemsResponse", "read"),
    B + "GetItemsByNet": (C + "GetItemsResponse", "read"),
    B + "GetItemsByNetClass": (C + "GetItemsResponse", "read"),
    B + "GetNetClassForNets": (B + "NetClassForNetsResponse", "read"),
    B + "GetBoardDesignRules": (B + "BoardDesignRulesResponse", "read"),
    B + "SetBoardDesignRules": (B + "BoardDesignRulesResponse", "edit"),
    B + "GetCustomDesignRules": (B + "CustomRulesResponse", "read"),
    B + "SetCustomDesignRules": (B + "CustomRulesResponse", "edit"),
    C + "GetBoundingBox": (C + "GetBoundingBoxResponse", "read"),
    B + "GetBoardBoundingBox": (B + "BoardBoundingBoxResponse", "read"),
    B + "GetPadShapeAsPolygon": (B + "PadShapeAsPolygonResponse", "read"),
    B + "CheckPadstackPresenceOnLayers": (B + "PadstackPresenceResponse", "read"),
    # PCB editor: editing
    B + "PlaceFootprintFromLibrary": (C + "PlaceFromLibraryResponse", "edit"),
    B + "FlipItems": (B + "FlipItemsResponse", "edit"),
    B + "TransformBoardItems": (B + "TransformBoardItemsResponse", "edit"),
    B + "RefillZones": (EMPTY, "edit"),
    B + "ImportNetlist": (B + "ImportNetlistResponse", "edit"),
    B + "ImportSpecctraSession": (B + "ImportSpecctraSessionResponse", "edit"),
    B + "SetBoardPlotSettings": (EMPTY, "edit"),
    B + "GetBoardPlotSettings": (B + "BoardPlotSettingsResponse", "read"),
    C + "RunAction": (C + "RunActionResponse", "edit"),
    "kiapi.board.tasks.StartDrcTask": ("kiapi.common.tasks.StartTaskResponse", "read"),
    "kiapi.board.tasks.GetDrcTaskResult": ("kiapi.board.tasks.DrcTaskResult", "read"),
    "kiapi.board.tasks.StartRefillZonesTask": ("kiapi.common.tasks.StartTaskResponse", "edit"),
    # PCB editor: view
    B + "GetVisibleLayers": (B + "BoardLayers", "read"),
    B + "SetVisibleLayers": (EMPTY, "view"),
    B + "GetActiveLayer": (B + "BoardLayerResponse", "read"),
    B + "SetActiveLayer": (EMPTY, "view"),
    B + "GetBoardEditorAppearanceSettings": (B + "BoardEditorAppearanceSettings", "read"),
    B + "SetBoardEditorAppearanceSettings": (EMPTY, "view"),
    B + "InteractiveMoveItems": (EMPTY, "view"),
    # PCB exports (from the unsaved board)
    **{BJ + f"RunBoardJobExport{kind}": (T + "RunJobResponse", "job")
       for kind in ("3D", "Render", "Svg", "Dxf", "Pdf", "Ps", "Png", "Gerbers", "Drill", "Position",
                    "SpecctraDsn", "Gencad", "Ipc2581", "IpcD356", "ODB", "Stats", "Idf")},
}

# Editing commands must explicitly participate in the editor's active commit. Settings,
# arbitrary actions, editor replacement and asynchronous jobs cannot promise rollback.
TRANSACTIONAL_COMMANDS = {
    C + "CreateItems", C + "UpdateItems", C + "DeleteItems",
    S + "PlaceSymbolFromLibrary", S + "AnnotateSchematic", S + "UpdateSymbolsFromLibrary",
    S + "AutoplaceFields", S + "TransformItems", S + "SetLibrarySymbolProperties",
    B + "TransformBoardItems", B + "SetLibraryFootprintProperties",
}

# Project settings edits run in the common handler, not a document editor: they have no document
# revision and refuse expected_revision/operation_id (see REVISIONS.md).
PROJECT_EDITS = {C + "SetNetClasses", C + "SetNetClassAssignments", C + "SetTextVariables"}

# Read/view operations may accompany a transaction, but UI selection and zoom are not undone.
BATCHABLE_KINDS = {"read", "edit", "view"}
NOT_BATCHABLE = {C + "UndoLastChange", C + "RedoLastChange", B + "InteractiveMoveItems",
                 C + "ReloadLibrary", S + "NewLibrarySymbol", S + "EditLibrarySymbol",
                 S + "OpenFootprintEditor", B + "NewLibraryFootprint", B + "EditLibraryFootprint",
                 "kiapi.schematic.tasks.StartErcTask", "kiapi.board.tasks.StartDrcTask",
                 # Older native builds mark even empty PCB commits modified. Qualify
                 # this new read standalone until matching-fork batch tests pass.
                 B + "GetEmbeddedFiles"}


def resolve(name):
    """Accept a full name or a unique short name (e.g. 'TransformItems')."""
    if name in COMMANDS:
        return name
    matches = [full for full in COMMANDS if full.rsplit(".", 1)[-1] == name]
    if len(matches) > 1:
        raise ValueError(f"{name!r} is ambiguous; use one of {matches}")
    if not matches:
        raise ValueError(f"Unknown command {name!r}; use live_schematic_list_commands")
    return matches[0]


def message_class(full_name):
    descriptor = descriptor_pool.Default().FindMessageTypeByName(full_name)
    try:
        from google.protobuf.message_factory import GetMessageClass
    except ImportError:  # protobuf < 4.22
        return symbol_database.Default().GetPrototype(descriptor)
    return GetMessageClass(descriptor)


def build_request(name, payload):
    full = resolve(name)
    request = json_format.ParseDict(payload or {}, message_class(full)())
    response_name, kind = COMMANDS[full]
    return full, request, message_class(response_name), kind


def describe(name):
    full = resolve(name)
    response_name, kind = COMMANDS[full]
    descriptor = descriptor_pool.Default().FindMessageTypeByName(full)
    return {
        "command": full,
        "kind": kind,
        "batchable": kind in BATCHABLE_KINDS and full not in NOT_BATCHABLE
                     and (kind != "edit" or full in TRANSACTIONAL_COMMANDS),
        "returns": response_name,
        "fields": [{"name": f.name, "repeated": f.is_repeated,
                    "type": f.message_type.full_name if f.message_type
                    else ([v.name for v in f.enum_type.values] if f.enum_type else f.type)}
                   for f in descriptor.fields],
    }
