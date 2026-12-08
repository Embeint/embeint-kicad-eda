// SPDX-License-Identifier: GPL-3.0-or-later
use kicad_common::numeric_format::*;
struct Host {
    calls: Vec<PrintFormat>,
}
impl NumericFormatHost for Host {
    type Error = ();
    fn snprintf50(&mut self, f: PrintFormat, n: f64) -> Result<Vec<u8>, ()> {
        self.calls.push(f);
        Ok(c_locale_snprintf50(f, n).into_bytes())
    }
}
#[test]
fn source_threshold_rounding_and_signed_zero_choose_the_actual_format() -> Result<(), ()> {
    let mut h = Host { calls: vec![] };
    assert_eq!(ui_double_to_string(-0.0, &mut h)?, b"-0");
    assert_eq!(ui_double_to_string(0.0001, &mut h)?, b"0.0001");
    ui_double_to_string(f64::from_bits(0.0001_f64.to_bits() + 1), &mut h)?;
    assert_eq!(ui_double_to_string(-1e-100, &mut h)?, b"-0");
    assert_eq!(
        h.calls,
        vec![
            PrintFormat::General10,
            PrintFormat::Fixed16,
            PrintFormat::General10,
            PrintFormat::Fixed16
        ]
    );
    Ok(())
}
