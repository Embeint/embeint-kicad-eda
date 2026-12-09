// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Canonical parts-library value types. C++ strings retain every byte; maps retain
//! the first insertion and iterate in unsigned-byte lexicographic order.
use std::collections::BTreeMap;
pub type Bytes = Vec<u8>;
pub const CADSTAR_FONT_NAME: &str = "CADSTAR";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PinType(pub i32);
impl PinType {
    pub const UNCOMMITTED: Self = Self(0);
    pub const INPUT: Self = Self(1);
    pub const OUTPUT_OR: Self = Self(2);
    pub const OUTPUT_NOT_OR: Self = Self(3);
    pub const OUTPUT_NOT_NORM_OR: Self = Self(4);
    pub const POWER: Self = Self(5);
    pub const GROUND: Self = Self(6);
    pub const TRISTATE_BIDIR: Self = Self(7);
    pub const TRISTATE_INPUT: Self = Self(8);
    pub const TRISTATE_DRIVER: Self = Self(9);
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PinPosition(pub i32);
impl PinPosition {
    pub const TOP_RIGHT: Self = Self(0);
    pub const TOP_LEFT: Self = Self(1);
    pub const BOTTOM_LEFT: Self = Self(2);
    pub const BOTTOM_RIGHT: Self = Self(3);
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pin {
    pub identifier: i64,
    pub position: PinPosition,
    pub kind: PinType,
    pub loading: Option<i64>,
}
impl Pin {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_values(
        identifier: i64,
        position: PinPosition,
        kind: PinType,
        loading: Option<i64>,
    ) -> Self {
        Self {
            identifier,
            position,
            kind,
            loading,
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Symbol {
    pub name: Bytes,
    pub alternate: Option<Bytes>,
    pub pins: Vec<Pin>,
}
impl Symbol {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_values(name: Bytes, alternate: Option<Bytes>, pins: Vec<Pin>) -> Self {
        Self {
            name,
            alternate,
            pins,
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attribute {
    pub read_only: bool,
    pub value: Bytes,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SwapGroup {
    pub name: Option<Bytes>,
    pub gates: Vec<Vec<i64>>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HierarchyNode {
    pub parent: Option<i64>,
    pub name: Bytes,
    pub parts: Vec<Bytes>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub name: Bytes,
    pub number: Option<Bytes>,
    pub version: Option<Bytes>,
    pub description: Option<Bytes>,
    pub pcb_component: Bytes,
    pub pcb_alternate: Option<Bytes>,
    pub value: Option<Bytes>,
    pub definition: Option<Bytes>,
    pub stem: Bytes,
    pub max_pins: Option<i64>,
    pub spice_name: Option<Bytes>,
    pub spice_model: Option<Bytes>,
    pub acceptance_name: Option<Bytes>,
    pub acceptance_text: Option<Bytes>,
    pub gate_swapping: bool,
    pub pins_visible: bool,
    pub pin_names: BTreeMap<i64, Bytes>,
    pub pin_labels: BTreeMap<i64, Bytes>,
    pub equivalences: Vec<Vec<i64>>,
    pub internal_swaps: Vec<SwapGroup>,
    pub external_swaps: Vec<SwapGroup>,
    pub user_attributes: BTreeMap<Bytes, Bytes>,
    pub sch_attributes: BTreeMap<Bytes, Attribute>,
    pub pcb_attributes: BTreeMap<Bytes, Attribute>,
    pub part_attributes: BTreeMap<Bytes, Attribute>,
    pub sch_pcb_attributes: BTreeMap<Bytes, Attribute>,
    pub symbols: Vec<Symbol>,
    pub hidden_pins: BTreeMap<Bytes, Vec<Pin>>,
}
impl Default for Part {
    fn default() -> Self {
        Self {
            name: Vec::new(),
            number: None,
            version: None,
            description: None,
            pcb_component: Vec::new(),
            pcb_alternate: None,
            value: None,
            definition: None,
            stem: Vec::new(),
            max_pins: None,
            spice_name: None,
            spice_model: None,
            acceptance_name: None,
            acceptance_text: None,
            gate_swapping: true,
            pins_visible: true,
            pin_names: BTreeMap::new(),
            pin_labels: BTreeMap::new(),
            equivalences: Vec::new(),
            internal_swaps: Vec::new(),
            external_swaps: Vec::new(),
            user_attributes: BTreeMap::new(),
            sch_attributes: BTreeMap::new(),
            pcb_attributes: BTreeMap::new(),
            part_attributes: BTreeMap::new(),
            sch_pcb_attributes: BTreeMap::new(),
            symbols: Vec::new(),
            hidden_pins: BTreeMap::new(),
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Model {
    pub format: Option<i64>,
    pub hierarchy: BTreeMap<i64, HierarchyNode>,
    pub parts: Vec<Part>,
}

/// The actual parser action state; successful actions survive input backtracking.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub string: Bytes,
    pub attribute_name: Bytes,
    pub signal_name: Bytes,
    pub number: i64,
    pub node: HierarchyNode,
    pub node_index: i64,
    pub equivalent_pins: Vec<i64>,
    pub elements: std::collections::BTreeSet<Bytes>,
    pub read_only: bool,
    pub swap: SwapGroup,
    pub pin: Pin,
    pub pins: Vec<Pin>,
    pub symbol: Symbol,
    pub part: Part,
    pub model: Model,
}
