// SPDX-License-Identifier: GPL-3.0-or-later
//! The libstdc++ (GCC 13.3) `std::any` and `std::type_info` behaviour `property_holder.h`
//! observes.
//!
//! - [`TypeInfo`] is a `std::type_info`: the type's mangled name (`__name`, which carries a
//!   leading `'*'` for a type with internal linkage) and its identity. `name()` drops the `'*'`.
//!   `operator==` is `<typeinfo>`'s inline form for ELF targets
//!   (`__GXX_TYPEINFO_EQUALITY_INLINE`, `!__GXX_MERGED_TYPEINFO_NAMES`): the same object, or
//!   `__name[0] != '*' && strcmp( __name, __arg.name() ) == 0`. The same object is the same
//!   Rust type.
//! - [`StdAny`] is a `std::any`: empty, or holding one copy-constructible value. `type()` is
//!   `typeid( void )` when empty.
//! - [`any_cast_ref`] is `std::any_cast<T>( const any* )` through `__any_caster`: accepted when
//!   the stored value's manager is `_Manager<T>::_S_manage` (the same Rust type) or when
//!   `type() == typeid( T )`. The second test also accepts a distinct type whose `type_info`
//!   compares equal; reading through that pointer would be undefined, so it is refused.
//! - [`AnyAssign`] is the overload resolution of `any = std::forward<T>( aValue )`: a `std::any`
//!   argument selects `operator=( any&& )` (the argument replaces the contents, empty or not),
//!   any other value `operator=( T&& )`, which stores a `std::decay_t<T>` copy.

use crate::{undefined, Error, Result};
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::any::{Any, TypeId};

/// A type with a `std::type_info`: its mangled name as `typeid( T ).__name` holds it.
pub trait StdType: 'static {
    /// The mangled name (Itanium ABI), with a leading `'*'` for internal linkage.
    const TYPE_NAME: &'static [u8];
}

/// A copy constructor that may fail (the reference throws `std::bad_alloc`).
pub trait CopyConstructible: Sized {
    /// `T( const T& )`.
    fn copy(&self) -> Result<Self>;
}

/// A type `std::any` may hold: copy-constructible, with a `type_info`.
pub trait AnyValue: StdType + CopyConstructible {}

/// `std::type_info`.
#[derive(Clone, Copy, Debug)]
pub struct TypeInfo {
    id: TypeId,
    mangled: &'static [u8],
}

impl TypeInfo {
    /// `typeid( T )`.
    pub fn of<T: StdType>() -> Self {
        Self {
            id: TypeId::of::<T>(),
            mangled: T::TYPE_NAME,
        }
    }

    /// `name()`: `__name[0] == '*' ? __name + 1 : __name`.
    pub fn name(&self) -> &'static [u8] {
        match self.mangled.split_first() {
            Some((b'*', rest)) => rest,
            _ => self.mangled,
        }
    }
}

impl PartialEq for TypeInfo {
    /// `type_info::operator==`: the same object, or a name without `'*'` equal to the other's
    /// `name()`.
    fn eq(&self, other: &Self) -> bool {
        if self.id == other.id {
            return true;
        }
        self.mangled.first() != Some(&b'*') && self.mangled == other.name()
    }
}

/// `void`, for `typeid( void )` (`std::any::type()` of an empty `std::any`).
#[derive(Debug)]
pub enum Void {}

impl StdType for Void {
    const TYPE_NAME: &'static [u8] = b"v";
}

macro_rules! scalar {
    ($t:ty, $name:expr) => {
        impl StdType for $t {
            const TYPE_NAME: &'static [u8] = $name;
        }
        impl CopyConstructible for $t {
            fn copy(&self) -> Result<Self> {
                Ok(*self)
            }
        }
        impl AnyValue for $t {}
        impl AnyAssign for $t {
            fn assign_to(self, target: &mut StdAny) -> Result<()> {
                target.store(self)
            }
        }
    };
}

scalar!(bool, b"b");
scalar!(i32, b"i");
scalar!(u32, b"j");
// `long long`: the port's i64 stands for `long long` (`x`), not `long` (`l`).
scalar!(i64, b"x");
scalar!(f64, b"d");
scalar!(f32, b"f");

/// A byte buffer copied with a refused allocation reported.
fn copy_bytes(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut copy = Vec::new();
    copy.try_reserve_exact(bytes.len())
        .map_err(|_| Error::BadAlloc)?;
    copy.extend_from_slice(bytes);
    Ok(copy)
}

/// `std::string` (`std::__cxx11::basic_string<char>`): a byte sequence.
#[derive(Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StdString(pub Vec<u8>);

