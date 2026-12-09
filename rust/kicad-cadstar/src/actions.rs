// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! The 60 action specializations and classic libstdc++ long extraction. Source
//! assertions are disabled in the audited native Release profile, as in its bodies.
use crate::{model::*, Error};

pub fn string_to_long(input: &[u8]) -> Result<i64, Error> {
    let start = input
        .iter()
        .position(|b| !matches!(b, b' ' | b'\t' | b'\r' | b'\n' | 11 | 12))
        .ok_or(Error::Undefined("uninitialized long extraction"))?;
    let token = input.get(start..).ok_or(Error::InvalidRule)?;
    let negative = token.first() == Some(&b'-');
    let mut index = usize::from(matches!(token.first(), Some(b'+' | b'-')));
    let mut value = 0u64;
    let maximum = if negative {
        1u64 << 63
    } else {
        i64::MAX as u64
    };
    while let Some(b) = token.get(index).filter(|b| b.is_ascii_digit()) {
        value = value
            .saturating_mul(10)
            .saturating_add(u64::from(*b - b'0'))
            .min(maximum);
        index += 1;
    }
    Ok(if negative {
        if value == 1u64 << 63 {
            i64::MIN
        } else {
            -(value as i64)
        }
    } else {
        value as i64
    })
}
fn failure(position: usize, message: Vec<u8>) -> Error {
    let end = message
        .iter()
        .position(|b| *b == 0)
        .unwrap_or(message.len());
    Error::Parse {
        position,
        message: message.get(..end).unwrap_or_default().to_vec(),
    }
}
fn duplicate(position: usize, name: &[u8]) -> Error {
    failure(
        position,
        [b"Duplicate attribute name '".as_slice(), name, b"'"].concat(),
    )
}
pub(crate) fn apply(rule: &str, input: &[u8], position: usize, s: &mut State) -> Result<(), Error> {
    match rule {
        "STR_SEGMENT_EXCLUDING" => s.string.extend_from_slice(input),
        "CURRENT_FORMAT_NUMBER" => s.model.format = Some(string_to_long(input)?),
        "PINNUM" | "HIERARCHY_NODE_INDEX" => s.number = string_to_long(input)?,
        "MAX_PIN_COUNT" => s.part.max_pins = Some(string_to_long(input)?),
        "PIN_IDENTIFIER" => s.pin.identifier = string_to_long(input)?,
        "PIN_LOADING" => s.pin.loading = Some(string_to_long(input)?),
        "EQUIVALENT_PIN" => s.equivalent_pins.push(string_to_long(input)?),
        "PINNAME" => s.string = input.to_vec(),
        "PART_NAME" => s.part.name = std::mem::take(&mut s.string),
        "PART_VERSION" => s.part.version = Some(std::mem::take(&mut s.string)),
        "PART_NUMBER" => s.part.number = Some(std::mem::take(&mut s.string)),
        "PART_DESCRIPTION" => s.part.description = Some(std::mem::take(&mut s.string)),
        "PCB_COMPONENT" => s.part.pcb_component = std::mem::take(&mut s.string),
        "PCB_ALTERNATE" => s.part.pcb_alternate = Some(std::mem::take(&mut s.string)),
        "VALUE" => s.part.value = Some(std::mem::take(&mut s.string)),
        "DEFINITION_NAME" => s.part.definition = Some(std::mem::take(&mut s.string)),
        "STEM" => s.part.stem = std::mem::take(&mut s.string),
        "SYM_ELEMENT_NAME" => s.swap.name = Some(std::mem::take(&mut s.string)),
        "USER_PART_ATTRIBUTE_NAME" | "ATTRIBUTE_NAME" => {
            s.attribute_name = std::mem::take(&mut s.string)
        }
        "PIN_SIGNAL_NAME" => s.signal_name = std::mem::take(&mut s.string),
        "ACCEPTANCE_PART_NAME" => s.part.acceptance_name = Some(std::mem::take(&mut s.string)),
        "ACCEPTANCE_TEXT" => s.part.acceptance_text = Some(std::mem::take(&mut s.string)),
        "SPICE_PART_NAME" => s.part.spice_name = Some(std::mem::take(&mut s.string)),
        "SPICE_MODEL" => s.part.spice_model = Some(std::mem::take(&mut s.string)),
        "SCH_NAME" => s.symbol.name = std::mem::take(&mut s.string),
        "SCH_ALTERNATE" => s.symbol.alternate = Some(std::mem::take(&mut s.string)),
        "HIERARCHY_NODE_ENTRY" => {
            s.model
                .hierarchy
                .entry(s.node_index)
                .or_insert(std::mem::take(&mut s.node));
        }
        "HIERARCHY_CURRENT_NODE" => s.node_index = s.number,
        "HIERARCHY_PARENT_NODE" => s.node.parent = Some(s.number),
        "HIERARCHY_NODE_NAME" => s.node.name = std::mem::take(&mut s.string),
        "HIERARCHY_PART_NAME" => s.node.parts.push(std::mem::take(&mut s.string)),
        "PART_ENTRY" => {
            s.model.parts.push(std::mem::take(&mut s.part));
            s.elements.clear();
        }
        "READONLY" => s.read_only = true,
        "PART_VALUE" | "DFN_LINE" | "NGS_LINE" | "NPV_LINE" | "STM_LINE" | "MXP_LINE"
        | "SPI_LINE" | "PAC_LINE" => {
            if !s.elements.insert(rule.as_bytes().to_vec()) {
                return Err(failure(
                    position,
                    format!("{rule} was already defined for this part!").into_bytes(),
                ));
            }
            if rule == "NGS_LINE" {
                s.part.gate_swapping = false;
            } else if rule == "NPV_LINE" {
                s.part.pins_visible = false;
            }
        }
        "PINNAME_ENTRY" => {
            s.part.pin_names.entry(s.number).or_insert(s.string.clone());
            s.string.clear();
        }
        "PINLABEL_ENTRY" => {
            s.part
                .pin_labels
                .entry(s.number)
                .or_insert(s.string.clone());
            s.string.clear();
        }
        "EQUIVALENT_PINS_GROUP" => s
            .part
            .equivalences
            .push(std::mem::take(&mut s.equivalent_pins)),
        "INTERNAL_SWAP_GATE" | "EXTERNAL_SWAP_GATE" => {
            s.swap.gates.push(std::mem::take(&mut s.equivalent_pins))
        }
        "INTERNAL_SWAP_GROUP" => s.part.internal_swaps.push(std::mem::take(&mut s.swap)),
        "EXTERNAL_SWAP_GROUP" => s.part.external_swaps.push(std::mem::take(&mut s.swap)),
        "USER_PART_ATTRIBUTE" => {
            if s.part.user_attributes.contains_key(&s.attribute_name) {
                return Err(duplicate(position, &s.attribute_name));
            }
            const RESERVED: &[&[u8]] = &[
                b"VALUE", b"PNM", b"PLB", b"EQU", b"SYM", b"INT", b"EXT", b"DFN", b"NGS", b"NPV",
                b"STM", b"MXP", b"SPI", b"PAC",
            ];
            if RESERVED.contains(&s.attribute_name.as_slice()) {
                return Err(failure(position,[b"Invalid use of in-built attribute name '".as_slice(),&s.attribute_name,b"'. Either the attribute was already defined for this part or it has an unexpected syntax."].concat()));
            }
            s.part.user_attributes.insert(
                std::mem::take(&mut s.attribute_name),
                std::mem::take(&mut s.string),
            );
        }
        "SCM_ATTRIBUTE" | "PCB_ATTRIBUTE" | "PART_ATTRIBUTE" | "SCH_PCB_ATTRIBUTE" => {
            let target = match rule {
                "SCM_ATTRIBUTE" => &mut s.part.sch_attributes,
                "PCB_ATTRIBUTE" => &mut s.part.pcb_attributes,
                "PART_ATTRIBUTE" => &mut s.part.part_attributes,
                _ => &mut s.part.sch_pcb_attributes,
            };
            if target.contains_key(&s.attribute_name) {
                return Err(duplicate(position, &s.attribute_name));
            }
            target.insert(
                std::mem::take(&mut s.attribute_name),
                Attribute {
                    read_only: s.read_only,
                    value: std::mem::take(&mut s.string),
                },
            );
            s.read_only = false;
        }
        "SYMBOL_ENTRY" => {
            std::mem::swap(&mut s.symbol.pins, &mut s.pins);
            s.part.symbols.push(std::mem::take(&mut s.symbol));
        }
        "PIN_ENTRY" => s.pins.push(std::mem::take(&mut s.pin)),
        "HIDDEN_PIN_ENTRY" => {
            let signal = std::mem::take(&mut s.signal_name);
            let pins = std::mem::take(&mut s.pins);
            s.part.hidden_pins.entry(signal).or_insert(pins);
        }
        "PIN_POSITION" => s.pin.position = PinPosition(string_to_long(input)? as i32),
        "PIN_TYPE" => {
            s.pin.kind = match input {
                b"U" => PinType::UNCOMMITTED,
                b"I" => PinType::INPUT,
                b"N" => PinType::OUTPUT_NOT_OR,
                b"Y" => PinType::OUTPUT_OR,
                b"Q" => PinType::OUTPUT_NOT_NORM_OR,
                b"P" => PinType::POWER,
                b"G" => PinType::GROUND,
                b"T" => PinType::TRISTATE_BIDIR,
                b"TI" => PinType::TRISTATE_INPUT,
                b"TD" => PinType::TRISTATE_DRIVER,
                _ => {
                    return Err(failure(
                        position,
                        [b"Unexpected pin type '".as_slice(), input, b"'"].concat(),
                    ))
                }
            };
        }
        _ => return Err(Error::InvalidRule),
    }
    Ok(())
}
