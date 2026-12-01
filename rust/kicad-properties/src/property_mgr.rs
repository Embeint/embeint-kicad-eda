// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/properties/property_mgr.h`: `PROPERTY_MANAGER`, `PROPERTY_COMMIT_HANDLER` and
//! `PROPERTY_LISTENER_SUBSCRIPTION`.
//!
//! # Ported bodies
//!
//! The header defines `PROPERTY_MANAGER::Instance()`, the private constructor, the non-const
//! `TypeCast` (which forwards to the const one) and `PROPERTY_LISTENER_SUBSCRIPTION`'s default,
//! value and move constructors. Every other member is declared here and defined in
//! `common/properties/property_mgr.cpp` (unit [`PROPERTIES_CPP_UNIT`]); its Rust method
//! returns [`crate::PropertiesError::Unported`] naming that unit and the C++ symbol.
//!
//! # Rust shape of the type registry
//!
//! `PROPERTY_MANAGER` describes classes at run time: each class registered by
//! `TYPE_HASH( T )` ([`TypeId`]) has a `CLASS_DESC` with its bases, its own properties, type
//! converters, masks and availability overrides, and the manager rebuilds each class's full
//! property list from its bases. The port keeps that data model and replaces what Rust cannot
//! express directly:
//!
//! - **The singleton.** `Instance()` is a function-local static. A portable crate holds no
//!   global state, so the host owns one [`PropertyManagerSlot`]; [`PropertyManagerSlot::instance`]
//!   constructs the manager on the first call and returns the same manager afterwards, which
//!   is what the function-local static observably does. Code that calls `Instance()` in C++
//!   takes `&PropertyManager` or `&mut PropertyManager` instead.
//! - **Type identity.** `TYPE_ID` is the reference's `typeid( T ).hash_code()`
//!   ([`crate::type_id`]); a Rust type standing for a C++ class implements
//!   [`KicadType`] with the class's type-info name, so `TYPE_HASH( T )` is
//!   [`type_hash::<T>()`](crate::type_id::type_hash) and gives the reference's values.
//! - **Hierarchy.** `CLASS_DESC::m_bases` is a vector of `std::reference_wrapper<CLASS_DESC>`
//!   into the manager's own map. Rust keeps the bases' [`TypeId`]s, in the same order, and
//!   resolves them through the manager's map.
//! - **Properties.** A `PROPERTY_BASE` is owned by its class (`m_ownProperties`) and referred
//!   to by `PROPERTY_BASE*` everywhere else (`m_allProperties`, `m_displayOrder`, listeners).
//!   Rust gives the manager an arena of owned properties and uses [`PropertyId`] as the
//!   pointer. The reference orders `m_displayOrder` (a `std::map<PROPERTY_BASE*, int>`) and
//!   sorts `m_allProperties` by pointer value, so their order is the order of heap addresses;
//!   a later unit must decide how `PropertyId` allocation reproduces it.
//! - **Casts.** `TypeCast` converts a `void*` between the bases of a multiply inherited class
//!   by a registered `TYPE_CAST_BASE`. Rust objects are not addressed through `void*`, so the
//!   object is a host identity handle ([`ObjectRef`], null is `None`) and a converter maps one
//!   handle to another ([`TypeCastBase`]).
//! - **Maps.** `m_classNames` and `m_classes` are `std::unordered_map<TYPE_ID, ...>`. Their
//!   iteration order (which `GetAllClasses` and `Rebuild` expose) is that of libstdc++'s
//!   buckets under the identity `std::hash<size_t>`; the unit porting those members must model
//!   it. Here they are ordered maps, which this unit never iterates.
//! - **Callbacks.** `PROPERTY_LISTENER` and the availability functors are boxed closures over
//!   the handles.
//!
//! `PROPERTY_BASE` and `TYPE_CAST_BASE` are only forward-declared in the header; they are the
//! placeholder traits [`PropertyBase`] and [`TypeCastBase`] until
//! `include/properties/property.h` is ported.

