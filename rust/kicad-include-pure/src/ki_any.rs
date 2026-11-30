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
//! The manager function's identity (`&Manager<T>::m_manage_fn`) is a [`ManagerId`]: the
//! contained type's [`core::any::TypeId`] together with the [`Module`] whose instantiation of
//! the manager template created the object (`m_manager == nullptr` is an empty `value`). One
//! C++ type has one Rust model type, but every shared library that instantiates
//! `Manager<T>` without merging it with the others (hidden visibility, `-Bsymbolic`) has its
//! own `m_manage_fn`. The free functions below are the templates as [`Module::MAIN`]
//! instantiates them, and [`Module`]'s methods the same templates in another module.
//! `any_caster` accepts an object whose manager is the caster's own `Manager<U>` or whose
//! `type()` has the caster's `typeid( T ).hash_code()`, and returns
//! `Manager<U>::do_access( m_storage )`: a pointer, which forming and comparing does not read
//! the object. A pointer cast therefore yields an [`AnyPtr`] / [`AnyPtrMut`], an opaque
//! accepted pointer whose [`Address`] can be compared; reading or writing through it is a
//! separate, typed access keyed on the Rust value type, so an object that another module's
//! manager made for the same type is returned with its value. When the hash accepts an object
//! of another Rust type (distinct C++ types with equal `hash_code`s, such as two
//! anonymous-namespace types of one name in two translation units), the pointer is still
//! formed and non-null; only an access through it reads that object through the wrong type,
//! which is undefined, and that access reports [`UndefinedAccess`] instead of reinterpreting
//! anything. The one cast that is itself undefined is `Manager_External<U>::do_access` on an
//! object in the buffer: it reads `m_storage.m_ptr`, whose storage the object reused.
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

/// `any_caster` accepted a contained object of a different type, by an equal
/// `type_info::hash_code` of distinct types, and the operation would then be undefined: a read
/// or write through the accepted `U*` (or the `U&` bound to `*p`) of an object that is not a
/// `U`, or `Manager_External<U>::do_access` reading `m_storage.m_ptr` while the object lives
/// in the buffer. Forming the pointer otherwise is defined and is not refused.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UndefinedAccess;

impl UndefinedAccess {
    /// The refusal's message.
    pub const fn what(&self) -> &'static str {
        "ki::any_cast accepted an object of another type by an equal hash_code (undefined)"
    }
}

/// Why a `ki::any` operation did not complete.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AnyError {
    /// `ki::bad_any_cast` was thrown.
    BadAnyCast(BadAnyCast),
    /// The cast would access an object through another type (undefined behaviour).
    Undefined(UndefinedAccess),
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

impl From<UndefinedAccess> for AnyError {
    fn from(error: UndefinedAccess) -> Self {
        Self::Undefined(error)
    }
}

/// A module (an executable or shared library) with its own instantiation of the
/// `any::Manager_Internal<T>` / `Manager_External<T>` templates, so its own `m_manage_fn`
/// addresses. [`Module::MAIN`] is the module of the free functions; a host gives every other
/// module a distinct number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Module(u32);

impl Module {
    /// The module whose code the free functions of this file are.
    pub const MAIN: Self = Self(0);

    /// Module number `id` (`0` is [`Module::MAIN`]).
    pub const fn new(id: u32) -> Self {
        Self(id)
    }
}

/// `m_manager`'s value for a non-empty object: `&Manager<T>::m_manage_fn` as `module`
/// instantiates it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ManagerId {
    /// The contained type `T`.
    type_id: TypeId,
    /// The module whose instantiation of `Manager<T>` this is.
    module: Module,
}

impl ManagerId {
    /// `&Manager<T>::m_manage_fn` in `module`.
    fn of<T: Any>(module: Module) -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            module,
        }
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
    fn manager(&self) -> ManagerId;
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

