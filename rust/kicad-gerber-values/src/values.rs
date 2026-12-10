// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 1992-2017 Jean-Pierre Charras <jp.charras at wanadoo.fr>
// Copyright (C) 2010 SoftPLC Corporation, Dick Hollenbeck <dick@softplc.com>
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! GerbView's aperture value types, drill defaults and diff result construction.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable
)]
use kicad_math::shape_poly_set::ShapePolySet;
pub const UNIT: &str = "gerbview.application.pure.p001";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UndefinedEnum;

/// C++ has no fixed underlying type. Its defined value range is 0..=15,
/// including unnamed values; do not broaden it to all i32 or restrict it to 0..9.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParmType(i32);
impl TryFrom<i32> for ParmType {
    type Error = UndefinedEnum;
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if (0..=15).contains(&value) {
            Ok(Self(value))
        } else {
            Err(UndefinedEnum)
        }
    }
}
impl ParmType {
    pub const NOP: Self = Self(0);
    pub fn value(self) -> i32 {
        self.0
    }
}

/// The unfixed primitive enum includes -1 and 22; its defined range is -32..=31.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrimitiveId(i32);
impl TryFrom<i32> for PrimitiveId {
    type Error = UndefinedEnum;
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if (-32..=31).contains(&value) {
            Ok(Self(value))
        } else {
            Err(UndefinedEnum)
        }
    }
}
impl PrimitiveId {
    pub const UNKNOWN: Self = Self(-1);
    pub fn value(self) -> i32 {
        self.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AmParamEval {
    kind: ParmType,
    value: f64,
}
impl AmParamEval {
    pub fn operator(kind: ParmType) -> Self {
        Self { kind, value: 0.0 }
    }
    pub fn number(value: f64) -> Self {
        Self {
            kind: ParmType::NOP,
            value,
        }
    }
    pub fn kind(&self) -> ParmType {
        self.kind
    }
    /// Evaluation entries call every non-NOP type an operator, including operands.
    pub fn is_operator(&self) -> bool {
        self.kind != ParmType::NOP
    }
    pub fn value(&self) -> f64 {
        self.value
    }
    pub fn operator_type(&self) -> ParmType {
        self.kind
    }
    pub fn priority(&self) -> i32 {
        Self::priority_of(self.operator_type())
    }
    pub fn priority_of(kind: ParmType) -> i32 {
        match kind.0 {
            3 | 4 => 1,
            5 | 6 => 2,
            7 | 8 => 3,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AmParamItem {
    kind: ParmType,
    value: f64,
    index: i32,
}
impl AmParamItem {
    pub fn number(kind: ParmType, value: f64) -> Self {
        Self {
            kind,
            value,
            index: 0,
        }
    }
    pub fn indexed(kind: ParmType, index: i32) -> Self {
        Self {
            kind,
            value: 0.0,
            index,
        }
    }
    pub fn set_value(&mut self, value: f64) {
        self.value = value;
    }
    pub fn value(&self) -> f64 {
        self.value
    }
    pub fn kind(&self) -> ParmType {
        self.kind
    }
    pub fn index(&self) -> u32 {
        self.index as u32
    }
    pub fn is_operator(&self) -> bool {
        matches!(self.kind.0, 3..=6)
    }
    pub fn is_operand(&self) -> bool {
        matches!(self.kind.0, 1 | 2)
    }
    pub fn is_deferred(&self) -> bool {
        self.kind.0 == 2
    }
}

/// Canonical AM_PARAM storage. The source constructor is the minimum coport
/// needed to exercise GetIndex/SetIndex and real primitive member lifetime.
/// Parsing and expression evaluation retain their separate source owner.
#[derive(Clone, Debug)]
pub struct AmParam {
    index: i32,
    stack: Vec<AmParamItem>,
}
impl Default for AmParam {
    fn default() -> Self {
        Self::new()
    }
}
impl AmParam {
    pub fn new() -> Self {
        Self {
            index: -1,
            stack: Vec::new(),
        }
    }
    pub fn index(&self) -> u32 {
        self.index as u32
    }
    pub fn set_index(&mut self, value: i32) {
        self.index = value;
    }
    pub fn items(&self) -> &[AmParamItem] {
        &self.stack
    }
}

#[derive(Debug)]
pub struct AmPrimitive {
    pub id: PrimitiveId,
    pub params: Vec<AmParam>,
    pub metric: bool,
    pub local_param_level: i32,
}
impl AmPrimitive {
    pub fn new(metric: bool, id: PrimitiveId) -> Self {
        Self {
            id,
            params: Vec::new(),
            metric,
            local_param_level: 0,
        }
    }
    pub fn with_default_id(metric: bool) -> Self {
        Self::new(metric, PrimitiveId::UNKNOWN)
    }
    // The native destructor body is empty. Ordinary Rust member destruction
    // releases the owned parameter vectors without requiring an artificial Drop.
}

#[derive(Clone, Debug)]
pub struct ExcellonDefaults {
    pub units_mm: bool,
    pub leading_zero: bool,
    pub mm_integer: i32,
    pub mm_mantissa: i32,
    pub inch_integer: i32,
    pub inch_mantissa: i32,
}
impl Default for ExcellonDefaults {
    fn default() -> Self {
        Self {
            units_mm: false,
            leading_zero: true,
            mm_integer: 3,
            mm_mantissa: 3,
            inch_integer: 2,
            inch_mantissa: 4,
        }
    }
}
impl ExcellonDefaults {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[derive(Debug, Default)]
pub struct GerberDiffResult {
    pub overlap: ShapePolySet,
    pub additions: ShapePolySet,
    pub removals: ShapePolySet,
    pub reference_area: f64,
    pub comparison_area: f64,
    pub overlap_area: f64,
    pub additions_area: f64,
    pub removals_area: f64,
    pub additions_percent: f64,
    pub removals_percent: f64,
    pub net_change_percent: f64,
}
