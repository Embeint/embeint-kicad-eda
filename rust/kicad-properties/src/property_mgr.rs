// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad property_mgr.cpp, Copyright (C) 2020 CERN.
// Copyright The KiCad Developers, see AUTHORS.txt.
//! Pinned property registry. The host owns singleton storage, object contexts and pointer ranks.
//! PropertyId orders genuine PROPERTY_BASE pointers; it is never a Rust heap address.
use crate::property::{Assertion, Property, PropertyError};
use crate::registry_storage::{copy, push, reserve, OrderedMap, TypeRegistry};
use crate::type_id::{KicadType, TypeId};
use crate::{PropertiesError, PropertiesResult, WxString, PROPERTIES_CPP_UNIT};
use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec::Vec;
pub type PropertyListenerHandle = u64;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PropertyId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectRef(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InspectableId(pub u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommitId(pub u64);
pub use crate::property::Property as PropertyBase;
pub trait TypeCastBase {
    fn base_hash(&self) -> TypeId;
    fn derived_hash(&self) -> TypeId;
    fn cast_const(&self, source: Option<ObjectRef>) -> PropertiesResult<Option<ObjectRef>>;
}
pub type PropertyListener =
    Box<dyn Fn(Option<InspectableId>, Option<PropertyId>, Option<CommitId>)>;
pub type InspectablePredicate = Box<dyn Fn(Option<InspectableId>) -> bool>;
/// A reentrant host listener. The host provides its already-allocated shared callback;
/// cloning Rc while invoking it allocates nothing and leaves the registry borrow free.
pub type ContextListener = Rc<
    dyn Fn(
        &mut PropertyManager,
        Option<InspectableId>,
        Option<PropertyId>,
        Option<CommitId>,
    ) -> PropertiesResult<()>,
>;
enum Listener {
    Empty,
    Simple(PropertyListener),
    Context(ContextListener),
}
pub type BaseProperty = (TypeId, WxString);
/// Calls virtual object operations at each original call site; dynamic pointers are object-owned.
pub trait InspectableContext {
    fn type_of(&self, object: InspectableId) -> PropertiesResult<TypeId>;
    fn dynamic_properties(&self, object: InspectableId) -> PropertiesResult<Vec<PropertyId>>;
}
#[derive(Debug, Default, PartialEq)]
pub struct ClassInfo {
    pub name: WxString,
    pub type_id: TypeId,
    pub properties: Vec<PropertyId>,
}
pub struct ClassDesc {
    id: TypeId,
    bases: Vec<TypeId>,
    own_properties: OrderedMap<WxString, PropertyId>,
    type_casts: OrderedMap<TypeId, Box<dyn TypeCastBase>>,
    masked_base_properties: OrderedMap<BaseProperty, ()>,
    availability_overrides: OrderedMap<BaseProperty, Option<InspectablePredicate>>,
    writeability_overrides: OrderedMap<BaseProperty, Option<InspectablePredicate>>,
    all_properties: Vec<PropertyId>,
    display_order: OrderedMap<PropertyId, i32>,
    group_display_order: Vec<WxString>,
    own_display_order: Vec<PropertyId>,
    groups: OrderedMap<WxString, ()>,
    replaced: OrderedMap<BaseProperty, ()>,
}
fn string(s: &WxString) -> PropertiesResult<WxString> {
    s.try_clone().map_err(|_| PropertiesError::Alloc {
        upstream: "PROPERTY_MANAGER string copy",
    })
}
fn undefined<T>(upstream: &'static str) -> PropertiesResult<T> {
    Err(PropertiesError::Undefined { upstream })
}
fn property_error(e: PropertyError) -> PropertiesError {
    match e {
        PropertyError::Properties(e) => e,
        PropertyError::InvalidArgument(message) => PropertiesError::Exception {
            kind: "invalid_argument",
            message,
        },
        PropertyError::BadFunctionCall => PropertiesError::Exception {
            kind: "bad_function_call",
            message: "bad_function_call",
        },
    }
}
impl ClassDesc {
    pub fn new(id: TypeId) -> PropertiesResult<Self> {
        let mut groups = OrderedMap::new();
        groups.insert(WxString::new(), ())?;
        let mut group_display_order = Vec::new();
        push(&mut group_display_order, WxString::new())?;
        Ok(Self {
            id,
            bases: Vec::new(),
            own_properties: OrderedMap::new(),
            type_casts: OrderedMap::new(),
            masked_base_properties: OrderedMap::new(),
            availability_overrides: OrderedMap::new(),
            writeability_overrides: OrderedMap::new(),
            all_properties: Vec::new(),
            display_order: OrderedMap::new(),
            group_display_order,
            own_display_order: Vec::new(),
            groups,
            replaced: OrderedMap::new(),
        })
    }
    pub fn id(&self) -> TypeId {
        self.id
    }
    pub fn bases(&self) -> &[TypeId] {
        &self.bases
    }
    #[allow(clippy::too_many_arguments)]
    fn collect_props_recur(
        &self,
        manager: &PropertyManager,
        out: &mut Vec<PropertyId>,
        replaced: &mut OrderedMap<BaseProperty, ()>,
        order: &mut OrderedMap<PropertyId, i32>,
        masked: &mut OrderedMap<BaseProperty, ()>,
        path: &mut Vec<TypeId>,
    ) -> PropertiesResult<()> {
        if path.contains(&self.id) {
            return undefined("cyclic property hierarchy traversal");
        }
        if path.len() >= 256 {
            return Err(PropertiesError::Alloc {
                upstream: "property traversal stack",
            });
        }
        push(path, self.id)?;
        for (key, _) in self.replaced.iter() {
            replaced.insert((key.0, string(&key.1)?), ())?;
        }
        for (key, _) in self.masked_base_properties.iter() {
            masked.insert((key.0, string(&key.1)?), ())?;
        }
        // The source subtracts size_t from int, then converts the unsigned result back to int.
        let start = order
            .iter()
            .map(|(_, v)| *v)
            .min()
            .map(|v| (v as u64).wrapping_sub(self.own_properties.len() as u64) as i32)
            .unwrap_or(0);
        let mut idx = 0i32;
        for id in &self.own_display_order {
            let property = manager.property(*id)?;
            let key = (property.owner_hash(), string(property.base().name())?);
            if replaced.contains_key(&key) || masked.contains_key(&key) {
                continue;
            }
            order.insert(
                *id,
                start.checked_add(idx).ok_or(PropertiesError::Undefined {
                    upstream: "property display order signed overflow",
                })?,
            )?;
            idx = idx.checked_add(1).ok_or(PropertiesError::Undefined {
                upstream: "property display index signed overflow",
            })?;
            push(out, *id)?;
        }
        // Shared replacement/mask sets deliberately survive sibling paths; diamonds repeat.
        for base in self.bases.iter().rev() {
            manager
                .class(*base)?
                .collect_props_recur(manager, out, replaced, order, masked, path)?;
        }
        path.pop();
        Ok(())
    }
    fn collect_groups(
        &self,
        manager: &PropertyManager,
        out: &mut Vec<WxString>,
        path: &mut Vec<TypeId>,
    ) -> PropertiesResult<()> {
        if path.contains(&self.id) {
            return undefined("cyclic property group traversal");
        }
        if path.len() >= 256 {
            return Err(PropertiesError::Alloc {
                upstream: "property traversal stack",
            });
        }
        push(path, self.id)?;
        for group in &self.group_display_order {
            if !out.contains(group) {
                push(out, string(group)?)?;
            }
        }
        for base in &self.bases {
            manager.class(*base)?.collect_groups(manager, out, path)?;
        }
        path.pop();
        Ok(())
    }
}
pub struct PropertyManager {
    class_names: TypeRegistry<WxString>,
    classes: TypeRegistry<ClassDesc>,
    properties: OrderedMap<PropertyId, Box<dyn Property>>,
    dirty: bool,
    listeners: OrderedMap<TypeId, Vec<(PropertyListenerHandle, Listener)>>,
    next_listener_handle: PropertyListenerHandle,
    managed_commit: Option<CommitId>,
    assertions: Vec<Assertion>,
    on_assert: fn(&Assertion) -> PropertiesResult<()>,
    active_listeners: Vec<TypeId>,
    active_bases: Vec<TypeId>,
    empty_display_order: OrderedMap<PropertyId, i32>,
}
#[derive(Default)]
pub struct PropertyManagerSlot {
    manager: Option<PropertyManager>,
}
impl PropertyManagerSlot {
    pub const fn new() -> Self {
        Self { manager: None }
    }
    pub fn instance(&mut self) -> &mut PropertyManager {
        self.manager.get_or_insert_with(PropertyManager::new)
    }
    pub fn is_constructed(&self) -> bool {
        self.manager.is_some()
    }
}
impl PropertyManager {
    fn new() -> Self {
        Self {
            class_names: TypeRegistry::new(),
            classes: TypeRegistry::new(),
            properties: OrderedMap::new(),
            dirty: false,
            listeners: OrderedMap::new(),
            next_listener_handle: 0,
            managed_commit: None,
            assertions: Vec::new(),
            on_assert: crate::property::deferred_assertion,
            active_listeners: Vec::new(),
            active_bases: Vec::new(),
            empty_display_order: OrderedMap::new(),
        }
    }
    pub fn set_assertion_handler(&mut self, handler: fn(&Assertion) -> PropertiesResult<()>) {
        self.on_assert = handler;
    }
    pub fn assertions(&self) -> &[Assertion] {
        &self.assertions
    }
    fn assert(
        &mut self,
        condition: bool,
        line: u32,
        function: &'static str,
        expression: &'static str,
        message: &'static str,
    ) -> PropertiesResult<()> {
        if condition {
            return Ok(());
        }
        let at = Assertion {
            file: "common/properties/property_mgr.cpp",
            line,
            function,
            condition: expression,
            message,
        };
        push(&mut self.assertions, at)?;
        (self.on_assert)(&at)
    }
    fn class(&self, ty: TypeId) -> PropertiesResult<&ClassDesc> {
        self.classes.get(&ty).ok_or(PropertiesError::Undefined {
            upstream: "missing CLASS_DESC reference",
        })
    }
    pub fn property(&self, id: PropertyId) -> PropertiesResult<&dyn Property> {
        self.properties
            .get(&id)
            .map(|p| p.as_ref())
            .ok_or(PropertiesError::Undefined {
                upstream: "invalid PROPERTY_BASE pointer",
            })
    }
    pub fn register_type(&mut self, ty: TypeId, name: &WxString) -> PropertiesResult<()> {
        self.assert(
            !self.class_names.contains_key(&ty),
            44,
            "RegisterType",
            "m_classNames.count( aType ) == 0",
            "",
        )?;
        if !self.class_names.contains_key(&ty) {
            self.class_names.insert(ty, string(name)?)?;
        }
        Ok(())
    }
    pub fn get_property(
        &mut self,
        ty: TypeId,
        name: &WxString,
    ) -> PropertiesResult<Option<PropertyId>> {
        if self.dirty {
            self.rebuild()?;
        }
        if let Some(class) = self.classes.get(&ty) {
            for id in &class.all_properties {
                if names_equal(name, self.property(*id)?.base().name())? {
                    return Ok(Some(*id));
                }
            }
        }
        Ok(None)
    }
    pub fn get_properties(&mut self, ty: TypeId) -> PropertiesResult<&[PropertyId]> {
        if self.dirty {
            self.rebuild()?;
        }
        Ok(self
            .classes
            .get(&ty)
            .map(|c| c.all_properties.as_slice())
            .unwrap_or(&[]))
    }
    pub fn get_object_property(
        &mut self,
        object: Option<InspectableId>,
        name: &WxString,
        context: &dyn InspectableContext,
    ) -> PropertiesResult<Option<PropertyId>> {
        let object = object.ok_or(PropertiesError::Undefined {
            upstream: "TYPE_HASH(*null INSPECTABLE)",
        })?;
        if let Some(id) = self.get_property(context.type_of(object)?, name)? {
            return Ok(Some(id));
        }
        for id in context.dynamic_properties(object)? {
            if names_equal(name, self.property(id)?.base().name())? {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }
    pub fn get_object_properties(
        &mut self,
        object: Option<InspectableId>,
        context: &dyn InspectableContext,
    ) -> PropertiesResult<Vec<PropertyId>> {
        let object = object.ok_or(PropertiesError::Undefined {
            upstream: "TYPE_HASH(*null INSPECTABLE)",
        })?;
        let mut out = copy(self.get_properties(context.type_of(object)?)?)?;
        for id in context.dynamic_properties(object)? {
            push(&mut out, id)?;
        }
        Ok(out)
    }
    pub fn get_common_dynamic_properties(
        &self,
        objects: &[Option<InspectableId>],
        context: &dyn InspectableContext,
    ) -> PropertiesResult<Vec<PropertyId>> {
        let mut objects = objects.iter();
        let Some(first) = objects.next() else {
            return Ok(Vec::new());
        };
        let object = |id: &Option<InspectableId>| {
            id.ok_or(PropertiesError::Undefined {
                upstream: "null INSPECTABLE::GetDynamicProperties",
            })
        };
        let mut common = context.dynamic_properties(object(first)?)?;
        for id in objects {
            if common.is_empty() {
                break;
            }
            let others = context.dynamic_properties(object(id)?)?;
            let mut names = Vec::new();
            for other in others {
                push(&mut names, self.property(other)?.base().name())?;
            }
            let mut keep = Vec::new();
            for id in common {
                if names.contains(&self.property(id)?.base().name()) {
                    push(&mut keep, id)?;
                }
            }
            common = keep;
        }
        Ok(common)
    }
    pub fn get_display_order(
        &mut self,
        ty: TypeId,
    ) -> PropertiesResult<&OrderedMap<PropertyId, i32>> {
        if self.dirty {
            self.rebuild()?;
        }
        Ok(self
            .classes
            .get(&ty)
            .map(|c| &c.display_order)
            .unwrap_or(&self.empty_display_order))
    }
    pub fn get_group_display_order(&mut self, ty: TypeId) -> PropertiesResult<&[WxString]> {
        if self.dirty {
            self.rebuild()?;
        }
        Ok(self
            .classes
            .get(&ty)
            .map(|c| c.group_display_order.as_slice())
            .unwrap_or(&[]))
    }
    pub fn type_cast(
        &self,
        source: Option<ObjectRef>,
        base: TypeId,
        target: TypeId,
    ) -> PropertiesResult<Option<ObjectRef>> {
        if base == target {
            return Ok(source);
        }
        let Some(class) = self.classes.get(&base) else {
            return Ok(source);
        };
        if let Some(cast) = class.type_casts.get(&target) {
            return cast.cast_const(source);
        }
        Ok(if self.is_of_type(base, target)? {
            source
        } else {
            None
        })
    }
    pub fn type_cast_mut(
        &self,
        source: Option<ObjectRef>,
        base: TypeId,
        target: TypeId,
    ) -> PropertiesResult<Option<ObjectRef>> {
        self.type_cast(source, base, target)
    }
    /// Explicit host pointer arena, also used for object-owned dynamic descriptors.
    pub fn insert_descriptor(
        &mut self,
        id: PropertyId,
        property: Box<dyn Property>,
    ) -> PropertiesResult<()> {
        if self.properties.contains_key(&id) {
            return undefined("duplicate host property identity");
        }
        self.properties.insert(id, property)?;
        Ok(())
    }
    pub fn add_descriptor(
        &mut self,
        id: PropertyId,
        group: &WxString,
    ) -> PropertiesResult<PropertyId> {
        let property = self.property(id)?;
        let owner = property.owner_hash();
        let name = string(property.base().name())?;
        let class = self.get_class(owner)?;
        if let Some(existing) = class.own_properties.get(&name) {
            let existing = *existing;
            if existing == id {
                return undefined("AddProperty of an already owned pointer");
            }
            self.properties.remove(&id);
            return Ok(existing);
        }
        class.own_properties.insert(name, id)?;
        push(&mut class.own_display_order, id)?;
        self.properties
            .get_mut(&id)
            .ok_or(PropertiesError::Undefined {
                upstream: "missing descriptor",
            })?
            .base_mut()
            .set_group(group)
            .map_err(property_error)?;
        let class = self.get_class(owner)?;
        if !class.groups.contains_key(group) {
            push(&mut class.group_display_order, string(group)?)?;
            class.groups.insert(string(group)?, ())?;
        }
        self.dirty = true;
        Ok(id)
    }
    /// The default portable host assigns monotonically increasing pointer ranks. A host with
    /// an existing native layout supplies its ranks through insert_descriptor/add_descriptor.
    pub fn add_property(
        &mut self,
        property: Box<dyn Property>,
        group: &WxString,
    ) -> PropertiesResult<PropertyId> {
        let owner = property.owner_hash();
        let name = property.base().name();
        if let Some(existing) = self.get_class(owner)?.own_properties.get(name) {
            return Ok(*existing);
        }
        let next = self
            .properties
            .iter()
            .next_back()
            .map(|(id, _)| id.0)
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(PropertiesError::Alloc {
                upstream: "property identity space",
            })?;
        let id = PropertyId(next);
        self.insert_descriptor(id, property)?;
        self.add_descriptor(id, group)
    }
    pub fn replace_property(
        &mut self,
        base: TypeId,
        name: &WxString,
        new: Box<dyn Property>,
        group: &WxString,
    ) -> PropertiesResult<PropertyId> {
        self.get_class(new.owner_hash())?
            .replaced
            .insert((base, string(name)?), ())?;
        self.add_property(new, group)
    }
    pub fn replace_descriptor(
        &mut self,
        base: TypeId,
        name: &WxString,
        new: PropertyId,
        group: &WxString,
    ) -> PropertiesResult<PropertyId> {
        let owner = self.property(new)?.owner_hash();
        self.get_class(owner)?
            .replaced
            .insert((base, string(name)?), ())?;
        self.add_descriptor(new, group)
    }
    pub fn add_type_cast(&mut self, cast: Box<dyn TypeCastBase>) -> PropertiesResult<()> {
        let (base, derived) = (cast.base_hash(), cast.derived_hash());
        let duplicate = self.get_class(base)?.type_casts.contains_key(&derived);
        self.assert(
            !duplicate,
            229,
            "AddTypeCast",
            "classDesc.m_typeCasts.count( derivedHash ) == 0",
            "Such converter already exists",
        )?;
        if !duplicate {
            self.get_class(base)?.type_casts.insert(derived, cast)?;
        }
        Ok(())
    }
    pub fn inherits_after(&mut self, derived: TypeId, base: TypeId) -> PropertiesResult<()> {
        self.assert(
            derived != base,
            236,
            "InheritsAfter",
            "aDerived != aBase",
            "Class cannot inherit from itself",
        )?;
        if self.active_bases.contains(&derived) {
            return undefined("inheritance mutation invalidates notification iterator");
        }
        self.get_class(derived)?;
        self.get_class(base)?;
        let desc = self.get_class(derived)?;
        push(&mut desc.bases, base)?;
        let valid = desc.bases.len() == 1 || desc.type_casts.contains_key(&base);
        self.dirty = true;
        self.assert(
            valid,
            242,
            "InheritsAfter",
            "derived.m_bases.size() == 1 || derived.m_typeCasts.count( aBase ) == 1",
            "You need to add a TYPE_CAST for classes inheriting from multiple bases",
        )
    }
    pub fn mask(&mut self, derived: TypeId, base: TypeId, name: &WxString) -> PropertiesResult<()> {
        self.assert(
            derived != base,
            249,
            "Mask",
            "aDerived != aBase",
            "Class cannot mask from itself",
        )?;
        self.get_class(derived)?
            .masked_base_properties
            .insert((base, string(name)?), ())?;
        self.dirty = true;
        Ok(())
    }
    pub fn override_availability(
        &mut self,
        derived: TypeId,
        base: TypeId,
        name: &WxString,
        func: InspectablePredicate,
    ) -> PropertiesResult<()> {
        self.override_predicate(derived, base, name, Some(func), false)
    }
    pub fn override_writeability(
        &mut self,
        derived: TypeId,
        base: TypeId,
        name: &WxString,
        func: InspectablePredicate,
    ) -> PropertiesResult<()> {
        self.override_predicate(derived, base, name, Some(func), true)
    }
    pub fn override_predicate(
        &mut self,
        derived: TypeId,
        base: TypeId,
        name: &WxString,
        func: Option<InspectablePredicate>,
        writeable: bool,
    ) -> PropertiesResult<()> {
        let (line, function) = if writeable {
            (271, "OverrideWriteability")
        } else {
            (260, "OverrideAvailability")
        };
        self.assert(
            derived != base,
            line,
            function,
            "aDerived != aBase",
            "Class cannot override from itself",
        )?;
        let desc = self.get_class(derived)?;
        let overrides = if writeable {
            &mut desc.writeability_overrides
        } else {
            &mut desc.availability_overrides
        };
        overrides.insert((base, string(name)?), func)?;
        self.dirty = true;
        Ok(())
    }
    pub fn is_available_for(
        &mut self,
        ty: TypeId,
        property: Option<PropertyId>,
        item: Option<InspectableId>,
    ) -> PropertiesResult<bool> {
        self.predicate(ty, property, item, false)
    }
    pub fn is_writeable_for(
        &mut self,
        ty: TypeId,
        property: Option<PropertyId>,
        item: Option<InspectableId>,
    ) -> PropertiesResult<bool> {
        self.predicate(ty, property, item, true)
    }
    fn predicate(
        &mut self,
        ty: TypeId,
        id: Option<PropertyId>,
        item: Option<InspectableId>,
        writeable: bool,
    ) -> PropertiesResult<bool> {
        let prop = self.property(id.ok_or(PropertiesError::Undefined {
            upstream: "null property predicate",
        })?)?;
        let allowed = if writeable {
            prop.writeable(item)
        } else {
            prop.base().available(item)
        }
        .map_err(property_error)?;
        if !allowed {
            return Ok(false);
        }
        let key = (prop.base_hash(), string(prop.base().name())?);
        let class = self.get_class(ty)?;
        let overrides = if writeable {
            &class.writeability_overrides
        } else {
            &class.availability_overrides
        };
        match overrides.get(&key) {
            None => Ok(true),
            Some(Some(func)) => Ok(func(item)),
            Some(None) => Err(PropertiesError::Exception {
                kind: "bad_function_call",
                message: "bad_function_call",
            }),
        }
    }
    pub fn is_of_type(&self, derived: TypeId, base: TypeId) -> PropertiesResult<bool> {
        self.is_of_type_recur(derived, base, &mut Vec::new())
    }
    fn is_of_type_recur(
        &self,
        derived: TypeId,
        base: TypeId,
        path: &mut Vec<TypeId>,
    ) -> PropertiesResult<bool> {
        if derived == base {
            return Ok(true);
        }
        let Some(class) = self.classes.get(&derived) else {
            return (self.on_assert)(&MISSING_CLASS).map(|_| false);
        };
        if path.contains(&derived) {
            return undefined("cyclic IsOfType traversal");
        }
        if path.len() >= 256 {
            return Err(PropertiesError::Alloc {
                upstream: "type traversal stack",
            });
        }
        push(path, derived)?;
        for next in &class.bases {
            if self.is_of_type_recur(*next, base, path)? {
                path.pop();
                return Ok(true);
            }
        }
        path.pop();
        Ok(false)
    }
    pub fn is_of_type_observed(&mut self, derived: TypeId, base: TypeId) -> PropertiesResult<bool> {
        if derived != base && !self.has_class(derived) {
            push(&mut self.assertions, MISSING_CLASS)?;
            (self.on_assert)(&MISSING_CLASS)?;
            return Ok(false);
        }
        self.is_of_type(derived, base)
    }
    pub fn rebuild(&mut self) -> PropertiesResult<()> {
        let mut keys = Vec::new();
        reserve(&mut keys, self.classes.len())?;
        keys.extend(self.classes.keys());
        for ty in keys {
            let desc = self.get_class(ty)?;
            desc.all_properties.clear();
            desc.display_order.clear();
            let mut props = Vec::new();
            let mut display = OrderedMap::new();
            self.class(ty)?.collect_props_recur(
                self,
                &mut props,
                &mut OrderedMap::new(),
                &mut display,
                &mut OrderedMap::new(),
                &mut Vec::new(),
            )?;
            props.sort_unstable();
            let desc = self.get_class(ty)?;
            desc.all_properties = props;
            desc.display_order = display;
            let mut groups = Vec::new();
            self.class(ty)?
                .collect_groups(self, &mut groups, &mut Vec::new())?;
            self.get_class(ty)?.group_display_order = groups;
        }
        self.dirty = false;
        Ok(())
    }
    pub fn get_all_classes(&mut self) -> PropertiesResult<Vec<ClassInfo>> {
        // No rebuild here: source exposes stale properties and inserts missing class names.
        let mut out = Vec::new();
        reserve(&mut out, self.classes.len())?;
        for (ty, desc) in self.classes.iter() {
            if !self.class_names.contains_key(&ty) {
                self.class_names.insert(ty, WxString::new())?;
            }
            let name = self
                .class_names
                .get(&ty)
                .ok_or(PropertiesError::Undefined {
                    upstream: "class name invariant",
                })?;
            push(
                &mut out,
                ClassInfo {
                    name: string(name)?,
                    type_id: ty,
                    properties: copy(&desc.all_properties)?,
                },
            )?;
        }
        Ok(out)
    }
    pub fn property_changed(
        &mut self,
        object: Option<InspectableId>,
        property: Option<PropertyId>,
        context: &dyn InspectableContext,
    ) -> PropertiesResult<()> {
        let object_id = object.ok_or(PropertiesError::Undefined {
            upstream: "TYPE_HASH(*null INSPECTABLE)",
        })?;
        let ty = context.type_of(object_id)?;
        self.get_class(ty)?;
        self.call_listeners(ty, object, property)?;
        // C++ reads m_bases only after class listeners return. A listener can add a base,
        // and that new direct base must be notified by this SAME PropertyChanged call.
        let bases = copy(&self.get_class(ty)?.bases)?;
        push(&mut self.active_bases, ty)?;
        let result = (|| {
            for base in bases {
                self.call_listeners(base, object, property)?;
            }
            Ok(())
        })();
        self.active_bases.pop();
        result
    }
    fn call_listeners(
        &mut self,
        ty: TypeId,
        object: Option<InspectableId>,
        property: Option<PropertyId>,
    ) -> PropertiesResult<()> {
        if self.active_listeners.len() >= 256 {
            return Err(PropertiesError::Alloc {
                upstream: "listener recursion stack",
            });
        }
        let count = self.listeners.get(&ty).map(Vec::len).unwrap_or(0);
        push(&mut self.active_listeners, ty)?;
        let result = (|| {
            for index in 0..count {
                let listener = self.listeners.get(&ty).and_then(|v| v.get(index)).ok_or(
                    PropertiesError::Undefined {
                        upstream: "invalidated listener iterator",
                    },
                )?;
                let context = match &listener.1 {
                    Listener::Empty => {
                        return Err(PropertiesError::Exception {
                            kind: "bad_function_call",
                            message: "bad_function_call",
                        })
                    }
                    Listener::Simple(listener) => {
                        listener(object, property, self.managed_commit);
                        None
                    }
                    Listener::Context(listener) => Some(Rc::clone(listener)),
                };
                if let Some(listener) = context {
                    listener(self, object, property, self.managed_commit)?;
                }
            }
            Ok(())
        })();
        self.active_listeners.pop();
        result
    }
    pub fn register_listener(
        &mut self,
        ty: TypeId,
        listener: PropertyListener,
    ) -> PropertiesResult<PropertyListenerSubscription> {
        self.register_listener_impl(ty, Listener::Simple(listener))
    }
    pub fn register_empty_listener(
        &mut self,
        ty: TypeId,
    ) -> PropertiesResult<PropertyListenerSubscription> {
        self.register_listener_impl(ty, Listener::Empty)
    }
    pub fn register_context_listener(
        &mut self,
        ty: TypeId,
        listener: ContextListener,
    ) -> PropertiesResult<PropertyListenerSubscription> {
        self.register_listener_impl(ty, Listener::Context(listener))
    }
    fn register_listener_impl(
        &mut self,
        ty: TypeId,
        listener: Listener,
    ) -> PropertiesResult<PropertyListenerSubscription> {
        if self.active_listeners.contains(&ty) {
            return undefined("listener insertion invalidates active iterator");
        }
        self.next_listener_handle = self.next_listener_handle.wrapping_add(1);
        let handle = self.next_listener_handle;
        if !self.listeners.contains_key(&ty) {
            self.listeners.insert(ty, Vec::new())?;
        }
        let list = self
            .listeners
            .get_mut(&ty)
            .ok_or(PropertiesError::Undefined {
                upstream: "listener invariant",
            })?;
        push(list, (handle, listener))?;
        Ok(PropertyListenerSubscription::with_handle(ty, handle))
    }
    pub fn unregister_listener(
        &mut self,
        ty: TypeId,
        handle: PropertyListenerHandle,
    ) -> PropertiesResult<()> {
        if self.active_listeners.contains(&ty)
            && self
                .listeners
                .get(&ty)
                .is_some_and(|v| v.iter().any(|(h, _)| *h == handle))
        {
            return undefined("listener erasure invalidates active iterator");
        }
        if let Some(list) = self.listeners.get_mut(&ty) {
            list.retain(|(h, _)| *h != handle);
        }
        Ok(())
    }
    pub fn get_class(&mut self, ty: TypeId) -> PropertiesResult<&mut ClassDesc> {
        if !self.classes.contains_key(&ty) {
            self.classes.insert(ty, ClassDesc::new(ty)?)?;
        }
        self.classes.get_mut(&ty).ok_or(PropertiesError::Undefined {
            upstream: "class invariant",
        })
    }
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
    pub fn managed_commit(&self) -> Option<CommitId> {
        self.managed_commit
    }
    pub fn next_listener_handle(&self) -> PropertyListenerHandle {
        self.next_listener_handle
    }
    pub fn class_name_count(&self) -> usize {
        self.class_names.len()
    }
    pub fn class_count(&self) -> usize {
        self.classes.len()
    }
    pub fn has_class(&self, ty: TypeId) -> bool {
        self.classes.contains_key(&ty)
    }
    pub fn listener_type_count(&self) -> usize {
        self.listeners.len()
    }
    pub fn property_count(&self) -> usize {
        self.properties.len()
    }
}
impl Drop for PropertyManager {
    fn drop(&mut self) {
        // The default C++ destructor destroys members in reverse declaration order. The
        // maps destroy descending keys; unordered classes follow their node chain. Property
        // identities live in the host arena, so release class ownership at this exact point.
        self.listeners.clear();
        for (_, class) in self.classes.iter_mut() {
            class.writeability_overrides.clear();
            class.availability_overrides.clear();
            class.type_casts.clear();
            for (_, id) in class.own_properties.iter().rev() {
                self.properties.remove(id);
            }
            class.own_properties.clear();
        }
    }
}

const MISSING_CLASS: Assertion = Assertion {
    file: "common/properties/property_mgr.cpp",
    line: 317,
    function: "IsOfType",
    condition: "\"derived != m_classes.end()\"",
    message: "",
};
fn names_equal(a: &WxString, b: &WxString) -> PropertiesResult<bool> {
    // wxString::CmpNoCase compares every NUL-delimited chunk, including
    // suffixes and total lengths; these are wxStrings, not C strings.
    let a = a.units();
    let b = b.units();
    if a.iter().chain(b).any(|u| !(0..128).contains(u)) {
        // UNPORTED(include.properties.application.ui.p001): wxString::CmpNoCase locale service.
        return crate::unported(
            "wxString::CmpNoCase(const wxString&) const",
            crate::wx_any::WX_INTERNALS_UNIT,
        );
    }
    Ok(a.iter()
        .map(|u| if (65..=90).contains(u) { *u + 32 } else { *u })
        .eq(b
            .iter()
            .map(|u| if (65..=90).contains(u) { *u + 32 } else { *u })))
}
pub struct PropertyCommitHandler {
    owns_commit: bool,
}
impl PropertyCommitHandler {
    pub fn new(manager: &mut PropertyManager, commit: Option<CommitId>) -> PropertiesResult<Self> {
        if manager.managed_commit.is_some() {
            return Err(PropertiesError::Exception {
                kind: "runtime_error",
                message: "Can't have more than one managed commit at a time!",
            });
        }
        manager.managed_commit = commit;
        Ok(Self { owns_commit: true })
    }
    pub fn destroy(self, manager: &mut PropertyManager) -> PropertiesResult<()> {
        manager.assert(
            manager.managed_commit.is_some(),
            516,
            "~PROPERTY_COMMIT_HANDLER",
            "PROPERTY_MANAGER::Instance().m_managedCommit != nullptr",
            "Something went wrong: m_managedCommit already null!",
        )?;
        if self.owns_commit {
            manager.managed_commit = None;
        }
        Ok(())
    }
    pub fn owns_commit(&self) -> bool {
        self.owns_commit
    }
}
#[derive(Debug, PartialEq, Eq)]
#[must_use = "call destroy with the host registry to unregister"]
pub struct PropertyListenerSubscription {
    type_id: TypeId,
    handle: PropertyListenerHandle,
}
impl Default for PropertyListenerSubscription {
    fn default() -> Self {
        Self::new()
    }
}
impl PropertyListenerSubscription {
    pub const fn new() -> Self {
        Self {
            type_id: 0,
            handle: 0,
        }
    }
    pub const fn with_handle(type_id: TypeId, handle: PropertyListenerHandle) -> Self {
        Self { type_id, handle }
    }
    pub fn move_from(other: &mut Self) -> Self {
        let result = Self::with_handle(other.type_id, other.handle);
        other.handle = 0;
        result
    }
    pub fn move_assign(
        &mut self,
        other: &mut Self,
        manager: &mut PropertyManager,
    ) -> PropertiesResult<()> {
        self.reset(manager)?;
        self.type_id = other.type_id;
        self.handle = other.handle;
        other.handle = 0;
        Ok(())
    }
    pub fn move_assign_self(&mut self, _manager: &mut PropertyManager) -> PropertiesResult<()> {
        Ok(())
    }
    pub fn reset(&mut self, manager: &mut PropertyManager) -> PropertiesResult<()> {
        if self.handle != 0 {
            manager.unregister_listener(self.type_id, self.handle)?;
            self.handle = 0;
        }
        Ok(())
    }
    pub fn destroy(mut self, manager: &mut PropertyManager) -> PropertiesResult<()> {
        self.reset(manager)
    }
    pub fn type_id(&self) -> TypeId {
        self.type_id
    }
    pub fn handle(&self) -> PropertyListenerHandle {
        self.handle
    }
}
impl KicadType for PropertyManager {
    const TYPE_INFO_NAME: &'static str = "16PROPERTY_MANAGER";
}
impl KicadType for ClassInfo {
    const TYPE_INFO_NAME: &'static str = "N16PROPERTY_MANAGER10CLASS_INFOE";
}
impl KicadType for PropertyCommitHandler {
    const TYPE_INFO_NAME: &'static str = "23PROPERTY_COMMIT_HANDLER";
}
impl KicadType for PropertyListenerSubscription {
    const TYPE_INFO_NAME: &'static str = "30PROPERTY_LISTENER_SUBSCRIPTION";
}
pub const DEFERRAL_UNIT: &str = PROPERTIES_CPP_UNIT;