use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use crate::type_id::{KicadType, TypeId};
use crate::{unported_cpp, PropertiesResult, WxString, PROPERTIES_CPP_UNIT};

/// `PROPERTY_LISTENER_HANDLE`: `std::size_t` on the reference (`u64`).
pub type PropertyListenerHandle = u64;

/// A `PROPERTY_BASE*` the manager owns: an index into its property arena.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PropertyId(pub u64);

/// A non-null `void*` / `const void*` passed to `TypeCast`: a host identity handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectRef(pub u64);

/// A non-null `INSPECTABLE*`: a host identity handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InspectableId(pub u64);

/// A non-null `COMMIT*`: a host identity handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommitId(pub u64);

/// `class PROPERTY_BASE;` (forward declaration). Defined by `include/properties/property.h`.
pub trait PropertyBase {}

/// `class TYPE_CAST_BASE;` (forward declaration). Defined by `include/properties/property.h`.
pub trait TypeCastBase {}

/// `PROPERTY_LISTENER`: `std::function<void( INSPECTABLE*, PROPERTY_BASE*, COMMIT* )>`.
pub type PropertyListener =
    Box<dyn Fn(Option<InspectableId>, Option<PropertyId>, Option<CommitId>)>;

/// The availability and writeability override functors, `std::function<bool( INSPECTABLE* )>`.
pub type InspectablePredicate = Box<dyn Fn(Option<InspectableId>) -> bool>;

/// A `( TYPE_ID, wxString )` key of the mask, override and replacement sets.
pub type BaseProperty = (TypeId, WxString);

/// `PROPERTY_MANAGER::CLASS_INFO`.
#[derive(Debug, Default, PartialEq)]
pub struct ClassInfo {
    pub name: WxString,
    pub type_id: TypeId,
    pub properties: Vec<PropertyId>,
}

/// `PROPERTY_MANAGER::CLASS_DESC`, the private per-class metadata. Its constructor,
/// destructor, move constructor, `rebuild` and `collectPropsRecur` are defined in
/// `property_mgr.cpp`.
pub struct ClassDesc {
    /// `m_id`.
    id: TypeId,
    /// `m_bases`, by type.
    bases: Vec<TypeId>,
    /// `m_ownProperties`.
    own_properties: BTreeMap<WxString, PropertyId>,
    /// `m_typeCasts`.
    type_casts: BTreeMap<TypeId, Box<dyn TypeCastBase>>,
    /// `m_maskedBaseProperties`.
    masked_base_properties: BTreeSet<BaseProperty>,
    /// `m_availabilityOverrides`.
    availability_overrides: BTreeMap<BaseProperty, InspectablePredicate>,
    /// `m_writeabilityOverrides`.
    writeability_overrides: BTreeMap<BaseProperty, InspectablePredicate>,
    /// `m_allProperties`.
    all_properties: Vec<PropertyId>,
    /// `m_displayOrder`.
    display_order: BTreeMap<PropertyId, i32>,
    /// `m_groupDisplayOrder`.
    group_display_order: Vec<WxString>,
    /// `m_ownDisplayOrder`.
    own_display_order: Vec<PropertyId>,
    /// `m_groups`.
    groups: BTreeSet<WxString>,
    /// `m_replaced`.
    replaced: BTreeSet<BaseProperty>,
}

