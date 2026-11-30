// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/ki_any.h`: `ki::any`, KiCad's copy of libstdc++'s `std::any` whose `any_cast`
//! also accepts a contained object whose `type_info::hash_code` matches (so identical types
//! from different shared libraries cast).
//!
//! # Model
//!
//! A contained C++ object type is an [`AnyType`]: its `typeid` ([`TypeInfo`]), its size,
//! alignment and whether its move constructor is `noexcept` (which select the manager:
//! `Use_Internal_Storage`), and its copy constructor, move constructor and destructor. Those
//! are the type's own members, so a host type records or refuses them as the C++ type does;
//! `ki::any` only decides when they run, which is what this module ports:
//!
//! - `Manager_Internal<T>` keeps the object in the any's buffer: a transfer (`Op_Xfer`)
//!   move-constructs it into the destination and destroys the source object.
//! - `Manager_External<T>` keeps it on the heap: a transfer hands the pointer over and runs
//!   no constructor or destructor.
//!
//! The manager function's identity (`&Manager<T>::m_manage_fn`) is the contained type's
//! [`core::any::TypeId`]; `m_manager == nullptr` is an empty `value`.
//!
//! A C++ exception escaping a constructor is a [`Thrown`]. Members the header declares
//! `noexcept` (the move constructor, move assignment, `swap`, `reset`) report
//! [`AnyError::Terminate`] if a host type's `noexcept` move constructor nevertheless fails
//! (where C++ calls `std::terminate`); conforming types never do.
//!
//! Self-assignment and self-swap are separate methods (`copy_assign_self`,
//! `move_assign_self`, `swap_self`), since Rust references cannot alias.

use alloc::boxed::Box;
use alloc::string::String;
use core::any::{Any, TypeId};
use core::marker::PhantomData;

/// libstdc++'s `std::type_info` as `ki::any` observes it: the mangled name and the hash
/// GCC derives from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeInfo {
    raw_name: &'static str,
}

impl TypeInfo {
    /// A `type_info` whose `__name` is `raw_name` (the Itanium ABI mangled type name; a type
    /// with internal linkage has a leading `*`).
    pub const fn new(raw_name: &'static str) -> Self {
        Self { raw_name }
    }

    /// `typeid( void )`.
    pub const VOID: Self = Self::new("v");

    /// `name()`: `__name`, without a leading `*`.
    pub fn name(&self) -> &'static str {
        self.raw_name.strip_prefix('*').unwrap_or(self.raw_name)
    }

    /// `hash_code()` (GCC 13 on Linux, where type names are not merged):
    /// `_Hash_bytes( name(), strlen( name() ), 0xc70f6907 )`.
    pub fn hash_code(&self) -> u64 {
        hash_bytes(self.name().as_bytes(), 0xc70f_6907)
    }
}

/// libsupc++'s `std::_Hash_bytes` for a 64-bit `size_t` (`hash_bytes.cc`, a Murmur hash).
pub fn hash_bytes(bytes: &[u8], seed: u64) -> u64 {
    const MUL: u64 = (0xc6a4_a793_u64 << 32) + 0x5bd1_e995;
    const fn shift_mix(v: u64) -> u64 {
        v ^ (v >> 47)
    }
    let len = bytes.len() as u64;
    let mut hash = seed ^ len.wrapping_mul(MUL);
    let mut chunks = bytes.chunks_exact(8);
    for chunk in chunks.by_ref() {
        let mut word = [0u8; 8];
        word.copy_from_slice(chunk);
        // unaligned_load: a little-endian load on x86-64.
        let data = shift_mix(u64::from_le_bytes(word).wrapping_mul(MUL)).wrapping_mul(MUL);
        hash ^= data;
        hash = hash.wrapping_mul(MUL);
    }
    let rest = chunks.remainder();
    if !rest.is_empty() {
        // load_bytes: the trailing bytes, the last one most significant.
        let data = rest
            .iter()
            .rev()
            .fold(0u64, |acc, &b| (acc << 8).wrapping_add(u64::from(b)));
        hash ^= data;
        hash = hash.wrapping_mul(MUL);
    }
    hash = shift_mix(hash).wrapping_mul(MUL);
    shift_mix(hash)
}

/// A C++ exception thrown out of a contained type's constructor, with its `what()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thrown {
    /// The exception's type, as the host names it.
    pub kind: &'static str,
    /// Its `what()`.
    pub what: String,
}

/// `ki::bad_any_cast`, thrown by a failed value or reference `any_cast`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BadAnyCast;

