// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Source-owned common helpers; axis bodies live on the canonical include-base type.
use alloc::vec::Vec;
use kicad_map_helpers::wx_string::{WxError, WxString};
pub const UNIT: &str = "common.application.thin.replacement.p001";

/// Minimum `jumper_group.h` co-port, adopted by its header owner.
#[derive(Debug, PartialEq, Eq)]
pub struct JumperGroup {
    names: Vec<WxString>,
}
impl JumperGroup {
    fn new(names: Vec<WxString>) -> Self {
        Self { names }
    }
    pub fn make(mut names: Vec<WxString>) -> Option<Self> {
        names.sort_unstable();
        names.dedup();
        names.retain(|s| !s.is_empty());
        if names.is_empty() {
            None
        } else {
            Some(Self::new(names))
        }
    }
    pub fn contains(&self, name: &WxString) -> bool {
        self.names.binary_search(name).is_ok()
    }
    pub fn names(&self) -> &[WxString] {
        &self.names
    }
}
#[derive(Debug, Default, PartialEq, Eq)]
pub struct JumperGroupSet {
    groups: Vec<JumperGroup>,
}
impl JumperGroupSet {
    pub fn add(&mut self, group: JumperGroup) -> Result<(), WxError> {
        self.groups.try_reserve(1).map_err(|_| WxError::Alloc {
            requested: self.groups.len().saturating_add(1),
        })?;
        self.groups.push(group);
        Ok(())
    }
    pub fn add_names(&mut self, names: Vec<WxString>) -> Result<(), WxError> {
        if let Some(group) = JumperGroup::make(names) {
            self.add(group)?;
        }
        Ok(())
    }
    pub fn find_containing(&self, name: &WxString) -> Option<&JumperGroup> {
        self.groups.iter().find(|g| g.contains(name))
    }
    pub fn groups(&self) -> &[JumperGroup] {
        &self.groups
    }
    pub fn clear(&mut self) {
        self.groups.clear();
    }
    pub fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }
}

