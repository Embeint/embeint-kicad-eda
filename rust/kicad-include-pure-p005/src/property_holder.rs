// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/property_holder.h`: `PROPERTY_HOLDER`, a string-keyed store of `std::any` values,
//! and `PROPERTY_MIXIN`, which adds one to a class.
//!
//! Every member is inline and ported here:
//!
//! - `m_magic` holds `MAGIC_VALUE` from every constructor; the destructor overwrites it with
//!   `0xDEADBEEFDEADBEEF` ([`Drop`]). `IsValid()` compares it, and every member returns its
//!   "invalid" result first when it differs. A live holder is always valid; reading `m_magic`
//!   after the destructor, or through a pointer to something that is not a holder, is
//!   undefined, so the port's `SafeCast` takes a live holder or none.
//! - `m_properties` is a libstdc++ `std::unordered_map<std::string, std::any>`
//!   ([`UnorderedMap`]): `GetKeys()` lists the keys in its iteration order.
//! - `SetProperty( key, T&& )` is `m_properties[aKey] = std::forward<T>( aValue )` ([`AnyAssign`]):
//!   a `std::any` argument replaces the stored `std::any`, any other value is stored as its
//!   decayed type.
//! - `GetProperty<T>` is `std::any_cast<T>( const any& )`, whose `std::bad_any_cast` becomes
//!   `std::nullopt` ([`any_cast_ref`]).
//! - Copies of the value type, as GCC 13.3 compiles the header (C++20): `SetProperty` with an
//!   rvalue moves it into the `std::any` (no copy; the port takes the value by move, so an
//!   lvalue argument's copy is the caller's `copy()`). `GetProperty` copies once
//!   (`any_cast`'s `static_cast<T>( *__p )`, a prvalue) and move-constructs the returned
//!   optional's value from it (`optional( U&& )`; no elision is permitted there).
//!   `GetPropertyOr` copies a second time on success (`return *aValue;` names no local, so it is
//!   neither an implicit move nor an elision) and moves the default otherwise. The mixin's
//!   members return the holder's prvalues, elided (C++17 guaranteed elision), so they copy
//!   exactly as the holder does. The copy constructor and copy assignment copy every stored
//!   value once (`_M_assign` / `_ReuseOrAllocNode` copy-construct each node's pair); moves
//!   transfer the nodes. The port's [`CopyConstructible`] models the copies; the moves are
//!   not observable for the value types it supports (scalars, `std::string`, `const char*`,
//!   `std::any` and values with a defaulted move constructor).
//! - The copy and move constructors and assignments copy or move `m_properties`; assignment
//!   to itself (`this == &other`) changes nothing (`copy_assign_self`, `move_assign_self`).
//! - `SafeDelete( void* )` deletes what `SafeCast` accepts; `SafeDelete( PROPERTY_HOLDER* )`
//!   deletes any non-null holder.
//! - The `PropertyValueType` concept (`std::copy_constructible<T> && std::destructible<T>`)
//!   constrains `SetTypedProperty` at compile time: [`PropertyValueType`].

use crate::std_any::{any_cast_ref, AnyAssign, CopyConstructible, StdAny, StdType, TypeInfo};
use crate::std_hashtable::UnorderedMap;
use crate::{Error, Result};
use alloc::boxed::Box;
use alloc::vec::Vec;

/// `template<typename T> concept PropertyValueType = std::copy_constructible<T> &&
/// std::destructible<T>`.
pub trait PropertyValueType: AnyAssign {}

impl<T: AnyAssign + CopyConstructible> PropertyValueType for T {}

/// `class PROPERTY_HOLDER`.
#[derive(Debug)]
pub struct PropertyHolder {
    /// `m_magic`: the magic value for memory validation.
    magic: u64,
    /// `m_properties`.
    properties: UnorderedMap<StdAny>,
}

impl PropertyHolder {
    /// `static constexpr uint64_t MAGIC_VALUE = 0x50524F5048444C52ULL` (ASCII "PROPHDLR").
    pub const MAGIC_VALUE: u64 = 0x5052_4F50_4844_4C52;

