// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_pcb::stackup::*;
struct Host {
    translated: Vec<Vec<i32>>,
    compared: usize,
}
impl PaletteHost for Host {
    fn translate(
        &mut self,
        v: &kicad_map_helpers::WxString,
    ) -> Result<kicad_map_helpers::WxString> {
        self.translated.push(v.units().to_vec());
        text("translated")
    }
    fn cmp_no_case(
        &mut self,
        _: &kicad_map_helpers::WxString,
        _: &kicad_map_helpers::WxString,
    ) -> Result<bool> {
        self.compared += 1;
        Ok(self.compared == 3)
    }
}
#[test]
fn finishes_invoke_translation_only_when_requested() -> Result<()> {
    let mut host = Host {
        translated: vec![],
        compared: 0,
    };
    assert_eq!(get_standard_copper_finishes(false, &mut host)?.len(), 14);
    assert!(host.translated.is_empty());
    let names = get_standard_copper_finishes(true, &mut host)?;
    assert_eq!(host.translated.len(), 14);
    assert_eq!(host.translated[0], text("Not specified")?.units());
    assert_eq!(host.translated[13], text("User defined")?.units());
    assert!(names.iter().all(|n| n.units()
        == text("translated")
            .map(|n| n.units().to_vec())
            .unwrap_or_default()));
    Ok(())
}
#[test]
fn normalized_name_stops_on_first_equal_host_call_and_keeps_spelling() -> Result<()> {
    let mut host = Host {
        translated: vec![],
        compared: 0,
    };
    let c = FabLayerColor::new(
        &text("bLuE")?,
        &kicad_kiplatform_wxgtk::host::Colour {
            red: 80,
            green: 1,
            blue: 255,
            alpha: 0,
        },
    )?;
    assert_eq!(
        c.get_color_as_string(&mut host)?.units(),
        text("bLuE")?.units()
    );
    assert_eq!(host.compared, 3);
    assert_eq!(
        c.get_color(BoardStackupItemType::SOLDERMASK)?.a.to_bits(),
        0.83_f64.to_bits()
    );
    assert_eq!(
        c.get_color(BoardStackupItemType::DIELECTRIC)?.a.to_bits(),
        1.0_f64.to_bits()
    );
    Ok(())
}
#[test]
fn row_preserves_borrowed_identity_without_dereferencing_item() {
    let item = 7;
    let row: BoardStackupRowUiItem<'_, i32, ()> =
        BoardStackupRowUiItem::new(Some(&item), i32::MIN, i32::MAX);
    assert!(row.item.is_some_and(|i| core::ptr::eq(i, &item)));
    assert_eq!(row.sub_item, i32::MIN);
    assert_eq!(row.row, i32::MAX);
    assert!(!row.enabled);
    assert!(row.controls.iter().all(Option::is_none));
}

#[test]
fn palette_and_name_references_keep_source_aliases() -> Result<()> {
    let palettes = StackupPalettes::new()?;
    let mask = BoardStackupItemType::SOLDERMASK;
    let silk = BoardStackupItemType::SILKSCREEN;
    assert!(core::ptr::eq(
        palettes.get_standard_colors(mask),
        palettes.get_standard_colors(silk)
    ));
    assert!(core::ptr::eq(
        palettes.get_standard_color_name(mask, 0)?,
        palettes.get_standard_color_name(silk, 0)?
    ));
    assert!(!core::ptr::eq(
        palettes.get_standard_colors(mask),
        palettes.get_standard_colors(BoardStackupItemType::DIELECTRIC)
    ));
    assert!(core::ptr::eq(
        palettes.get_standard_colors(BoardStackupItemType::COPPER),
        palettes.get_standard_colors(BoardStackupItemType::SOLDERPASTE)
    ));
    Ok(())
}