impl BadAnyCast {
    /// `what()`.
    pub const fn what(&self) -> &'static str {
        "bad ki::any_cast"
    }
}

/// Why a `ki::any` operation did not complete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnyError {
    /// `ki::bad_any_cast` was thrown.
    BadAnyCast(BadAnyCast),
    /// A contained type's constructor threw.
    Thrown(Thrown),
    /// A `noexcept` member's move constructor call failed: C++ would call `std::terminate`.
    Terminate,
}

impl From<Thrown> for AnyError {
    fn from(thrown: Thrown) -> Self {
        Self::Thrown(thrown)
    }
}

impl From<BadAnyCast> for AnyError {
    fn from(error: BadAnyCast) -> Self {
        Self::BadAnyCast(error)
    }
}

/// A CopyConstructible C++ object type that `ki::any` can contain (its decayed type).
pub trait AnyType: Any + Sized {
    /// `typeid( T )`.
    const TYPE: TypeInfo;
    /// `sizeof( T )` in the C++ ABI.
    const SIZE: usize;
    /// `alignof( T )` in the C++ ABI.
    const ALIGN: usize;
    /// `std::is_nothrow_move_constructible_v<T>`.
    const NOTHROW_MOVE: bool;

    /// `T( const T& )`.
    fn copy(&self) -> Result<Self, Thrown>;
    /// `T( T&& )`, leaving `self` in its moved-from state.
    fn take(&mut self) -> Result<Self, Thrown>;
    /// `~T()`.
    fn destroy(self);
}

/// `sizeof( Storage )` and `alignof( Storage )`: one pointer of the pinned LP64 build.
pub const STORAGE_SIZE: usize = 8;

/// `Use_Internal_Storage<T>`: `std::is_nothrow_move_constructible_v<T>` and
/// `sizeof( T ) <= sizeof( Storage ) && alignof( T ) <= alignof( Storage )`.
pub const fn use_internal_storage<T: AnyType>() -> bool {
    let safe = T::NOTHROW_MOVE;
    let fits = T::SIZE <= STORAGE_SIZE && T::ALIGN <= STORAGE_SIZE;
    safe && fits
}

/// `any::is_valid_any_cast<T>()`: `std::is_reference_v<T> || std::is_copy_constructible_v<T>`.
pub const fn is_valid_any_cast(is_reference: bool, is_copy_constructible: bool) -> bool {
    is_reference || is_copy_constructible
}

/// `std::in_place_type_t<T>`.
pub struct InPlaceType<T>(PhantomData<T>);

/// `is_in_place_type_v<T>`: `false`, except for `std::in_place_type_t<T>` (without
/// cv-qualifiers).
pub trait IsInPlaceType {
    /// The variable template's value.
    const VALUE: bool = false;
}

impl<T> IsInPlaceType for InPlaceType<T> {
    const VALUE: bool = true;
}

/// The type-erased contained object together with its manager.
trait Erased {
    /// `Op_Get_Type_Info`.
    fn type_info(&self) -> TypeInfo;
    /// The manager function's identity.
    fn manager(&self) -> TypeId;
    /// Whether the manager is `Manager_Internal<T>`.
    fn internal(&self) -> bool;
    /// `T( *ptr )`.
    fn copy_box(&self) -> Result<Box<dyn Erased>, Thrown>;
    /// `T( std::move( *ptr ) )`.
    fn take_box(&mut self) -> Result<Box<dyn Erased>, Thrown>;
    /// `ptr->~T()` (internal) or `delete ptr` (external).
    fn destroy_box(self: Box<Self>);
    /// `Op_Access`.
    fn access(&self) -> &dyn Any;
    /// `Op_Access` for a mutable access.
    fn access_mut(&mut self) -> &mut dyn Any;
}

struct Holder<T>(T);

impl<T: AnyType> Erased for Holder<T> {
    fn type_info(&self) -> TypeInfo {
        T::TYPE
    }
    fn manager(&self) -> TypeId {
        TypeId::of::<T>()
    }
    fn internal(&self) -> bool {
        use_internal_storage::<T>()
    }
    fn copy_box(&self) -> Result<Box<dyn Erased>, Thrown> {
        Ok(Box::new(Holder(self.0.copy()?)))
    }
    fn take_box(&mut self) -> Result<Box<dyn Erased>, Thrown> {
        Ok(Box::new(Holder(self.0.take()?)))
    }
    fn destroy_box(self: Box<Self>) {
        let Holder(value) = *self;
        value.destroy();
    }
    fn access(&self) -> &dyn Any {
        &self.0
    }
    fn access_mut(&mut self) -> &mut dyn Any {
        &mut self.0
    }
}