    /// The value the destructor writes to `m_magic`.
    pub const DESTROYED_MAGIC: u64 = 0xDEAD_BEEF_DEAD_BEEF;

    /// `PROPERTY_HOLDER()`.
    pub fn new() -> Self {
        Self {
            magic: Self::MAGIC_VALUE,
            properties: UnorderedMap::new(),
        }
    }

    /// `PROPERTY_HOLDER( const PROPERTY_HOLDER& other )`: `m_magic( MAGIC_VALUE )`,
    /// `m_properties( other.m_properties )`.
    pub fn try_clone(&self) -> Result<Self> {
        Ok(Self {
            magic: Self::MAGIC_VALUE,
            properties: self.properties.try_clone()?,
        })
    }

    /// `PROPERTY_HOLDER( PROPERTY_HOLDER&& other ) noexcept`: `m_magic( MAGIC_VALUE )`,
    /// `m_properties( std::move( other.m_properties ) )`.
    pub fn take_from(other: &mut Self) -> Self {
        Self {
            magic: Self::MAGIC_VALUE,
            properties: other.properties.take(),
        }
    }

    /// `operator=( const PROPERTY_HOLDER& other )` with `this != &other`.
    pub fn copy_assign(&mut self, other: &Self) -> Result<()> {
        self.properties.copy_assign(&other.properties)
    }

    /// `operator=( const PROPERTY_HOLDER& other )` with `this == &other`: nothing changes.
    pub fn copy_assign_self(&mut self) {}

    /// `operator=( PROPERTY_HOLDER&& other ) noexcept` with `this != &other`.
    pub fn move_assign(&mut self, other: &mut Self) {
        self.properties.move_assign(&mut other.properties);
    }

    /// `operator=( PROPERTY_HOLDER&& other ) noexcept` with `this == &other`: nothing changes.
    pub fn move_assign_self(&mut self) {}

    /// `bool IsValid() const noexcept`.
    pub fn is_valid(&self) -> bool {
        self.magic == Self::MAGIC_VALUE
    }

    /// `m_magic`.
    pub fn magic(&self) -> u64 {
        self.magic
    }

    /// `static const PROPERTY_HOLDER* SafeCast( const void* aPtr ) noexcept`, for a pointer to a
    /// live holder or a null pointer (the defined inputs).
    pub fn safe_cast(ptr: Option<&Self>) -> Option<&Self> {
        let candidate = ptr?;
        if candidate.magic == Self::MAGIC_VALUE {
            return Some(candidate);
        }
        None
    }

    /// `static PROPERTY_HOLDER* SafeCast( void* aPtr ) noexcept`, for a pointer to a live holder
    /// or a null pointer.
    pub fn safe_cast_mut(ptr: Option<&mut Self>) -> Option<&mut Self> {
        let candidate = ptr?;
        if candidate.magic == Self::MAGIC_VALUE {
            return Some(candidate);
        }
        None
    }

    /// `static bool SafeDelete( void* aPtr ) noexcept`: delete what `SafeCast` accepts.
    pub fn safe_delete_void(ptr: Option<Box<Self>>) -> bool {
        match ptr {
            Some(holder) if Self::safe_cast(Some(&holder)).is_some() => {
                drop(holder);
                true
            }
            Some(holder) => {
                // Not deleted: the reference leaves the object alone.
                Box::leak(holder);
                false
            }
            None => false,
        }
    }

    /// `static bool SafeDelete( PROPERTY_HOLDER* aHolder ) noexcept`.
    pub fn safe_delete(holder: Option<Box<Self>>) -> bool {
        match holder {
            Some(holder) => {
                drop(holder);
                true
            }
            None => false,
        }
    }

    /// `template <typename T> bool SetProperty( const std::string& aKey, T&& aValue )`.
    pub fn set_property<T: AnyAssign>(&mut self, key: &[u8], value: T) -> Result<bool> {
        if !self.is_valid() {
            return Ok(false);
        }

        let slot = self.properties.index_or_insert(key)?;
        value.assign_to(slot)?;
        Ok(true)
    }

