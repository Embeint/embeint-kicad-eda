// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_calculator::*;
use kicad_map_helpers::WxString;
fn text(s: &str) -> Result<WxString> {
    WxString::from_units(&s.chars().map(|c| c as i32).collect::<Vec<_>>()).map_err(|_| Error::Alloc)
}
struct Host {
    calls: Vec<Vec<i32>>,
    values: std::vec::IntoIter<Option<f64>>,
    separator: u8,
}
impl MatchHost for Host {
    fn decimal_separator(&mut self) -> Result<u8> {
        self.calls.push(vec![]);
        Ok(self.separator)
    }
    fn to_double(&mut self, s: &WxString) -> Result<Option<f64>> {
        self.calls.push(s.units().to_vec());
        self.values
            .next()
            .ok_or(Error::Undefined("unexpected host call"))
    }
}
#[test]
fn string_pass_avoids_numeric_services_and_preserves_empty_sentinel() -> Result<()> {
    let list = [text("junk label")?, text("")?, text("1 tail")?];
    let mut host = Host {
        calls: vec![],
        values: vec![None].into_iter(),
        separator: b'.',
    };
    let mut index = -123;
    assert!(find_match(&list, &text("junk")?, &mut index, &mut host)?);
    assert_eq!(index, 0);
    assert!(host.calls.is_empty());
    assert!(!find_match(&[], &text("junk")?, &mut index, &mut host)?);
    assert_eq!(index, 0);
    assert_eq!(host.calls.len(), 2);
    Ok(())
}
#[test]
fn comma_locale_changes_both_numeric_tokens_in_source_order() -> Result<()> {
    let mut host = Host {
        calls: vec![],
        values: vec![Some(1.5), Some(1.5)].into_iter(),
        separator: b',',
    };
    let mut index = 3;
    assert!(find_match(
        &[text("1.500 description")?],
        &text("1,5")?,
        &mut index,
        &mut host
    )?);
    assert_eq!(index, 0);
    assert_eq!(
        host.calls,
        vec![
            vec![],
            text("1,5")?.units().to_vec(),
            text("1,500")?.units().to_vec()
        ]
    );
    Ok(())
}
#[test]
fn failed_outputs_are_checked_only_after_reached_list_conversion() -> Result<()> {
    let mut host = Host {
        calls: vec![],
        values: vec![None, Some(1.0)].into_iter(),
        separator: b'.',
    };
    let mut index = -1;
    assert_eq!(
        find_match(&[text("1 label")?], &text("junk")?, &mut index, &mut host),
        Err(Error::Undefined("indeterminate match value"))
    );
    assert_eq!(index, 0);
    assert_eq!(host.calls.len(), 3);
    let mut host = Host {
        calls: vec![],
        values: vec![Some(1.0), Some(1.0)].into_iter(),
        separator: b'.',
    };
    assert!(find_match(
        &[text("1.00 label")?, text("junk")?],
        &text("1.000")?,
        &mut index,
        &mut host
    )?);
    assert_eq!(host.calls.len(), 3);
    Ok(())
}
