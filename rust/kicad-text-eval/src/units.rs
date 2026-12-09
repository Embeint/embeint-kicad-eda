// SPDX-License-Identifier: GPL-3.0-or-later
pub use kicad_preview_items::coports::EdaUnits;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unit(pub i32);
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitInfo {
    pub unit: Unit,
    pub text: &'static str,
    pub description: &'static str,
    pub to_mm: f64,
}
pub const INVALID: Unit = Unit(14);
pub const TABLE: [UnitInfo; 16] = [
    UnitInfo {
        unit: Unit(0),
        text: "ps/mm",
        description: "Picoseconds per millimeter",
        to_mm: 1.0,
    },
    UnitInfo {
        unit: Unit(1),
        text: "ps/cm",
        description: "Picoseconds per centimeter",
        to_mm: 1.0,
    },
    UnitInfo {
        unit: Unit(2),
        text: "ps/in",
        description: "Picoseconds per inch",
        to_mm: 1.0,
    },
    UnitInfo {
        unit: Unit(3),
        text: "thou",
        description: "Thousandths of an inch",
        to_mm: 25.4 / 1000.0,
    },
    UnitInfo {
        unit: Unit(4),
        text: "deg",
        description: "Degrees",
        to_mm: 1.0,
    },
    UnitInfo {
        unit: Unit(5),
        text: "mm",
        description: "Millimeters",
        to_mm: 1.0,
    },
    UnitInfo {
        unit: Unit(6),
        text: "cm",
        description: "Centimeters",
        to_mm: 10.0,
    },
    UnitInfo {
        unit: Unit(7),
        text: "in",
        description: "Inches",
        to_mm: 25.4,
    },
    UnitInfo {
        unit: Unit(8),
        text: "mil",
        description: "Mils (thousandths of an inch)",
        to_mm: 25.4 / 1000.0,
    },
    UnitInfo {
        unit: Unit(8),
        text: "mils",
        description: "Mils (thousandths of an inch)",
        to_mm: 25.4 / 1000.0,
    },
    UnitInfo {
        unit: Unit(9),
        text: "um",
        description: "Micrometers",
        to_mm: 1.0 / 1000.0,
    },
    UnitInfo {
        unit: Unit(10),
        text: "ps",
        description: "Picoseconds",
        to_mm: 1.0,
    },
    UnitInfo {
        unit: Unit(11),
        text: "fs",
        description: "Femtoseconds",
        to_mm: 1.0,
    },
    UnitInfo {
        unit: Unit(12),
        text: "\"",
        description: "Inches (quote notation)",
        to_mm: 25.4,
    },
    UnitInfo {
        unit: Unit(13),
        text: "°",
        description: "Degrees (symbol)",
        to_mm: 1.0,
    },
    UnitInfo {
        unit: INVALID,
        text: "",
        description: "Invalid/unknown unit",
        to_mm: 1.0,
    },
];
pub fn parse_unit(text: &[u8]) -> Unit {
    TABLE
        .iter()
        .find(|v| v.unit != INVALID && v.text.as_bytes() == text)
        .map_or(INVALID, |v| v.unit)
}
pub fn unit_info(unit: Unit) -> Option<UnitInfo> {
    TABLE.iter().find(|v| v.unit == unit).copied()
}
pub fn unit_string(unit: Unit) -> &'static str {
    unit_info(unit).map_or("", |v| v.text)
}
pub fn all_unit_strings() -> Vec<&'static str> {
    TABLE
        .iter()
        .filter(|v| v.unit != INVALID && !v.text.is_empty())
        .map(|v| v.text)
        .collect()
}
pub fn is_valid_unit(text: &[u8]) -> bool {
    parse_unit(text) != INVALID
}
pub fn conversion_factor(from: Unit, to: Unit) -> f64 {
    if from == to {
        return 1.0;
    }
    let mut from_to_mm = 1.0;
    let mut to_from_mm = 1.0;
    for info in TABLE {
        if info.unit == from {
            from_to_mm = info.to_mm;
        } else if info.unit == to {
            to_from_mm = 1.0 / info.to_mm;
        }
    }
    from_to_mm * to_from_mm
}
pub fn from_eda_units(unit: EdaUnits) -> Unit {
    Unit(match unit.0 {
        0 => 7,
        1 => 5,
        3 => 4,
        5 => 8,
        6 => 9,
        7 => 6,
        8 => 11,
        9 => 10,
        10 => 2,
        11 => 1,
        12 => 0,
        _ => 5,
    })
}
pub fn convert_value(value: f64, from: Unit, to: Unit) -> f64 {
    // The pinned optimized header returns the original operand on its equality branch.
    if from == to {
        return value;
    }
    crate::values::arithmetic_result(
        value,
        conversion_factor(from, to),
        value * conversion_factor(from, to),
    )
}
pub fn convert_to_eda_units(value: f64, text: &[u8], target: EdaUnits) -> f64 {
    let from = parse_unit(text);
    if from == INVALID {
        value
    } else {
        convert_value(value, from, from_eda_units(target))
    }
}
