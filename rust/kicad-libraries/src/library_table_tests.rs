// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

fn text(units: &[i32]) -> WxString {
    WxString::from_units(units).unwrap_or_default()
}

fn deferred(upstream: &'static str) -> LibraryTableError {
    LibraryTableError::Unported {
        upstream,
        unit: LIBRARY_TABLE_CPP_UNIT,
    }
}

#[test]
fn enumerations_hold_every_int() {
    assert_eq!(LibraryTableType::default(), LibraryTableType::UNINITIALIZED);
    assert_eq!(
        LibraryTableScope::default(),
        LibraryTableScope::UNINITIALIZED
    );
    assert_eq!(LibraryTableType::DESIGN_BLOCK.0, 3);
    assert_eq!(LibraryTableScope::BOTH.0, 3);
    assert!(LibraryTableScope(i32::MIN) < LibraryTableScope::UNINITIALIZED);
    assert!(LibraryTableType::FOOTPRINT < LibraryTableType(i32::MAX));
}

#[test]
fn errors_copy_their_texts() -> Result<(), LibraryTableError> {
    let message = text(&[0x61, 0, -1]);
    let one = LibraryError::new(&message)?;
    assert_eq!(one.message, message);
    assert!(one.details.is_empty());
    let two = LibraryError::with_details(&message, &text(&[0x64]))?;
    assert_eq!(two.details.units(), &[0x64]);
    assert_eq!(two.try_clone()?, two);
    let ok = LibraryTableOk::new()?;
    assert_eq!(ok.as_error().message.units(), &TABLE_OK_MESSAGE);
    assert!(ok.into_error().details.is_empty());
    let result: LibraryResult<()> = Err(one);
    assert!(result.is_err());
    Ok(())
}

#[test]
fn row_defaults_accessors_and_default_arguments() -> Result<(), LibraryTableError> {
    let mut row = LibraryTableRow::default();
    assert!(row.nickname().is_empty() && row.uri().is_empty() && row.type_().is_empty());
    assert!(row.options().is_empty() && row.description().is_empty());
    assert!(!row.disabled() && !row.hidden() && !row.is_ok());
    assert!(row.error_description().is_empty());
    assert_eq!(row.scope(), LibraryTableScope::UNINITIALIZED);

    row.set_nickname(&text(&[0x4E]))?;
    row.set_uri(&text(&[0x55]))?;
    row.set_type(&text(&[0x54]))?;
    row.set_options(&text(&[0x4F]))?;
    row.set_description(&text(&[0x44]))?;
    row.set_error_description(&text(&[0x45]))?;
    row.set_scope(LibraryTableScope(-7));
    row.set_disabled_default();
    row.set_hidden_default();
    row.set_ok_default();
    assert_eq!(row.nickname().units(), &[0x4E]);
    assert_eq!(row.uri().units(), &[0x55]);
    assert_eq!(row.type_().units(), &[0x54]);
    assert_eq!(row.options().units(), &[0x4F]);
    assert_eq!(row.description().units(), &[0x44]);
    assert_eq!(row.error_description().units(), &[0x45]);
    assert_eq!(row.scope(), LibraryTableScope(-7));
    assert!(row.disabled() && row.hidden() && row.is_ok());

    let copy = row.try_clone()?;
    row.set_disabled(false);
    row.set_hidden(false);
    row.set_ok(false);
    row.set_nickname(&WxString::new())?;
    assert!(!row.disabled() && !row.hidden() && !row.is_ok() && row.nickname().is_empty());
    assert!(copy.disabled() && copy.hidden() && copy.is_ok());
    assert_eq!(copy.nickname().units(), &[0x4E]);
    Ok(())
}

#[test]
fn row_out_of_line_members_defer() {
    let row = LibraryTableRow::new();
    assert_eq!(
        LibraryTableRow::table_type_name(),
        Err(deferred(TABLE_TYPE_NAME_UPSTREAM))
    );
    assert_eq!(row.equals(&row), Err(deferred(ROW_EQUALS_UPSTREAM)));
    assert_eq!(
        row.get_options_map(),
        Err(deferred(GET_OPTIONS_MAP_UPSTREAM))
    );
}