impl ClassDesc {
    /// `CLASS_DESC( TYPE_ID aId )`. Deferred.
    pub fn new(_id: TypeId) -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::CLASS_DESC::CLASS_DESC
        unported_cpp("PROPERTY_MANAGER::CLASS_DESC::CLASS_DESC(TYPE_ID)")
    }

    /// `rebuild()`. Deferred.
    pub fn rebuild(&mut self) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::CLASS_DESC::rebuild
        unported_cpp("PROPERTY_MANAGER::CLASS_DESC::rebuild()")
    }

    /// `collectPropsRecur( aResult, aReplaced, aDisplayOrder, aMasked )`. Deferred.
    pub fn collect_props_recur(
        &self,
        _result: &mut Vec<PropertyId>,
        _replaced: &mut BTreeSet<BaseProperty>,
        _display_order: &mut BTreeMap<PropertyId, i32>,
        _masked: &mut BTreeSet<BaseProperty>,
    ) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::CLASS_DESC::collectPropsRecur
        unported_cpp("PROPERTY_MANAGER::CLASS_DESC::collectPropsRecur(...) const")
    }

    /// `m_id`.
    pub fn id(&self) -> TypeId {
        self.id
    }

    /// The members, for the unit that ports the constructor and `rebuild` (no body here reads
    /// them).
    #[allow(clippy::type_complexity)]
    pub fn members(
        &self,
    ) -> (
        &[TypeId],
        &BTreeMap<WxString, PropertyId>,
        &BTreeMap<TypeId, Box<dyn TypeCastBase>>,
        &BTreeSet<BaseProperty>,
        &BTreeMap<BaseProperty, InspectablePredicate>,
        &BTreeMap<BaseProperty, InspectablePredicate>,
        &[PropertyId],
        &BTreeMap<PropertyId, i32>,
        &[WxString],
        &[PropertyId],
        &BTreeSet<WxString>,
        &BTreeSet<BaseProperty>,
    ) {
        (
            &self.bases,
            &self.own_properties,
            &self.type_casts,
            &self.masked_base_properties,
            &self.availability_overrides,
            &self.writeability_overrides,
            &self.all_properties,
            &self.display_order,
            &self.group_display_order,
            &self.own_display_order,
            &self.groups,
            &self.replaced,
        )
    }
}

/// `PROPERTY_MANAGER`.
pub struct PropertyManager {
    /// `m_classNames`.
    class_names: BTreeMap<TypeId, WxString>,
    /// `m_classes`.
    classes: BTreeMap<TypeId, ClassDesc>,
    /// The owner of every property a `CLASS_DESC` owns, indexed by [`PropertyId`].
    properties: Vec<Box<dyn PropertyBase>>,
    /// `m_dirty`.
    dirty: bool,
    /// `m_listeners`.
    listeners: BTreeMap<TypeId, Vec<(PropertyListenerHandle, PropertyListener)>>,
    /// `m_nextListenerHandle`.
    next_listener_handle: PropertyListenerHandle,
    /// `m_managedCommit`.
    managed_commit: Option<CommitId>,
}

/// The storage of the `Instance()` function-local static, owned by the host.
#[derive(Default)]
pub struct PropertyManagerSlot {
    manager: Option<PropertyManager>,
}

impl PropertyManagerSlot {
    /// Storage that has not constructed its manager yet.
    pub const fn new() -> Self {
        Self { manager: None }
    }

    /// `static PROPERTY_MANAGER& Instance()`: `static PROPERTY_MANAGER pm; return pm;`. The
    /// first call constructs the manager; every call returns the same one.
    pub fn instance(&mut self) -> &mut PropertyManager {
        self.manager.get_or_insert_with(PropertyManager::new)
    }

    /// Whether `Instance()` has constructed the manager.
    pub fn is_constructed(&self) -> bool {
        self.manager.is_some()
    }
}

impl PropertyManager {
    /// The private `PROPERTY_MANAGER()`: `m_dirty( false )`, `m_managedCommit( nullptr )`,
    /// `m_nextListenerHandle = 0` and empty maps.
    fn new() -> Self {
        Self {
            class_names: BTreeMap::new(),
            classes: BTreeMap::new(),
            properties: Vec::new(),
            dirty: false,
            listeners: BTreeMap::new(),
            next_listener_handle: 0,
            managed_commit: None,
        }
    }