/// The contained object and the module whose manager created it (`Op_Clone` and `Op_Xfer`
/// give the new object the same manager).
struct Holder<T> {
    value: T,
    module: Module,
}

impl<T: AnyType> Erased for Holder<T> {
    fn type_info(&self) -> TypeInfo {
        T::TYPE
    }
    fn manager(&self) -> ManagerId {
        ManagerId::of::<T>(self.module)
    }
    fn internal(&self) -> bool {
        use_internal_storage::<T>()
    }
    fn copy_box(&self) -> Result<Box<dyn Erased>, Thrown> {
        Ok(Box::new(Holder {
            value: self.value.copy()?,
            module: self.module,
        }))
    }
    fn take_box(&mut self) -> Result<Box<dyn Erased>, Thrown> {
        Ok(Box::new(Holder {
            value: self.value.take()?,
            module: self.module,
        }))
    }
    fn destroy_box(self: Box<Self>) {
        let Holder { value, .. } = *self;
        value.destroy();
    }
    fn access(&self) -> &dyn Any {
        &self.value
    }
    fn access_mut(&mut self) -> &mut dyn Any {
        &mut self.value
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

    /// `Mgr::do_create`, then `m_manager = &Mgr::m_manage_fn`, with `Mgr` as `module`
    /// instantiates it.
    fn create<T: AnyType>(
        module: Module,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<Self, AnyError> {
        let object = make()?;
        Ok(Self {
            value: Some(Box::new(Holder {
                value: object,
                module,
            })),
        })
    }

    /// `any( T&& value )` with `V = std::decay_t<T>`: `make` is `V`'s construction from the
    /// forwarded value (its copy or move constructor). If it throws, no object exists.
    pub fn with_value<T: AnyType>(
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<Self, AnyError> {
        Module::MAIN.in_place(make)
    }

    /// `explicit any( std::in_place_type_t<T>, Args&&... args )`: `make` constructs `V` from
    /// the forwarded arguments.
    pub fn in_place<T: AnyType>(
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<Self, AnyError> {
        Module::MAIN.in_place(make)
    }

    /// `explicit any( std::in_place_type_t<T>, std::initializer_list<U> il, Args&&... args )`:
    /// `make` constructs `V` from the list and the forwarded arguments.
    pub fn in_place_il<T: AnyType>(
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<Self, AnyError> {
        Module::MAIN.in_place(make)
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
        Module::MAIN.assign_value(self, make)
    }

    /// `do_emplace<V>` as `module` instantiates it: `reset()`, then create the object (if that
    /// throws, `*this` stays empty), then set the manager.
    fn do_emplace<T: AnyType>(
        &mut self,
        module: Module,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<&mut T, AnyError> {
        self.reset();
        let object = make()?;
        self.value = Some(Box::new(Holder {
            value: object,
            module,
        }));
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
        self.do_emplace(Module::MAIN, make)
    }

    /// `emplace<T>( std::initializer_list<U> il, Args&&... args )`.
    pub fn emplace_il<T: AnyType>(
        &mut self,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<&mut T, AnyError> {
        self.do_emplace(Module::MAIN, make)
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

    /// The private `m_manager`: `None` when empty. C++ offers no accessor; a harness observes
    /// it through the object representation.
    pub fn manager(&self) -> Option<ManagerId> {
        self.value.as_ref().map(|value| value.manager())
    }

    /// `m_manager == &any::Manager<U>::m_manage_fn` with `Manager<U>` as `module`
    /// instantiates it.
    fn manager_is<U: Any>(&self, module: Module) -> bool {
        self.manager() == Some(ManagerId::of::<U>(module))
    }

    /// The address `any::Manager<U>::do_access( m_storage )` returns for the contained object
    /// `value` of this any, `U` using internal storage when `u_internal`; `None` when forming it
    /// is itself undefined.
    ///
    /// - `U` is the contained type: the object's address (the buffer, or the heap object).
    /// - `Manager_Internal<U>`: `static_cast<U*>( &m_storage.m_buffer )`, the buffer's address
    ///   (`U` fits it and its alignment, so the conversion keeps the address), whatever lives
    ///   there.
    /// - `Manager_External<U>` with an external object: `static_cast<U*>( m_storage.m_ptr )`,
    ///   the heap object's address (GCC's conversion from `void*` keeps the address).
    /// - `Manager_External<U>` with an internal object: reading `m_storage.m_ptr`, whose
    ///   storage the object reused, is undefined.
    fn accepted_address(
        &self,
        value: &dyn Erased,
        same_type: bool,
        u_internal: bool,
    ) -> Option<Address> {
        let buffer = Address(core::ptr::from_ref(self).addr());
        let object = Address(core::ptr::from_ref(value).cast::<()>().addr());
        let stored_internal = value.internal();
        if same_type {
            Some(if stored_internal { buffer } else { object })
        } else if u_internal {
            Some(buffer)
        } else if stored_internal {
            None
        } else {
            Some(object)
        }
    }

    /// `any::Manager<U>::do_access( m_storage )` as `const U*`, for a non-empty object
    /// `any_caster` accepted (`None` only for an empty one, which `any_caster` never accepts):
    /// the accepted pointer, or [`UndefinedAccess`] when forming it reads `m_ptr` (see
    /// [`AnyPtr`]).
    fn do_access<V: CastTarget>(&self) -> Result<Option<AnyPtr<'_, V::Value>>, UndefinedAccess> {
        let Some(value) = self.value.as_deref() else {
            return Ok(None);
        };
        let same_type = value.access().is::<V::Value>();
        let address = self
            .accepted_address(value, same_type, V::INTERNAL_STORAGE)
            .ok_or(UndefinedAccess)?;
        Ok(Some(AnyPtr {
            object: value,
            address,
            target: PhantomData,
        }))
    }

    /// `any::Manager<U>::do_access( m_storage )` as `U*`.
    fn do_access_mut<V: CastTarget>(
        &mut self,
    ) -> Result<Option<AnyPtrMut<'_, V::Value>>, UndefinedAccess> {
        let Some(value) = self.value.as_deref() else {
            return Ok(None);
        };
        let same_type = value.access().is::<V::Value>();
        let address = self
            .accepted_address(value, same_type, V::INTERNAL_STORAGE)
            .ok_or(UndefinedAccess)?;
        Ok(self.value.as_deref_mut().map(|object| AnyPtrMut {
            object,
            address,
            target: PhantomData,
        }))
    }
}

/// The address a pointer `any_cast` returned, for equality comparisons only (the model's
/// stand-in for the C++ pointer value: the any's buffer or the contained heap object).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Address(usize);

/// The non-null `const U*` a pointer `any_cast` returned (`any::Manager<U>::do_access(
/// m_storage )` for an object `any_caster` accepted), or the `const U&` a reference `any_cast`
/// bound to `*p`.
///
/// Forming, null-checking and comparing the pointer read nothing, so they are defined even when
/// the contained object is not a `U` (distinct C++ types with equal `hash_code`s). Binding a
/// reference is not: `return static_cast<const U&>( *p )` binds a `U` glvalue to an object of
/// another class type, so the reference casts refuse that at the cast ([`UndefinedAccess`]) and
/// only ever return a pointer to a `U`. [`AnyPtr::get`] is the typed access through a pointer
/// (`*p` read): the object when it is a `U`, whichever module's manager made it, else
/// [`UndefinedAccess`].
pub struct AnyPtr<'a, U> {
    /// The contained object (with its manager).
    object: &'a dyn Erased,
    /// The pointer's address.
    address: Address,
    target: PhantomData<fn() -> U>,
}

impl<'a, U: Any> AnyPtr<'a, U> {
    /// The pointer value (compared with another accepted pointer's).
    pub fn address(&self) -> Address {
        self.address
    }

    /// Whether the accepted object is a `U`, so that [`AnyPtr::get`] succeeds.
    pub fn is_object(&self) -> bool {
        self.object.access().is::<U>()
    }

    /// An access through the pointer: the contained `U`, or [`UndefinedAccess`] when the
    /// object is of another type.
    pub fn get(&self) -> Result<&'a U, UndefinedAccess> {
        self.object
            .access()
            .downcast_ref::<U>()
            .ok_or(UndefinedAccess)
    }
}

impl<U> core::fmt::Debug for AnyPtr<'_, U> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("AnyPtr")
            .field("type", &self.object.type_info().name())
            .field("address", &self.address)
            .finish()
    }
}

/// The non-null `U*` a pointer `any_cast` on a non-const any returned, and the `U&` / `U&&`
/// a reference `any_cast` binds to `*p` (see [`AnyPtr`]).
pub struct AnyPtrMut<'a, U> {
    /// The contained object (with its manager).
    object: &'a mut dyn Erased,
    /// The pointer's address.
    address: Address,
    target: PhantomData<fn() -> U>,
}

impl<'a, U: Any> AnyPtrMut<'a, U> {
    /// The pointer value (compared with another accepted pointer's).
    pub fn address(&self) -> Address {
        self.address
    }