/// Fixed-int enum classes retain unnamed values, as C++ permits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentState(pub i32);
impl ComponentState {
    pub const AVAILABLE: Self = Self(0);
    pub const UNAVAILABLE: Self = Self(1);
    pub const DAMAGED: Self = Self(2);
    pub const VERSION_MISMATCH: Self = Self(3);
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnablementState(pub i32);
impl EnablementState {
    pub const ENABLED: Self = Self(0);
    pub const SETUP_REQUIRED: Self = Self(1);
    pub const UNKNOWN: Self = Self(2);
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guidance(pub i32);
impl Guidance {
    pub const NONE: Self = Self(0);
    pub const REPAIR_REGISTRATION: Self = Self(1);
    pub const REINSTALL_KICAD: Self = Self(2);
    pub const STATUS_UNAVAILABLE: Self = Self(3);
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observation(pub i32);
impl Observation {
    pub const PRESENT: Self = Self(0);
    pub const MISSING: Self = Self(1);
    pub const UNREADABLE: Self = Self(2);
    pub const MALFORMED: Self = Self(3);
}

#[derive(Debug, PartialEq, Eq)]
pub struct ModelPreviewStatus {
    pub component: ComponentState,
    pub enablement: EnablementState,
    pub guidance: Guidance,
    pub bundled_version: WxString,
    pub registered_version: WxString,
    pub requirement_id: WxString,
    pub detail: WxString,
    pub can_repair_registration: bool,
}
impl Default for ModelPreviewStatus {
    fn default() -> Self {
        Self {
            component: ComponentState::UNAVAILABLE,
            enablement: EnablementState::UNKNOWN,
            guidance: Guidance::NONE,
            bundled_version: WxString::new(),
            registered_version: WxString::new(),
            requirement_id: WxString::new(),
            detail: WxString::new(),
            can_repair_registration: false,
        }
    }
}
#[derive(Debug)]
pub struct WindowsModelPreviewSnapshot {
    pub bundled_present: bool,
    pub foreign_owner: bool,
    pub same_module: bool,
    pub module: Observation,
    pub associations: Observation,
    pub surrogate: Observation,
    pub class_metadata: Observation,
    pub preview_list: Observation,
    pub bundled_version: WxString,
    pub registered_version: WxString,
    pub requirement_id: WxString,
}
impl Default for WindowsModelPreviewSnapshot {
    fn default() -> Self {
        Self {
            bundled_present: false,
            foreign_owner: false,
            same_module: false,
            module: Observation::MISSING,
            associations: Observation::MISSING,
            surrogate: Observation::MISSING,
            class_metadata: Observation::MISSING,
            preview_list: Observation::MISSING,
            bundled_version: WxString::new(),
            registered_version: WxString::new(),
            requirement_id: WxString::new(),
        }
    }
}
fn canonical_requirement(s: &WxString) -> Result<WxString, WxError> {
    s.trim_lower_c_locale()
}
pub fn should_prompt_for_model_preview_setup(
    status: &ModelPreviewStatus,
    declined: &[WxString],
) -> Result<bool, WxError> {
    if status.enablement != EnablementState::SETUP_REQUIRED
        || status.guidance != Guidance::REPAIR_REGISTRATION
        || !status.can_repair_registration
        || status.requirement_id.is_empty()
    {
        return Ok(false);
    }
    let required = canonical_requirement(&status.requirement_id)?;
    for item in declined {
        if canonical_requirement(item)? == required {
            return Ok(false);
        }
    }
    Ok(true)
}
pub fn decline_model_preview_requirement(
    requirement: &WxString,
    declined: &mut Vec<WxString>,
) -> Result<(), WxError> {
    let requirement = canonical_requirement(requirement)?;
    if requirement.is_empty() {
        return Ok(());
    }
    for item in declined.iter() {
        if canonical_requirement(item)? == requirement {
            return Ok(());
        }
    }
    declined.try_reserve(1).map_err(|_| WxError::Alloc {
        requested: declined.len().saturating_add(1),
    })?;
    declined.push(requirement);
    Ok(())
}
fn ascii(text: &str) -> Result<WxString, WxError> {
    let mut units = Vec::new();
    units
        .try_reserve_exact(text.len())
        .map_err(|_| WxError::Alloc {
            requested: text.len(),
        })?;
    units.extend(text.bytes().map(i32::from));
    WxString::from_units(&units)
}
fn uncertain(v: Observation) -> bool {
    v == Observation::UNREADABLE
}
fn damaged(v: Observation) -> bool {
    v == Observation::MISSING || v == Observation::MALFORMED
}
pub fn classify_windows_model_preview_status(
    s: &WindowsModelPreviewSnapshot,
) -> Result<ModelPreviewStatus, WxError> {
    let mut status = ModelPreviewStatus {
        bundled_version: s.bundled_version.try_clone()?,
        registered_version: s.registered_version.try_clone()?,
        requirement_id: s.requirement_id.try_clone()?,
        ..ModelPreviewStatus::default()
    };
    let (component, enablement, guidance, repair, detail) = if !s.bundled_present {
        (
            ComponentState::UNAVAILABLE,
            EnablementState::SETUP_REQUIRED,
            Guidance::REINSTALL_KICAD,
            false,
            "The bundled Windows preview handler is missing.",
        )
    } else if uncertain(s.module)
        || uncertain(s.associations)
        || uncertain(s.surrogate)
        || uncertain(s.class_metadata)
        || uncertain(s.preview_list)
    {
        (
            ComponentState::AVAILABLE,
            EnablementState::UNKNOWN,
            Guidance::STATUS_UNAVAILABLE,
            false,
            "Windows preview registration could not be read.",
        )
    } else if s.foreign_owner || (s.module == Observation::PRESENT && !s.same_module) {
        (
            ComponentState::DAMAGED,
            EnablementState::SETUP_REQUIRED,
            Guidance::NONE,
            false,
            "A different Windows preview handler owns this registration.",
        )
    } else if s.module == Observation::MISSING {
        (
            ComponentState::AVAILABLE,
            EnablementState::SETUP_REQUIRED,
            Guidance::REPAIR_REGISTRATION,
            true,
            "Windows model previews are not registered for this user.",
        )
    } else if s.registered_version != s.bundled_version {
        (ComponentState::VERSION_MISMATCH, EnablementState::SETUP_REQUIRED, Guidance::REPAIR_REGISTRATION, true, "The registered Windows preview handler version does not match this KiCad installation.")
    } else if s.module == Observation::MALFORMED
        || damaged(s.associations)
        || damaged(s.surrogate)
        || damaged(s.class_metadata)
        || damaged(s.preview_list)
    {
        (
            ComponentState::DAMAGED,
            EnablementState::SETUP_REQUIRED,
            Guidance::REPAIR_REGISTRATION,
            true,
            "Windows model preview registration is incomplete.",
        )
    } else {
        (
            ComponentState::AVAILABLE,
            EnablementState::ENABLED,
            Guidance::NONE,
            false,
            "Windows model previews are registered.",
        )
    };
    status.component = component;
    status.enablement = enablement;
    status.guidance = guidance;
    status.can_repair_registration = repair;
    status.detail = ascii(detail)?;
    Ok(status)
}

/// `ELECTRICAL_PINTYPE` has fixed int storage; only the name table's 12 indices
/// are defined for this function (PT_INHERIT is a valid enum, invalid subscript).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ElectricalPinType(pub i32);
impl ElectricalPinType {
    pub const PT_INPUT: Self = Self(0);
    pub const PT_OUTPUT: Self = Self(1);
    pub const PT_BIDI: Self = Self(2);
    pub const PT_TRISTATE: Self = Self(3);
    pub const PT_PASSIVE: Self = Self(4);
    pub const PT_NIC: Self = Self(5);
    pub const PT_UNSPECIFIED: Self = Self(6);
    pub const PT_POWER_IN: Self = Self(7);
    pub const PT_POWER_OUT: Self = Self(8);
    pub const PT_OPENCOLLECTOR: Self = Self(9);
    pub const PT_OPENEMITTER: Self = Self(10);
    pub const PT_NC: Self = Self(11);
    pub const PT_LAST_OPTION: Self = Self::PT_NC;
    pub const PT_INHERIT: Self = Self(12);
}
pub const ELECTRICAL_PINTYPES_TOTAL: i32 = 12;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GraphicPinShape(pub i32);
impl GraphicPinShape {
    pub const LINE: Self = Self(0);
    pub const INVERTED: Self = Self(1);
    pub const CLOCK: Self = Self(2);
    pub const INVERTED_CLOCK: Self = Self(3);
    pub const INPUT_LOW: Self = Self(4);
    pub const CLOCK_LOW: Self = Self(5);
    pub const OUTPUT_LOW: Self = Self(6);
    pub const FALLING_EDGE_CLOCK: Self = Self(7);
    pub const NONLOGIC: Self = Self(8);
    pub const LAST_OPTION: Self = Self::NONLOGIC;
    pub const INHERIT: Self = Self(9);
}
pub const GRAPHIC_PINSHAPES_TOTAL: i32 = 9;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PinOrientation(pub i32);
impl PinOrientation {
    pub const PIN_RIGHT: Self = Self(0);
    pub const PIN_LEFT: Self = Self(1);
    pub const PIN_UP: Self = Self(2);
    pub const PIN_DOWN: Self = Self(3);
    pub const INHERIT: Self = Self(4);
}
pub fn get_canonical_electrical_type_name(
    kind: ElectricalPinType,
) -> Result<WxString, PinNameError> {
    const NAMES: [&str; 12] = [
        "input",
        "output",
        "bidirectional",
        "tri_state",
        "passive",
        "free",
        "unspecified",
        "power_in",
        "power_out",
        "open_collector",
        "open_emitter",
        "no_connect",
    ];
    let name = usize::try_from(kind.0)
        .ok()
        .and_then(|i| NAMES.get(i))
        .ok_or(PinNameError::UndefinedIndex)?;
    ascii(name).map_err(PinNameError::String)
}
#[derive(Debug)]
pub enum PinNameError {
    UndefinedIndex,
    String(WxError),
}