    /// `RegisterType( aType, aName )`. Deferred.
    pub fn register_type(&mut self, _type: TypeId, _name: &WxString) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::RegisterType
        unported_cpp("PROPERTY_MANAGER::RegisterType(TYPE_ID, const wxString&)")
    }

    /// `GetProperty( TYPE_ID, const wxString& ) const`. Deferred.
    pub fn get_property(
        &self,
        _type: TypeId,
        _property: &WxString,
    ) -> PropertiesResult<Option<PropertyId>> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::GetProperty
        unported_cpp("PROPERTY_MANAGER::GetProperty(TYPE_ID, const wxString&) const")
    }

    /// `GetProperty( const INSPECTABLE*, const wxString& ) const`. Deferred.
    pub fn get_object_property(
        &self,
        _object: Option<InspectableId>,
        _property: &WxString,
    ) -> PropertiesResult<Option<PropertyId>> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::GetProperty
        unported_cpp("PROPERTY_MANAGER::GetProperty(const INSPECTABLE*, const wxString&) const")
    }

    /// `GetProperties( TYPE_ID ) const`. Deferred.
    pub fn get_properties(&self, _type: TypeId) -> PropertiesResult<&[PropertyId]> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::GetProperties
        unported_cpp("PROPERTY_MANAGER::GetProperties(TYPE_ID) const")
    }

    /// `GetProperties( const INSPECTABLE* ) const`. Deferred.
    pub fn get_object_properties(
        &self,
        _object: Option<InspectableId>,
    ) -> PropertiesResult<Vec<PropertyId>> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::GetProperties
        unported_cpp("PROPERTY_MANAGER::GetProperties(const INSPECTABLE*) const")
    }

    /// `GetCommonDynamicProperties( aObjects ) const`. Deferred.
    pub fn get_common_dynamic_properties(
        &self,
        _objects: &[Option<InspectableId>],
    ) -> PropertiesResult<Vec<PropertyId>> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::GetCommonDynamicProperties
        unported_cpp("PROPERTY_MANAGER::GetCommonDynamicProperties(const std::vector<const INSPECTABLE*>&) const")
    }

    /// `GetDisplayOrder( TYPE_ID ) const`. Deferred.
    pub fn get_display_order(&self, _type: TypeId) -> PropertiesResult<&BTreeMap<PropertyId, i32>> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::GetDisplayOrder
        unported_cpp("PROPERTY_MANAGER::GetDisplayOrder(TYPE_ID) const")
    }

    /// `GetGroupDisplayOrder( TYPE_ID ) const`. Deferred.
    pub fn get_group_display_order(&self, _type: TypeId) -> PropertiesResult<&[WxString]> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::GetGroupDisplayOrder
        unported_cpp("PROPERTY_MANAGER::GetGroupDisplayOrder(TYPE_ID) const")
    }

    /// `const void* TypeCast( const void* aSource, TYPE_ID aBase, TYPE_ID aTarget ) const`.
    /// Deferred.
    pub fn type_cast(
        &self,
        _source: Option<ObjectRef>,
        _base: TypeId,
        _target: TypeId,
    ) -> PropertiesResult<Option<ObjectRef>> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::TypeCast
        unported_cpp("PROPERTY_MANAGER::TypeCast(const void*, TYPE_ID, TYPE_ID) const")
    }

    /// `void* TypeCast( void* aSource, TYPE_ID aBase, TYPE_ID aTarget ) const`:
    /// `return const_cast<void*>( TypeCast( (const void*) aSource, aBase, aTarget ) );`.
    pub fn type_cast_mut(
        &self,
        source: Option<ObjectRef>,
        base: TypeId,
        target: TypeId,
    ) -> PropertiesResult<Option<ObjectRef>> {
        self.type_cast(source, base, target)
    }

    /// `AddProperty( aProperty, aGroup = wxEmptyString )`: takes ownership. Deferred.
    pub fn add_property(
        &mut self,
        _property: Box<dyn PropertyBase>,
        _group: &WxString,
    ) -> PropertiesResult<PropertyId> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::AddProperty
        unported_cpp("PROPERTY_MANAGER::AddProperty(PROPERTY_BASE*, const wxString&)")
    }

    /// `ReplaceProperty( aBase, aName, aNew, aGroup = wxEmptyString )`. Deferred.
    pub fn replace_property(
        &mut self,
        _base: TypeId,
        _name: &WxString,
        _new: Box<dyn PropertyBase>,
        _group: &WxString,
    ) -> PropertiesResult<PropertyId> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::ReplaceProperty
        unported_cpp("PROPERTY_MANAGER::ReplaceProperty(size_t, const wxString&, PROPERTY_BASE*, const wxString&)")
    }

    /// `AddTypeCast( aCast )`: takes ownership. Deferred.
    pub fn add_type_cast(&mut self, _cast: Box<dyn TypeCastBase>) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::AddTypeCast
        unported_cpp("PROPERTY_MANAGER::AddTypeCast(TYPE_CAST_BASE*)")
    }

    /// `InheritsAfter( aDerived, aBase )`. Deferred.
    pub fn inherits_after(&mut self, _derived: TypeId, _base: TypeId) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::InheritsAfter
        unported_cpp("PROPERTY_MANAGER::InheritsAfter(TYPE_ID, TYPE_ID)")
    }

    /// `Mask( aDerived, aBase, aName )`. Deferred.
    pub fn mask(
        &mut self,
        _derived: TypeId,
        _base: TypeId,
        _name: &WxString,
    ) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::Mask
        unported_cpp("PROPERTY_MANAGER::Mask(TYPE_ID, TYPE_ID, const wxString&)")
    }

    /// `OverrideAvailability( aDerived, aBase, aName, aFunc )`. Deferred.
    pub fn override_availability(
        &mut self,
        _derived: TypeId,
        _base: TypeId,
        _name: &WxString,
        _func: InspectablePredicate,
    ) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::OverrideAvailability
        unported_cpp("PROPERTY_MANAGER::OverrideAvailability(TYPE_ID, TYPE_ID, const wxString&, std::function<bool(INSPECTABLE*)>)")
    }

    /// `OverrideWriteability( aDerived, aBase, aName, aFunc )`. Deferred.
    pub fn override_writeability(
        &mut self,
        _derived: TypeId,
        _base: TypeId,
        _name: &WxString,
        _func: InspectablePredicate,
    ) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::OverrideWriteability
        unported_cpp("PROPERTY_MANAGER::OverrideWriteability(TYPE_ID, TYPE_ID, const wxString&, std::function<bool(INSPECTABLE*)>)")
    }

    /// `IsAvailableFor( aItemClass, aProp, aItem )`. Deferred.
    pub fn is_available_for(
        &mut self,
        _item_class: TypeId,
        _property: Option<PropertyId>,
        _item: Option<InspectableId>,
    ) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::IsAvailableFor
        unported_cpp("PROPERTY_MANAGER::IsAvailableFor(TYPE_ID, PROPERTY_BASE*, INSPECTABLE*)")
    }

    /// `IsWriteableFor( aItemClass, aProp, aItem )`. Deferred.
    pub fn is_writeable_for(
        &mut self,
        _item_class: TypeId,
        _property: Option<PropertyId>,
        _item: Option<InspectableId>,
    ) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::IsWriteableFor
        unported_cpp("PROPERTY_MANAGER::IsWriteableFor(TYPE_ID, PROPERTY_BASE*, INSPECTABLE*)")
    }

    /// `IsOfType( aDerived, aBase ) const`. Deferred.
    pub fn is_of_type(&self, _derived: TypeId, _base: TypeId) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::IsOfType
        unported_cpp("PROPERTY_MANAGER::IsOfType(TYPE_ID, TYPE_ID) const")
    }

    /// `Rebuild()`. Deferred.
    pub fn rebuild(&mut self) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::Rebuild
        unported_cpp("PROPERTY_MANAGER::Rebuild()")
    }

    /// `GetAllClasses()`. Deferred.
    pub fn get_all_classes(&mut self) -> PropertiesResult<Vec<ClassInfo>> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::GetAllClasses
        unported_cpp("PROPERTY_MANAGER::GetAllClasses()")
    }

    /// `PropertyChanged( aObject, aProperty )`. Deferred.
    pub fn property_changed(
        &mut self,
        _object: Option<InspectableId>,
        _property: Option<PropertyId>,
    ) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::PropertyChanged
        unported_cpp("PROPERTY_MANAGER::PropertyChanged(INSPECTABLE*, PROPERTY_BASE*)")
    }

    /// `RegisterListener( aType, aListenerFunc )`. Deferred.
    pub fn register_listener(
        &mut self,
        _type: TypeId,
        _listener: PropertyListener,
    ) -> PropertiesResult<PropertyListenerSubscription> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::RegisterListener
        unported_cpp("PROPERTY_MANAGER::RegisterListener(TYPE_ID, PROPERTY_LISTENER)")
    }

    /// `UnregisterListener( aType, aHandle )`. Deferred.
    pub fn unregister_listener(
        &mut self,
        _type: TypeId,
        _handle: PropertyListenerHandle,
    ) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::UnregisterListener
        unported_cpp("PROPERTY_MANAGER::UnregisterListener(TYPE_ID, PROPERTY_LISTENER_HANDLE)")
    }

    /// The private `getClass( aTypeId )`. Deferred.
    pub fn get_class(&mut self, _type: TypeId) -> PropertiesResult<&mut ClassDesc> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_MANAGER::getClass
        unported_cpp("PROPERTY_MANAGER::getClass(TYPE_ID)")
    }

    // Read-only views of the private state, for observation (no C++ counterpart).

    /// `m_dirty`.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// `m_managedCommit` (null is `None`).
    pub fn managed_commit(&self) -> Option<CommitId> {
        self.managed_commit
    }

    /// `m_nextListenerHandle`.
    pub fn next_listener_handle(&self) -> PropertyListenerHandle {
        self.next_listener_handle
    }

    /// `m_classNames.size()`.
    pub fn class_name_count(&self) -> usize {
        self.class_names.len()
    }

    /// `m_classes.size()`.
    pub fn class_count(&self) -> usize {
        self.classes.len()
    }

    /// `m_classes.count( aType ) != 0`: whether `aType` has a class description (the lookup
    /// `TypeCast` makes first).
    pub fn has_class(&self, type_id: TypeId) -> bool {
        self.classes.contains_key(&type_id)
    }

    /// `m_listeners.size()`.
    pub fn listener_type_count(&self) -> usize {
        self.listeners.len()
    }

    /// The number of properties the manager owns.
    pub fn property_count(&self) -> usize {
        self.properties.len()
    }
}