/// `ki::any`: either empty or holding one CopyConstructible object.
///
/// Dropping it is `~any()`, which calls [`KiAny::reset`].
#[derive(Default)]
pub struct KiAny {
    /// The contained object and its manager (`None` is `m_manager == nullptr`).
    value: Option<Box<dyn Erased>>,
}

impl core::fmt::Debug for KiAny {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("KiAny")
            .field("type", &self.type_info().name())
            .finish()
    }
}

impl Drop for KiAny {
    /// `~any() { reset(); }`.
    fn drop(&mut self) {
        self.reset();
    }
}

impl KiAny {
    /// `constexpr any() noexcept`: an empty object.
    pub const fn new() -> Self {
        Self { value: None }
    }

    /// `Mgr::do_create`, then `m_manager = &Mgr::m_manage_fn`.
    fn create<T: AnyType>(make: impl FnOnce() -> Result<T, Thrown>) -> Result<Self, AnyError> {
        let object = make()?;
        Ok(Self {
            value: Some(Box::new(Holder(object))),
        })
    }

    /// `any( T&& value )` with `V = std::decay_t<T>`: `make` is `V`'s construction from the
    /// forwarded value (its copy or move constructor). If it throws, no object exists.
    pub fn with_value<T: AnyType>(
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<Self, AnyError> {
        Self::create(make)
    }

    /// `explicit any( std::in_place_type_t<T>, Args&&... args )`: `make` constructs `V` from
    /// the forwarded arguments.
    pub fn in_place<T: AnyType>(
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<Self, AnyError> {
        Self::create(make)
    }

    /// `explicit any( std::in_place_type_t<T>, std::initializer_list<U> il, Args&&... args )`:
    /// `make` constructs `V` from the list and the forwarded arguments.
    pub fn in_place_il<T: AnyType>(
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<Self, AnyError> {
        Self::create(make)
    }

    /// `any( const any& other )`: empty if `other` is, else `Op_Clone` (the contained type's
    /// copy constructor into this object, which takes `other`'s manager). If the copy
    /// throws, no object exists.
    pub fn copy_from(other: &KiAny) -> Result<Self, AnyError> {
        match &other.value {
            None => Ok(Self::new()),
            Some(value) => Ok(Self {
                value: Some(value.copy_box()?),
            }),
        }
    }

    /// `any( any&& other ) noexcept`: empty if `other` is, else `Op_Xfer` from `other`.
    pub fn move_from(other: &mut KiAny) -> Result<Self, AnyError> {
        let mut this = Self::new();
        if other.has_value() {
            other.xfer_into(&mut this)?;
        }
        Ok(this)
    }

    /// `Op_Xfer` from `self` (non-empty) into `dest`, whose object, if any, was destroyed
    /// before. Internal: move-construct the object into `dest`, destroy this one, hand the
    /// manager over and clear `self`'s. External: hand the heap pointer and the manager over
    /// and clear `self`'s.
    fn xfer_into(&mut self, dest: &mut KiAny) -> Result<(), AnyError> {
        let Some(mut source) = self.value.take() else {
            return Ok(());
        };
        if source.internal() {
            let moved = match source.take_box() {
                Ok(moved) => moved,
                Err(_) => {
                    // A noexcept move constructor threw: std::terminate.
                    self.value = Some(source);
                    return Err(AnyError::Terminate);
                }
            };
            dest.value = Some(moved);
            source.destroy_box();
        } else {
            dest.value = Some(source);
        }
        Ok(())
    }

    /// `any& operator=( const any& rhs )`: `*this = any( rhs )` (the copy is made first, so a
    /// throwing copy leaves `*this` unchanged).
    pub fn copy_assign(&mut self, rhs: &KiAny) -> Result<(), AnyError> {
        let mut tmp = Self::copy_from(rhs)?;
        self.move_assign(&mut tmp)
    }

    /// `x = x` through `operator=( const any& )`.
    pub fn copy_assign_self(&mut self) -> Result<(), AnyError> {
        let mut tmp = Self::copy_from(self)?;
        self.move_assign(&mut tmp)
    }

    /// `any& operator=( any&& rhs ) noexcept` for distinct objects: `reset()` if `rhs` is
    /// empty, else `reset()` and `Op_Xfer` from `rhs`.
    pub fn move_assign(&mut self, rhs: &mut KiAny) -> Result<(), AnyError> {
        if !rhs.has_value() {
            self.reset();
        } else {
            self.reset();
            rhs.xfer_into(self)?;
        }
        Ok(())
    }

    /// `x = std::move( x )`: `reset()` if empty (nothing to do), else nothing
    /// (`this == &rhs`).
    pub fn move_assign_self(&mut self) {
        if !self.has_value() {
            self.reset();
        }
    }

    /// `template <typename T> any& operator=( T&& rhs )`: `*this = any( std::forward<T>( rhs ) )`
    /// (`make` constructs the temporary's object; if it throws, `*this` is unchanged).
    pub fn assign_value<T: AnyType>(
        &mut self,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<(), AnyError> {
        let mut tmp = Self::with_value(make)?;
        self.move_assign(&mut tmp)
    }

    /// `do_emplace<V>`: `reset()`, then create the object (if that throws, `*this` stays
    /// empty), then set the manager.
    fn do_emplace<T: AnyType>(
        &mut self,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<&mut T, AnyError> {
        self.reset();
        let object = make()?;
        self.value = Some(Box::new(Holder(object)));
        // `*any::Manager<V>::do_access( m_storage )`: the object just created. The downcast
        // cannot fail; a failure would be reported as a bad cast rather than a panic.
        self.value
            .as_mut()
            .and_then(|value| value.access_mut().downcast_mut::<T>())
            .ok_or(AnyError::BadAnyCast(BadAnyCast))
    }

    /// `emplace<T>( Args&&... args )`: the new object, constructed by `make`.
    pub fn emplace<T: AnyType>(
        &mut self,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<&mut T, AnyError> {
        self.do_emplace(make)
    }

    /// `emplace<T>( std::initializer_list<U> il, Args&&... args )`.
    pub fn emplace_il<T: AnyType>(
        &mut self,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<&mut T, AnyError> {
        self.do_emplace(make)
    }

    /// `void reset() noexcept`: if not empty, `Op_Destroy` and clear the manager.
    pub fn reset(&mut self) {
        if let Some(value) = self.value.take() {
            value.destroy_box();
        }
    }

    /// `void swap( any& rhs ) noexcept` for distinct objects. Both empty: nothing. Both full:
    /// `Op_Xfer` from `rhs` into a temporary, from `*this` into `rhs`, from the temporary into
    /// `*this`. One full: `Op_Xfer` from it into the empty one.
    pub fn swap(&mut self, rhs: &mut KiAny) -> Result<(), AnyError> {
        if !self.has_value() && !rhs.has_value() {
            return Ok(());
        }
        if self.has_value() && rhs.has_value() {
            let mut tmp = Self::new();
            rhs.xfer_into(&mut tmp)?;
            self.xfer_into(rhs)?;
            tmp.xfer_into(self)?;
        } else if !self.has_value() {
            rhs.xfer_into(self)?;
        } else {
            self.xfer_into(rhs)?;
        }
        Ok(())
    }

    /// `x.swap( x )`: nothing (both empty, or `this == &rhs`).
    pub fn swap_self(&mut self) {}

    /// `bool has_value() const noexcept`: `m_manager != nullptr`.
    pub fn has_value(&self) -> bool {
        self.value.is_some()
    }

    /// `const std::type_info& type() const noexcept`: `typeid( void )` if empty, else
    /// `Op_Get_Type_Info`.
    pub fn type_info(&self) -> TypeInfo {
        match &self.value {
            None => TypeInfo::VOID,
            Some(value) => value.type_info(),
        }
    }

    /// `m_manager == &any::Manager<U>::m_manage_fn`.
    fn manager_is<U: Any>(&self) -> bool {
        self.value
            .as_ref()
            .is_some_and(|value| value.manager() == TypeId::of::<U>())
    }

    /// `any::Manager<U>::do_access( m_storage )` as `const U*`.
    fn do_access<U: Any>(&self) -> Option<&U> {
        self.value
            .as_ref()
            .and_then(|value| value.access().downcast_ref::<U>())
    }

    /// `any::Manager<U>::do_access( m_storage )` as `U*`.
    fn do_access_mut<U: Any>(&mut self) -> Option<&mut U> {
        self.value
            .as_mut()
            .and_then(|value| value.access_mut().downcast_mut::<U>())
    }
}

/// `ki::swap( any& x, any& y ) noexcept`: `x.swap( y )`.
pub fn swap(x: &mut KiAny, y: &mut KiAny) -> Result<(), AnyError> {
    x.swap(y)
}

/// `make_any<T>( Args&&... args )`: `any( std::in_place_type<T>, args... )`.
pub fn make_any<T: AnyType>(make: impl FnOnce() -> Result<T, Thrown>) -> Result<KiAny, AnyError> {
    KiAny::in_place(make)
}

/// `make_any<T>( std::initializer_list<U> il, Args&&... args )`.
pub fn make_any_il<T: AnyType>(
    make: impl FnOnce() -> Result<T, Thrown>,
) -> Result<KiAny, AnyError> {
    KiAny::in_place_il(make)
}

/// The template argument of a pointer `any_cast<ValueType>`: the facts about it that
/// `any_cast` and `any_caster` branch on, and the type `U = std::remove_cv_t<ValueType>` it
/// accesses.
pub trait CastTarget {
    /// `std::remove_cv_t<ValueType>` (only accessed when every check below passes).
    type Value: Any;
    /// `typeid( ValueType )` (cv-qualifiers ignored, so `typeid( U )`).
    const TYPE: TypeInfo;
    /// `std::is_object_v<ValueType>` (false for a function type).
    const IS_OBJECT: bool = true;
    /// `std::is_same_v<std::decay_t<U>, U>` (false for an array type).
    const DECAYED: bool = true;
    /// `std::is_copy_constructible_v<U>`.
    const COPY_CONSTRUCTIBLE: bool = true;
}

/// `const T` as the template argument of a pointer `any_cast`.
pub struct Const<T>(PhantomData<T>);

impl<T: AnyType> CastTarget for Const<T> {
    type Value = T;
    const TYPE: TypeInfo = T::TYPE;
}

/// `any_caster<T>( const any* any )`.
fn any_caster<V: CastTarget>(any: &KiAny) -> bool {
    if !V::DECAYED {
        // The contained value has a decayed type, so if decay_t<U> is not U, then it's not
        // possible to have a contained value of type U.
        false
    } else if !V::COPY_CONSTRUCTIBLE {
        // Only copy constructible types can be used for contained values.
        false
    } else {
        any.manager_is::<V::Value>() || any.type_info().hash_code() == V::TYPE.hash_code()
    }
}

/// `const ValueType* any_cast( const any* any ) noexcept`: `nullptr` for a function type or a
/// null `any`, else `any_caster`'s result. When `any_caster` accepts an object of another
/// Rust type (equal `hash_code`s of distinct types), the access gives `None`.
pub fn any_cast_ptr<V: CastTarget>(any: Option<&KiAny>) -> Option<&V::Value> {
    if V::IS_OBJECT {
        if let Some(any) = any {
            if any_caster::<V>(any) {
                return any.do_access::<V::Value>();
            }
        }
    }
    None
}

/// `ValueType* any_cast( any* any ) noexcept`.
pub fn any_cast_ptr_mut<V: CastTarget>(any: Option<&mut KiAny>) -> Option<&mut V::Value> {
    if V::IS_OBJECT {
        if let Some(any) = any {
            if any_caster::<V>(any) {
                return any.do_access_mut::<V::Value>();
            }
        }
    }
    None
}

/// `any_cast<const U&>( const any& )` (and `any_cast<U&>`'s const-reference forms): the
/// contained object, or `bad_any_cast`.
pub fn any_cast_ref<V: CastTarget>(any: &KiAny) -> Result<&V::Value, BadAnyCast> {
    any_cast_ptr::<V>(Some(any)).ok_or(BadAnyCast)
}

/// `any_cast<U&>( any& )` and `any_cast<U&&>( any&& )`: the contained object, or
/// `bad_any_cast`.
pub fn any_cast_mut<V: CastTarget>(any: &mut KiAny) -> Result<&mut V::Value, BadAnyCast> {
    any_cast_ptr_mut::<V>(Some(any)).ok_or(BadAnyCast)
}

/// `any_cast<U>( const any& )` and `any_cast<U>( any& )`: `static_cast<U>( *p )`, a copy of
/// the contained object, or `bad_any_cast`.
pub fn any_cast_copy<T: AnyType>(any: &KiAny) -> Result<T, AnyError> {
    let p = any_cast_ptr::<T>(Some(any)).ok_or(BadAnyCast)?;
    Ok(p.copy()?)
}

/// `any_cast<U>( any&& )`: `static_cast<U>( std::move( *p ) )`, the contained object moved
/// out (it stays contained, moved-from), or `bad_any_cast`.
pub fn any_cast_move<T: AnyType>(any: &mut KiAny) -> Result<T, AnyError> {
    let p = any_cast_ptr_mut::<T>(Some(any)).ok_or(BadAnyCast)?;
    Ok(p.take()?)
}

impl<T: AnyType> CastTarget for T {
    type Value = T;
    const TYPE: TypeInfo = T::TYPE;
}
