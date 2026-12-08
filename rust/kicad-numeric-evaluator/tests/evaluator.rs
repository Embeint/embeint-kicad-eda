// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_common::numeric_format::{c_locale_snprintf50, NumericFormatHost, PrintFormat};
use kicad_map_helpers::WxString;
use kicad_numeric_evaluator::*;
struct Host {
    calls: Vec<&'static str>,
}
impl NumericFormatHost for Host {
    type Error = Error;
    fn snprintf50(&mut self, f: PrintFormat, n: f64) -> Result<Vec<u8>> {
        self.calls.push("printf");
        Ok(c_locale_snprintf50(f, n).into_bytes())
    }
}
impl EvalHost for Host {
    fn decimal_separator(&mut self) -> Result<u8> {
        self.calls.push("locale");
        Ok(b'.')
    }
    fn atof(&mut self, s: &[u8]) -> Result<f64> {
        self.calls.push("atof");
        Ok(core::str::from_utf8(s)
            .map_err(|_| Error::Undefined("utf8"))?
            .parse()
            .unwrap_or(0.0))
    }
}
fn text(s: &str) -> Result<WxString> {
    WxString::from_units(&s.chars().map(|c| c as i32).collect::<Vec<_>>()).map_err(|_| Error::Alloc)
}
#[test]
fn constructor_and_evaluation_keep_real_host_call_order() -> Result<()> {
    let mut h = Host { calls: vec![] };
    let mut e = NumericEvaluator::new(EdaUnits::MM, &mut h)?;
    assert_eq!(h.calls, vec!["locale"]);
    e.set_default_units(EdaUnits::MM);
    assert!(e.process(&text("1,25mm")?, &mut h)?);
    assert_eq!(e.result()?.units(), text("1.25")?.units());
    assert_eq!(h.calls, vec!["locale", "atof", "printf"]);
    Ok(())
}
#[test]
fn clear_keeps_variables_and_distinguishes_null_zero_capacity_buffer() -> Result<()> {
    let mut h = Host { calls: vec![] };
    let mut e = NumericEvaluator::new(EdaUnits::MM, &mut h)?;
    e.parse_set_result(1.0, &mut h)?;
    assert!(e.result()?.is_empty());
    assert!(e.process(&text("x=2; x+3")?, &mut h)?);
    assert_eq!(e.result()?.units(), text("5")?.units());
    e.clear();
    assert!(!e.is_valid());
    assert!(e.original_text()?.is_empty());
    assert_eq!(e.get_var(&text("x")?), 2.0);
    assert_eq!(
        e.parse_set_result(2.0, &mut h),
        Err(Error::Undefined("null evaluator output buffer"))
    );
    assert!(e.process(&text("x+4")?, &mut h)?);
    assert_eq!(e.result()?.units(), text("6")?.units());
    Ok(())
}
#[test]
fn indeterminate_division_is_refused_only_at_its_reached_numeric_read() -> Result<()> {
    let mut h = Host { calls: vec![] };
    let mut e = NumericEvaluator::new(EdaUnits::MM, &mut h)?;
    assert!(!e.process(&text("1/0;")?, &mut h)?);
    assert_eq!(e.result()?.units(), text("NaN")?.units());
    assert_eq!(
        e.process(&text("1/0")?, &mut h),
        Err(Error::Undefined("indeterminate parser value"))
    );
    // A fresh evaluator is the defined native recovery boundary after undefined input.
    let mut e = NumericEvaluator::new(EdaUnits::MM, &mut h)?;
    assert!(e.process(&text("2+3")?, &mut h)?);
    assert_eq!(e.result()?.units(), text("5")?.units());
    Ok(())
}