/// `PROPERTY_COMMIT_HANDLER`: makes a commit the managed commit for its lifetime. Its
/// constructor and destructor are defined in `property_mgr.cpp`.
pub struct PropertyCommitHandler {
    /// `m_ownsCommit`.
    owns_commit: bool,
}

impl PropertyCommitHandler {
    /// `PROPERTY_COMMIT_HANDLER( COMMIT* aCommit )`. Deferred.
    pub fn new(
        _manager: &mut PropertyManager,
        _commit: Option<CommitId>,
    ) -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_COMMIT_HANDLER::PROPERTY_COMMIT_HANDLER
        unported_cpp("PROPERTY_COMMIT_HANDLER::PROPERTY_COMMIT_HANDLER(COMMIT*)")
    }

    /// `~PROPERTY_COMMIT_HANDLER()`. Deferred.
    pub fn destroy(self, _manager: &mut PropertyManager) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_COMMIT_HANDLER::~PROPERTY_COMMIT_HANDLER
        unported_cpp("PROPERTY_COMMIT_HANDLER::~PROPERTY_COMMIT_HANDLER()")
    }

    /// `m_ownsCommit`.
    pub fn owns_commit(&self) -> bool {
        self.owns_commit
    }
}

/// `PROPERTY_LISTENER_SUBSCRIPTION`: a move-only registration of one listener.
///
/// The destructor, the move assignment and `reset()` are defined in `property_mgr.cpp` and
/// reach `PROPERTY_MANAGER::UnregisterListener`; here they take the manager explicitly and are
/// deferred. A Rust value dropped without [`Self::destroy`] is a subscription the reference
/// never destroys (its listener stays registered); dropping is not the C++ destructor.
#[derive(Debug, PartialEq, Eq)]
#[must_use = "dropping a subscription does not unregister it; call destroy"]
pub struct PropertyListenerSubscription {
    /// `m_type`.
    type_id: TypeId,
    /// `m_handle`.
    handle: PropertyListenerHandle,
}