    /// `template <typename T> std::optional<T> GetProperty( const std::string& aKey ) const`.
    pub fn get_property<T: StdType + CopyConstructible>(&self, key: &[u8]) -> Result<Option<T>> {
        if !self.is_valid() {
            return Ok(None);
        }

        let Some(value) = self.properties.get(key)? else {
            return Ok(None);
        };

        // std::any_cast<T>( const any& ) throws std::bad_any_cast for a mismatch, which is
        // caught and returned as std::nullopt.
        match any_cast_ref::<T>(value)? {
            Some(held) => Ok(Some(held.copy()?)),
            None => Ok(None),
        }
    }

    /// `template<typename T> T GetPropertyOr( const std::string& aKey, T&& aDefaultValue )
    /// const`.
    pub fn get_property_or<T: StdType + CopyConstructible>(
        &self,
        key: &[u8],
        default_value: T,
    ) -> Result<T> {
        if let Some(value) = self.get_property::<T>(key)? {
            // `return *aValue;`: `*aValue` is an lvalue naming the local optional's contained
            // object, not an id-expression, so neither the implicit move nor copy elision
            // applies and the result is copy-constructed from it (a second copy after the one
            // GetProperty makes).
            return value.copy();
        }

        // `return std::forward<T>( aDefaultValue );`: moved, not copied.
        Ok(default_value)
    }

    /// `bool HasProperty( const std::string& aKey ) const`.
    pub fn has_property(&self, key: &[u8]) -> Result<bool> {
        if !self.is_valid() {
            return Ok(false);
        }

        self.properties.contains(key)
    }

    /// `bool RemoveProperty( const std::string& aKey )`.
    pub fn remove_property(&mut self, key: &[u8]) -> Result<bool> {
        if !self.is_valid() {
            return Ok(false);
        }

        Ok(self.properties.erase(key)? > 0)
    }

    /// `bool Clear()`.
    pub fn clear(&mut self) -> bool {
        if !self.is_valid() {
            return false;
        }

        self.properties.clear();
        true
    }

    /// `size_t Size() const`.
    pub fn size(&self) -> u64 {
        if !self.is_valid() {
            return 0;
        }
        self.properties.len() as u64
    }

    /// `bool Empty() const`.
    pub fn empty(&self) -> bool {
        if !self.is_valid() {
            return true;
        }
        self.properties.is_empty()
    }

    /// `std::vector<std::string> GetKeys() const`.
    pub fn get_keys(&self) -> Result<Vec<Vec<u8>>> {
        if !self.is_valid() {
            return Ok(Vec::new());
        }

        let mut keys = Vec::new();
        keys.try_reserve_exact(self.properties.len())
            .map_err(|_| Error::BadAlloc)?;

        for (key, _value) in self.properties.entries()? {
            let mut copy = Vec::new();
            copy.try_reserve_exact(key.len())
                .map_err(|_| Error::BadAlloc)?;
            copy.extend_from_slice(key);
            keys.push(copy);
        }

        Ok(keys)
    }

    /// `std::optional<std::reference_wrapper<const std::type_info>> GetPropertyType(
    /// const std::string& aKey ) const`.
    pub fn get_property_type(&self, key: &[u8]) -> Result<Option<TypeInfo>> {
        if !self.is_valid() {
            return Ok(None);
        }

        match self.properties.get(key)? {
            Some(value) => Ok(Some(value.type_info())),
            None => Ok(None),
        }
    }

    /// `template <typename T> bool HasPropertyOfType( const std::string& aKey ) const`.
    pub fn has_property_of_type<T: StdType>(&self, key: &[u8]) -> Result<bool> {
        if !self.is_valid() {
            return Ok(false);
        }

        match self.properties.get(key)? {
            Some(value) => Ok(value.type_info() == TypeInfo::of::<T>()),
            None => Ok(false),
        }
    }

    /// `template<PropertyValueType T> bool SetTypedProperty( const std::string& aKey,
    /// T&& aValue )`.
    pub fn set_typed_property<T: PropertyValueType>(
        &mut self,
        key: &[u8],
        value: T,
    ) -> Result<bool> {
        self.set_property(key, value)
    }