#[test]
fn table_accessors() -> Result<(), LibraryTableError> {
    let mut table = LibraryTable::initialised(LibraryTableScope::PROJECT);
    assert!(table.path().is_empty());
    assert_eq!(table.scope(), LibraryTableScope::PROJECT);
    assert_eq!(table.type_(), LibraryTableType::UNINITIALIZED);
    assert_eq!(table.version(), None);
    assert!(!table.is_ok() && table.error_description().is_empty() && table.rows().is_empty());

    table.loaded_stamp = Some(text(&[0x30]));
    table.set_path(&text(&[0x2F, 0x74]))?;
    assert_eq!(table.path().units(), &[0x2F, 0x74]);
    assert_eq!(table.loaded_stamp, None);

    table.set_type(LibraryTableType(99));
    table.set_scope(LibraryTableScope::GLOBAL);
    table.set_version(Some(i32::MIN));
    table.set_ok();
    assert_eq!(table.type_(), LibraryTableType(99));
    assert_eq!(table.scope(), LibraryTableScope::GLOBAL);
    assert_eq!(table.version(), Some(i32::MIN));
    assert!(table.is_ok());
    table.set_ok();
    assert!(table.is_ok());
    table.set_version(None);
    assert_eq!(table.version(), None);

    table.rows_mut().push_back(LibraryTableRow::new());
    if let Some(row) = table.rows_mut().get_mut(0) {
        row.set_nickname(&text(&[0x6C, 0x69, 0x62]))?;
    }
    table.rows_mut().push_back(LibraryTableRow::new());
    assert_eq!(table.rows().len(), 2);
    let copy = table.try_clone()?;
    table.rows_mut().clear();
    assert_eq!(copy.rows().len(), 2);
    assert_eq!(
        copy.rows().front().map(|row| row.nickname().units()),
        Some(&[0x6C, 0x69, 0x62][..])
    );
    assert_eq!(copy.path().units(), &[0x2F, 0x74]);
    Ok(())
}

#[test]
fn table_out_of_line_members_defer() {
    let empty = WxString::new();
    let scope = LibraryTableScope::GLOBAL;
    assert_eq!(
        LibraryTable::open(&empty, scope, LibraryTableType::SYMBOL).err(),
        Some(deferred(OPEN_UPSTREAM))
    );
    assert_eq!(
        LibraryTable::open_any_type(&empty, scope).err(),
        Some(deferred(OPEN_UPSTREAM))
    );
    assert_eq!(
        LibraryTable::from_buffer(true, &empty, scope).err(),
        Some(deferred(FROM_BUFFER_UPSTREAM))
    );
    let mut table = LibraryTable::initialised(scope);
    assert_eq!(table.equals(&table), Err(deferred(TABLE_EQUALS_UPSTREAM)));
    assert_eq!(table.make_row().err(), Some(deferred(MAKE_ROW_UPSTREAM)));
    assert_eq!(
        table.insert_row().err(),
        Some(deferred(INSERT_ROW_UPSTREAM))
    );
    assert_eq!(table.disk_changed(), Err(deferred(DISK_CHANGED_UPSTREAM)));
    assert_eq!(table.is_read_only(), Err(deferred(IS_READ_ONLY_UPSTREAM)));
    assert_eq!(
        table.format(Some(OutputFormatterHandle(1))),
        Err(deferred(FORMAT_UPSTREAM))
    );
    assert_eq!(table.has_row(&empty), Err(deferred(HAS_ROW_UPSTREAM)));
    assert_eq!(
        table.has_row_with_uri_default(&empty, ProjectHandle(0)),
        Err(deferred(HAS_ROW_WITH_URI_UPSTREAM))
    );
    assert_eq!(table.row(&empty).err(), Some(deferred(ROW_UPSTREAM)));
    assert_eq!(
        table.row_const(&empty).err(),
        Some(deferred(ROW_CONST_UPSTREAM))
    );
    assert_eq!(table.save_default(), Err(deferred(SAVE_UPSTREAM)));
    assert_eq!(
        LibraryTable::parse_options(b"a=b"),
        Err(deferred(PARSE_OPTIONS_UPSTREAM))
    );
    assert_eq!(
        LibraryTable::format_options(None),
        Err(deferred(FORMAT_OPTIONS_UPSTREAM))
    );
}