impl Default for PropertyListenerSubscription {
    fn default() -> Self {
        Self::new()
    }
}

impl PropertyListenerSubscription {
    /// `PROPERTY_LISTENER_SUBSCRIPTION() = default`: `m_type = 0`, `m_handle = 0`.
    pub const fn new() -> Self {
        Self {
            type_id: 0,
            handle: 0,
        }
    }

    /// `PROPERTY_LISTENER_SUBSCRIPTION( TYPE_ID aType, PROPERTY_LISTENER_HANDLE aHandle )`.
    pub const fn with_handle(type_id: TypeId, handle: PropertyListenerHandle) -> Self {
        Self { type_id, handle }
    }

    /// `PROPERTY_LISTENER_SUBSCRIPTION( PROPERTY_LISTENER_SUBSCRIPTION&& aOther )`: copies the
    /// type and handle and clears `aOther.m_handle` (not its `m_type`).
    pub fn move_from(other: &mut Self) -> Self {
        let moved = Self {
            type_id: other.type_id,
            handle: other.handle,
        };
        other.handle = 0;
        moved
    }

    /// `operator=( PROPERTY_LISTENER_SUBSCRIPTION&& aOther )`. Deferred.
    pub fn move_assign(
        &mut self,
        _other: &mut Self,
        _manager: &mut PropertyManager,
    ) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_LISTENER_SUBSCRIPTION::operator=
        unported_cpp("PROPERTY_LISTENER_SUBSCRIPTION::operator=(PROPERTY_LISTENER_SUBSCRIPTION&&)")
    }

    /// `operator=( std::move( *this ) )`, which Rust's borrows cannot express as
    /// [`Self::move_assign`]. Deferred.
    pub fn move_assign_self(&mut self, _manager: &mut PropertyManager) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_LISTENER_SUBSCRIPTION::operator=
        unported_cpp("PROPERTY_LISTENER_SUBSCRIPTION::operator=(PROPERTY_LISTENER_SUBSCRIPTION&&)")
    }

    /// `reset()`. Deferred.
    pub fn reset(&mut self, _manager: &mut PropertyManager) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_LISTENER_SUBSCRIPTION::reset
        unported_cpp("PROPERTY_LISTENER_SUBSCRIPTION::reset()")
    }

    /// `~PROPERTY_LISTENER_SUBSCRIPTION()`. Deferred.
    pub fn destroy(self, _manager: &mut PropertyManager) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p002): PROPERTY_LISTENER_SUBSCRIPTION::~PROPERTY_LISTENER_SUBSCRIPTION
        unported_cpp("PROPERTY_LISTENER_SUBSCRIPTION::~PROPERTY_LISTENER_SUBSCRIPTION()")
    }

    /// `m_type`.
    pub fn type_id(&self) -> TypeId {
        self.type_id
    }

    /// `m_handle`.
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

/// The owner of every deferral in this module.
pub const DEFERRAL_UNIT: &str = PROPERTIES_CPP_UNIT;