    /// `m_properties.bucket_count()` (a private member's state, for observation).
    pub fn bucket_count(&self) -> u64 {
        self.properties.bucket_count()
    }
}

impl Default for PropertyHolder {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for PropertyHolder {
    /// `~PROPERTY_HOLDER()`: clear the magic value to detect use-after-free.
    fn drop(&mut self) {
        self.magic = Self::DESTROYED_MAGIC;
    }
}

/// `class PROPERTY_MIXIN`.
#[derive(Debug, Default)]
pub struct PropertyMixin {
    /// `m_propertyHolder`.
    property_holder: PropertyHolder,
}

impl PropertyMixin {
    /// The implicit default constructor.
    pub fn new() -> Self {
        Self {
            property_holder: PropertyHolder::new(),
        }
    }

    /// The implicit copy constructor: `m_propertyHolder`'s copy constructor.
    pub fn try_clone(&self) -> Result<Self> {
        Ok(Self {
            property_holder: self.property_holder.try_clone()?,
        })
    }

    /// The implicit move constructor: `m_propertyHolder`'s move constructor.
    pub fn take_from(other: &mut Self) -> Self {
        Self {
            property_holder: PropertyHolder::take_from(&mut other.property_holder),
        }
    }

    /// The implicit copy assignment from another mixin: `m_propertyHolder`'s.
    pub fn copy_assign(&mut self, other: &Self) -> Result<()> {
        self.property_holder.copy_assign(&other.property_holder)
    }

    /// The implicit copy assignment from itself: the holder's self-assignment, no change.
    pub fn copy_assign_self(&mut self) {
        self.property_holder.copy_assign_self();
    }

    /// The implicit move assignment from another mixin: `m_propertyHolder`'s.
    pub fn move_assign(&mut self, other: &mut Self) {
        self.property_holder.move_assign(&mut other.property_holder);
    }

    /// The implicit move assignment from itself: the holder's self-assignment, no change.
    pub fn move_assign_self(&mut self) {
        self.property_holder.move_assign_self();
    }

    /// `PROPERTY_HOLDER& GetPropertyHolder()`.
    pub fn get_property_holder_mut(&mut self) -> &mut PropertyHolder {
        &mut self.property_holder
    }

    /// `const PROPERTY_HOLDER& GetPropertyHolder() const`.
    pub fn get_property_holder(&self) -> &PropertyHolder {
        &self.property_holder
    }

    /// `template<typename T> void SetProperty( const std::string& aKey, T&& aValue )`: the
    /// holder's result is discarded.
    pub fn set_property<T: AnyAssign>(&mut self, key: &[u8], value: T) -> Result<()> {
        self.property_holder.set_property(key, value)?;
        Ok(())
    }

    /// `template<typename T> std::optional<T> GetProperty( const std::string& aKey ) const`.
    pub fn get_property<T: StdType + CopyConstructible>(&self, key: &[u8]) -> Result<Option<T>> {
        self.property_holder.get_property::<T>(key)
    }

    /// `template<typename T> T GetPropertyOr( const std::string& aKey, T&& aDefaultValue )
    /// const`.
    pub fn get_property_or<T: StdType + CopyConstructible>(
        &self,
        key: &[u8],
        default_value: T,
    ) -> Result<T> {
        self.property_holder.get_property_or(key, default_value)
    }

    /// `bool HasProperty( const std::string& aKey ) const`.
    pub fn has_property(&self, key: &[u8]) -> Result<bool> {
        self.property_holder.has_property(key)
    }

    /// `bool RemoveProperty( const std::string& aKey )`.
    pub fn remove_property(&mut self, key: &[u8]) -> Result<bool> {
        self.property_holder.remove_property(key)
    }

    /// `template<typename T> bool HasPropertyOfType( const std::string& aKey ) const`.
    pub fn has_property_of_type<T: StdType>(&self, key: &[u8]) -> Result<bool> {
        self.property_holder.has_property_of_type::<T>(key)
    }
}