    /// Whether the accepted object is a `U`, so that the accesses succeed.
    pub fn is_object(&self) -> bool {
        self.object.access().is::<U>()
    }

    /// A read through the pointer: the contained `U`, or [`UndefinedAccess`].
    pub fn get(&self) -> Result<&U, UndefinedAccess> {
        self.object
            .access()
            .downcast_ref::<U>()
            .ok_or(UndefinedAccess)
    }

    /// A read or write through the pointer: the contained `U`, or [`UndefinedAccess`].
    pub fn get_mut(&mut self) -> Result<&mut U, UndefinedAccess> {
        self.object
            .access_mut()
            .downcast_mut::<U>()
            .ok_or(UndefinedAccess)
    }

    /// [`AnyPtrMut::get_mut`] for the whole borrow.
    pub fn into_mut(self) -> Result<&'a mut U, UndefinedAccess> {
        self.object
            .access_mut()
            .downcast_mut::<U>()
            .ok_or(UndefinedAccess)
    }
}

impl<U> core::fmt::Debug for AnyPtrMut<'_, U> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("AnyPtrMut")
            .field("type", &self.object.type_info().name())
            .field("address", &self.address)
            .finish()
    }
}

impl Module {
    /// `any( T&& value )` compiled in this module.
    pub fn with_value<T: AnyType>(
        self,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<KiAny, AnyError> {
        KiAny::create(self, make)
    }

    /// `any( std::in_place_type_t<T>, Args&&... args )` compiled in this module.
    pub fn in_place<T: AnyType>(
        self,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<KiAny, AnyError> {
        KiAny::create(self, make)
    }

    /// `any( std::in_place_type_t<T>, std::initializer_list<U> il, Args&&... args )` compiled
    /// in this module.
    pub fn in_place_il<T: AnyType>(
        self,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<KiAny, AnyError> {
        KiAny::create(self, make)
    }

    /// `make_any<T>( Args&&... args )` compiled in this module.
    pub fn make_any<T: AnyType>(
        self,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<KiAny, AnyError> {
        KiAny::create(self, make)
    }

    /// `make_any<T>( std::initializer_list<U> il, Args&&... args )` compiled in this module.
    pub fn make_any_il<T: AnyType>(
        self,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<KiAny, AnyError> {
        KiAny::create(self, make)
    }

    /// `any& operator=( T&& rhs )` compiled in this module: `*this = any( rhs )`.
    pub fn assign_value<T: AnyType>(
        self,
        any: &mut KiAny,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<(), AnyError> {
        let mut tmp = self.with_value(make)?;
        any.move_assign(&mut tmp)
    }

    /// `emplace<T>( Args&&... args )` compiled in this module.
    pub fn emplace<T: AnyType>(
        self,
        any: &mut KiAny,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<&mut T, AnyError> {
        any.do_emplace(self, make)
    }

    /// `emplace<T>( std::initializer_list<U> il, Args&&... args )` compiled in this module.
    pub fn emplace_il<T: AnyType>(
        self,
        any: &mut KiAny,
        make: impl FnOnce() -> Result<T, Thrown>,
    ) -> Result<&mut T, AnyError> {
        any.do_emplace(self, make)
    }

    /// `any_caster<T>( const any* any )` compiled in this module: `false` for a target that
    /// cannot be a contained type, else whether `m_manager` is this module's
    /// `&Manager<U>::m_manage_fn` or `any->type().hash_code() == typeid( T ).hash_code()`.
    fn any_caster<V: CastTarget>(self, any: &KiAny) -> bool {
        if !V::DECAYED {
            // The contained value has a decayed type, so if decay_t<U> is not U, then it's not
            // possible to have a contained value of type U.
            false
        } else if !V::COPY_CONSTRUCTIBLE {
            // Only copy constructible types can be used for contained values.
            false
        } else {
            any.manager_is::<V::Value>(self) || any.type_info().hash_code() == V::TYPE.hash_code()
        }
    }

    /// `const ValueType* any_cast( const any* any ) noexcept` compiled in this module:
    /// `nullptr` for a function type or a null `any`, else `any_caster`'s result, the accepted
    /// pointer (see [`AnyPtr`]; [`UndefinedAccess`] only where forming it is undefined).
    pub fn any_cast_ptr<V: CastTarget>(
        self,
        any: Option<&KiAny>,
    ) -> Result<Option<AnyPtr<'_, V::Value>>, UndefinedAccess> {
        if V::IS_OBJECT {
            if let Some(any) = any {
                if self.any_caster::<V>(any) {
                    return any.do_access::<V>();
                }
            }
        }
        Ok(None)
    }

    /// `ValueType* any_cast( any* any ) noexcept` compiled in this module.
    pub fn any_cast_ptr_mut<V: CastTarget>(
        self,
        any: Option<&mut KiAny>,
    ) -> Result<Option<AnyPtrMut<'_, V::Value>>, UndefinedAccess> {
        if V::IS_OBJECT {
            if let Some(any) = any {
                if self.any_caster::<V>(any) {
                    return any.do_access_mut::<V>();
                }
            }
        }
        Ok(None)
    }

    /// `any_cast<const U&>( const any& )` compiled in this module: the reference bound to the
    /// contained object (an [`AnyPtr`] to a `U`), or `bad_any_cast`. Binding `static_cast<const
    /// U&>( *p )` to an accepted object of another type (equal `hash_code`s) is undefined, so it
    /// is refused here, at the cast, not at a later use.
    pub fn any_cast_ref<V: CastTarget>(
        self,
        any: &KiAny,
    ) -> Result<AnyPtr<'_, V::Value>, AnyError> {
        let p = self.any_cast_ptr::<V>(Some(any))?.ok_or(BadAnyCast)?;
        if !p.is_object() {
            return Err(AnyError::Undefined(UndefinedAccess));
        }
        Ok(p)
    }

    /// `any_cast<U&>( any& )` and `any_cast<U&&>( any&& )` compiled in this module: as
    /// [`Module::any_cast_ref`], the incompatible binding refused at the cast.
    pub fn any_cast_mut<V: CastTarget>(
        self,
        any: &mut KiAny,
    ) -> Result<AnyPtrMut<'_, V::Value>, AnyError> {
        let p = self.any_cast_ptr_mut::<V>(Some(any))?.ok_or(BadAnyCast)?;
        if !p.is_object() {
            return Err(AnyError::Undefined(UndefinedAccess));
        }
        Ok(p)
    }

    /// `any_cast<U>( const any& )` and `any_cast<U>( any& )` compiled in this module: a copy
    /// of the contained object (`static_cast<U>( *p )` reads it: [`UndefinedAccess`] if it is
    /// not a `U`), or `bad_any_cast`.
    pub fn any_cast_copy<T: AnyType>(self, any: &KiAny) -> Result<T, AnyError> {
        let p = self.any_cast_ref::<T>(any)?;
        Ok(p.get()?.copy()?)
    }

    /// `any_cast<U>( any&& )` compiled in this module: the contained object moved out (it
    /// stays contained, moved-from; [`UndefinedAccess`] if it is not a `U`), or
    /// `bad_any_cast`.
    pub fn any_cast_move<T: AnyType>(self, any: &mut KiAny) -> Result<T, AnyError> {
        let p = self.any_cast_mut::<T>(any)?;
        Ok(p.into_mut()?.take()?)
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
    /// `Use_Internal_Storage<U>`, which selects `any::Manager<U>` and so what its `do_access`
    /// reads (only consulted once every check above passes).
    const INTERNAL_STORAGE: bool;
}

/// `const T` as the template argument of a pointer `any_cast`.
pub struct Const<T>(PhantomData<T>);

impl<T: AnyType> CastTarget for Const<T> {
    type Value = T;
    const TYPE: TypeInfo = T::TYPE;
    const INTERNAL_STORAGE: bool = use_internal_storage::<T>();
}

/// `const ValueType* any_cast( const any* any ) noexcept`: `nullptr` for a function type or a
/// null `any`, else `any_caster`'s result (see [`Module::any_cast_ptr`]).
pub fn any_cast_ptr<V: CastTarget>(
    any: Option<&KiAny>,
) -> Result<Option<AnyPtr<'_, V::Value>>, UndefinedAccess> {
    Module::MAIN.any_cast_ptr::<V>(any)
}

/// `ValueType* any_cast( any* any ) noexcept`.
pub fn any_cast_ptr_mut<V: CastTarget>(
    any: Option<&mut KiAny>,
) -> Result<Option<AnyPtrMut<'_, V::Value>>, UndefinedAccess> {
    Module::MAIN.any_cast_ptr_mut::<V>(any)
}

/// `any_cast<const U&>( const any& )` (and `any_cast<U&>`'s const-reference forms): the
/// reference bound to the contained object (see [`AnyPtr`]), or `bad_any_cast`.
pub fn any_cast_ref<V: CastTarget>(any: &KiAny) -> Result<AnyPtr<'_, V::Value>, AnyError> {
    Module::MAIN.any_cast_ref::<V>(any)
}

/// `any_cast<U&>( any& )` and `any_cast<U&&>( any&& )`: the reference bound to the contained
/// object, or `bad_any_cast`.
pub fn any_cast_mut<V: CastTarget>(any: &mut KiAny) -> Result<AnyPtrMut<'_, V::Value>, AnyError> {
    Module::MAIN.any_cast_mut::<V>(any)
}

/// `any_cast<U>( const any& )` and `any_cast<U>( any& )`: `static_cast<U>( *p )`, a copy of
/// the contained object, or `bad_any_cast`.
pub fn any_cast_copy<T: AnyType>(any: &KiAny) -> Result<T, AnyError> {
    Module::MAIN.any_cast_copy::<T>(any)
}

/// `any_cast<U>( any&& )`: `static_cast<U>( std::move( *p ) )`, the contained object moved
/// out (it stays contained, moved-from), or `bad_any_cast`.
pub fn any_cast_move<T: AnyType>(any: &mut KiAny) -> Result<T, AnyError> {
    Module::MAIN.any_cast_move::<T>(any)
}

impl<T: AnyType> CastTarget for T {
    type Value = T;
    const TYPE: TypeInfo = T::TYPE;
    const INTERNAL_STORAGE: bool = use_internal_storage::<T>();
}
