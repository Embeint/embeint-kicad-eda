// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad common/widgets/report_severity.cpp.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Source-owned severity formatting. The native parameter is an int mask, not
//! SEVERITY: negative values and unknown high bits remain defined inputs.
use crate::{io_base::Severity, IoError};
use alloc::{string::String, vec::Vec};

pub const UNIT: &str = "common.widgets.application.thin.replacement.p001";
const UPSTREAM: &str = "formatSeverities";

/// The pinned body uses literal wxS strings, without calling translation APIs.
/// String replaces its returned wxString; the canonical enum supplies the bits.
pub fn format_severities(severities: i32) -> Result<String, IoError> {
    let mut items = Vec::new();
    for (flag, label) in [
        (Severity::ERROR, "Errors"),
        (Severity::WARNING, "Warnings"),
        (Severity::EXCLUSION, "Exclusions"),
    ] {
        if severities & i32::from(flag.0) != 0 {
            items
                .try_reserve(1)
                .map_err(|_| IoError::Alloc { upstream: UPSTREAM })?;
            items.push(label);
        }
    }
    let mut result = String::new();
    // At most three labels plus two separators, or the four-byte empty label.
    result
        .try_reserve(28)
        .map_err(|_| IoError::Alloc { upstream: UPSTREAM })?;
    if items.is_empty() {
        result.push_str("None");
        return Ok(result);
    }
    for (i, label) in items.iter().enumerate() {
        result.push_str(label);
        if i < items.len() - 1 {
            result.push_str(", ");
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn output_order_is_independent_of_bit_order() -> Result<(), IoError> {
        assert_eq!(format_severities(0x34)?, "Errors, Warnings, Exclusions");
        assert_eq!(format_severities(0x24)?, "Errors, Exclusions");
        assert_eq!(format_severities(0x14)?, "Warnings, Exclusions");
        Ok(())
    }
    #[test]
    fn ignored_enum_and_high_bits_do_not_narrow_the_int_parameter() -> Result<(), IoError> {
        assert_eq!(format_severities(0xcb)?, "None");
        assert_eq!(format_severities(i32::MIN)?, "None");
        assert_eq!(format_severities(i32::MIN | 0x10)?, "Warnings");
        assert_eq!(format_severities(i32::MAX)?, "Errors, Warnings, Exclusions");
        assert_eq!(format_severities(-1)?, format_severities(0x34)?);
        Ok(())
    }
}