impl StdString {
    /// `std::string( const std::string& )` from bytes.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Ok(Self(copy_bytes(bytes)?))
    }
}

impl StdType for StdString {
    const TYPE_NAME: &'static [u8] = b"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE";
}

impl CopyConstructible for StdString {
    fn copy(&self) -> Result<Self> {
        Self::from_bytes(&self.0)
    }
}

impl AnyValue for StdString {}

impl AnyAssign for StdString {
    fn assign_to(self, target: &mut StdAny) -> Result<()> {
        target.store(self)
    }
}

/// `const char*` to a NUL-terminated array that outlives the holder (a string literal decays
/// to it: `SetProperty( key, "text" )` stores a `const char*`). The port keeps the bytes before
/// the terminator; copying the pointer is copying them, as the array is never written.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct CStrPtr(pub Vec<u8>);

impl CStrPtr {
    /// A pointer to `bytes` (up to their first NUL).
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
        Ok(Self(copy_bytes(bytes.get(..end).ok_or(Error::Invariant)?)?))
    }
}

impl StdType for CStrPtr {
    const TYPE_NAME: &'static [u8] = b"PKc";
}

impl CopyConstructible for CStrPtr {
    fn copy(&self) -> Result<Self> {
        Ok(Self(copy_bytes(&self.0)?))
    }
}

impl AnyValue for CStrPtr {}

impl AnyAssign for CStrPtr {
    fn assign_to(self, target: &mut StdAny) -> Result<()> {
        target.store(self)
    }
}

/// The object-safe face of a held value: its manager's operations.
trait Held: Any {
    fn copy_box(&self) -> Result<Box<dyn Held>>;
    fn type_info(&self) -> TypeInfo;
    fn as_any(&self) -> &dyn Any;
}

impl<T: AnyValue> Held for T {
    fn copy_box(&self) -> Result<Box<dyn Held>> {
        Ok(Box::new(self.copy()?))
    }
    fn type_info(&self) -> TypeInfo {
        TypeInfo::of::<T>()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `std::any`.
#[derive(Default)]
pub struct StdAny {
    held: Option<Box<dyn Held>>,
}

impl core::fmt::Debug for StdAny {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("StdAny")
            .field("type", &self.type_info().name())
            .finish()
    }
}

impl StdAny {
    /// `any()`: empty.
    pub const fn new() -> Self {
        Self { held: None }
    }

    /// `any( T&& )`: holding `value`.
    pub fn from_value<T: AnyValue>(value: T) -> Self {
        Self {
            held: Some(Box::new(value)),
        }
    }

    /// `has_value()`.
    pub fn has_value(&self) -> bool {
        self.held.is_some()
    }

    /// `type()`: the held value's `type_info`, `typeid( void )` when empty.
    pub fn type_info(&self) -> TypeInfo {
        match &self.held {
            Some(held) => held.type_info(),
            None => TypeInfo::of::<Void>(),
        }
    }

    /// `any( const any& )`.
    pub fn try_clone(&self) -> Result<Self> {
        Ok(Self {
            held: match &self.held {
                Some(held) => Some(held.copy_box()?),
                None => None,
            },
        })
    }

    /// `*this = any( std::forward<T>( aValue ) )`.
    fn store<T: AnyValue>(&mut self, value: T) -> Result<()> {
        self.held = Some(Box::new(value));
        Ok(())
    }
}

impl StdType for StdAny {
    const TYPE_NAME: &'static [u8] = b"St3any";
}

impl CopyConstructible for StdAny {
    fn copy(&self) -> Result<Self> {
        self.try_clone()
    }
}

/// `any = std::forward<T>( aValue )` for an argument of type `T`.
pub trait AnyAssign {
    /// Assign `self` to `target` with the overload `T` selects.
    fn assign_to(self, target: &mut StdAny) -> Result<()>;
}

impl AnyAssign for StdAny {
    /// `any& operator=( any&& __rhs )`: the contents of `self` replace `target`'s.
    fn assign_to(self, target: &mut StdAny) -> Result<()> {
        *target = self;
        Ok(())
    }
}

/// `std::any_cast<T>( const any* )`: the held `T`, or `None` (`nullptr`).
pub fn any_cast_ref<T: StdType>(any: &StdAny) -> Result<Option<&T>> {
    let Some(held) = &any.held else {
        // _M_manager is null and type() is typeid( void ), which no T equals.
        return Ok(None);
    };
    if held.as_any().type_id() == TypeId::of::<T>() {
        return Ok(held.as_any().downcast_ref::<T>());
    }
    if held.type_info() == TypeInfo::of::<T>() {
        return undefined("std::any_cast through a distinct type with an equal type_info");
    }
    Ok(None)
}
