// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad common/plotters/pdf_unicode.cpp.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! PDF UTF-16BE hex formatting at pin 4cf939778df04d2b747bb2c4714fc5014a7565c7.
use alloc::{format, string::String};

pub const UNIT: &str = "common.plotters.application.pure.p001";

/// `FormatPdfUtf16Hex(uint32_t)`. BMP surrogate values are emitted unchanged;
/// this source formats code units and does not validate Unicode scalar values.
pub fn format_pdf_utf16_hex(codepoint: u32) -> String {
    // Code points in the BMP are a single UTF-16 code unit.
    if codepoint <= 0xffff {
        return format!("{codepoint:04X}");
    }
    // Above the BMP: a surrogate pair, per Unicode Standard Table 3-5.
    if codepoint <= 0x10ffff {
        let value = codepoint - 0x10000;
        let high = (0xd800 + (value >> 10)) as u16;
        let low = (0xdc00 + (value & 0x3ff)) as u16;
        return format!("{high:04X}{low:04X}");
    }
    // Not a Unicode, give a "?" replacement.
    String::from("003F")
}

#[cfg(test)]
mod tests {
    use super::format_pdf_utf16_hex;
    use alloc::{format, string::String};

    #[test]
    fn every_unicode_scalar_matches_standard_utf16_encoding() {
        for value in 0..=0x10ffff {
            if let Some(character) = char::from_u32(value) {
                let mut buffer = [0; 2];
                let expected: String = character
                    .encode_utf16(&mut buffer)
                    .iter()
                    .map(|unit| format!("{unit:04X}"))
                    .collect();
                assert_eq!(format_pdf_utf16_hex(value), expected);
            }
        }
    }

    #[test]
    fn surrogate_code_units_and_invalid_codepoints_keep_reference_behavior() {
        for value in 0xd800..=0xdfff {
            assert_eq!(format_pdf_utf16_hex(value), format!("{value:04X}"));
        }
        for value in [0x110000, 0x110001, 0x7fffffff, 0x80000000, u32::MAX] {
            assert_eq!(format_pdf_utf16_hex(value), "003F");
        }
        assert_eq!(format_pdf_utf16_hex(0), "0000");
        assert_eq!(format_pdf_utf16_hex(0x10000), "D800DC00");
        assert_eq!(format_pdf_utf16_hex(0x10ffff), "DBFFDFFF");
    }
}
