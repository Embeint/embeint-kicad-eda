// SPDX-License-Identifier: GPL-3.0-or-later
//! The local `ki::any a( static_cast<T>( aParam ) )` of the forwarding templates.
//! Reuses the accepted AnyType lifecycle, TypeInfo and ABI storage selection. A generic
//! wrapper needs no erased Box: small objects live inline and external objects use
//! fallible Vec storage. Neither storage allocation nor host exceptions are swallowed.
use crate::{Error, Result};
use alloc::vec::Vec;
use core::any::Any;
use kicad_include_pure::ki_any::{use_internal_storage, AnyType, Thrown, TypeInfo};

pub trait Parameter {
    fn type_info(&self) -> TypeInfo;
    fn value(&self) -> Option<&dyn Any>;
    fn has_value(&self) -> bool {
        self.value().is_some()
    }
}
pub struct Empty;
impl Parameter for Empty {
    fn type_info(&self) -> TypeInfo {
        TypeInfo::VOID
    }
    fn value(&self) -> Option<&dyn Any> {
        None
    }
}

/// This hook covers the C++ allocation before an external contained object is built.
/// A host can inject bad_alloc; the actual portable allocation is fallible as well.
pub trait Allocation {
    fn external_parameter(&mut self) -> Result<()> {
        Ok(())
    }
}
impl Allocation for () {}

enum Storage<T> {
    Inline(Option<T>),
    External(Vec<T>),
}
pub struct TypedAny<T: AnyType> {
    storage: Storage<T>,
    destroy_on_drop: bool,
}
impl<T: AnyType> TypedAny<T> {
    fn new(storage: Storage<T>) -> Self {
        Self {
            storage,
            destroy_on_drop: true,
        }
    }
    fn invoke<R>(mut self, f: impl FnOnce(&dyn Parameter) -> Result<R>) -> Result<R> {
        let result = f(&self);
        // Termination never returns into C++ destruction. Rust backing storage
        // still releases normally, without invoking the modeled ~T callback.
        if matches!(result, Err(Error::Terminate)) {
            self.destroy_on_drop = false;
        }
        result
    }
    fn move_value(value: &mut T) -> Result<T> {
        value.take().map_err(|e| {
            if T::NOTHROW_MOVE {
                Error::Terminate
            } else {
                thrown(e)
            }
        })
    }
    fn from_forwarded(value: &mut T, allocator: &mut impl Allocation) -> Result<Self> {
        if use_internal_storage::<T>() {
            Ok(Self::new(Storage::Inline(Some(Self::move_value(value)?))))
        } else {
            allocator.external_parameter()?;
            let mut storage = Vec::new();
            storage
                .try_reserve_exact(1)
                .map_err(|_| Error::Resource("ki::any external allocation"))?;
            storage.push(Self::move_value(value)?);
            Ok(Self::new(Storage::External(storage)))
        }
    }
    fn from_reference(value: &T, allocator: &mut impl Allocation) -> Result<Self> {
        if use_internal_storage::<T>() {
            Ok(Self::new(Storage::Inline(Some(
                value.copy().map_err(thrown)?,
            ))))
        } else {
            allocator.external_parameter()?;
            let mut storage = Vec::new();
            storage
                .try_reserve_exact(1)
                .map_err(|_| Error::Resource("ki::any external allocation"))?;
            storage.push(value.copy().map_err(thrown)?);
            Ok(Self::new(Storage::External(storage)))
        }
    }
}
impl<T: AnyType> Parameter for TypedAny<T> {
    fn type_info(&self) -> TypeInfo {
        T::TYPE
    }
    fn value(&self) -> Option<&dyn Any> {
        match &self.storage {
            Storage::Inline(v) => v.as_ref().map(|v| v as &dyn Any),
            Storage::External(v) => v.first().map(|v| v as &dyn Any),
        }
    }
}
impl<T: AnyType> Drop for TypedAny<T> {
    fn drop(&mut self) {
        if !self.destroy_on_drop {
            return;
        }
        let value = match &mut self.storage {
            Storage::Inline(v) => v.take(),
            Storage::External(v) => v.pop(),
        };
        if let Some(value) = value {
            value.destroy();
        }
    }
}
fn thrown(error: Thrown) -> Error {
    Error::Thrown(error)
}

/// `T` by value and explicitly specified reference `T`. Trait constants describe
/// *C++* conversions, independently of the Rust payload's representation.
pub trait Argument {
    const CAN_FORM_POINTER: bool = true;
    const CONVERTIBLE_TO_COMMIT: bool;
    const POINTER_CONVERTIBLE_TO_COMMIT: bool;
    /// Cleanup of a by-value argument if overload conversion fails before the
    /// header body is entered. Reference arguments have no such owned object.
    fn destroy_argument(self);
    fn with_parameter<R>(
        self,
        allocator: &mut impl Allocation,
        f: impl FnOnce(&dyn Parameter) -> Result<R>,
    ) -> Result<R>;
}
/// Deduced `T` (by value). `C` models is_convertible_v<T, COMMIT*> and `P` models
/// is_convertible_v<T*, COMMIT*>; the name overload intentionally tests the latter.
pub struct ValueArgument<T: AnyType, const C: bool = false, const P: bool = false>(pub T);
impl<T: AnyType, const C: bool, const P: bool> Argument for ValueArgument<T, C, P> {
    const CONVERTIBLE_TO_COMMIT: bool = C;
    const POINTER_CONVERTIBLE_TO_COMMIT: bool = P;
    fn destroy_argument(self) {
        self.0.destroy();
    }
    fn with_parameter<R>(
        self,
        allocator: &mut impl Allocation,
        f: impl FnOnce(&dyn Parameter) -> Result<R>,
    ) -> Result<R> {
        let result = match self.0.copy() {
            // static_cast<T>(aParam), aParam is an lvalue
            Err(e) => Err(thrown(e)),
            Ok(mut temporary) => {
                let any = TypedAny::from_forwarded(&mut temporary, allocator);
                if matches!(any, Err(Error::Terminate)) {
                    return Err(Error::Terminate);
                }
                temporary.destroy(); // end of the ki::any declaration's full expression
                match any {
                    Err(e) => Err(e),
                    Ok(any) => any.invoke(f),
                } // any dies before aParam
            }
        };
        if matches!(result, Err(Error::Terminate)) {
            return result;
        }
        self.0.destroy();
        result
    }
}
/// Explicit `T = const U&`/`U&`: the cast is a reference, ki::any copies directly.
pub struct ReferenceArgument<'a, T: AnyType, const C: bool = false, const P: bool = false>(
    pub &'a T,
);
impl<T: AnyType, const C: bool, const P: bool> Argument for ReferenceArgument<'_, T, C, P> {
    const CAN_FORM_POINTER: bool = false;
    const CONVERTIBLE_TO_COMMIT: bool = C;
    const POINTER_CONVERTIBLE_TO_COMMIT: bool = P;
    fn destroy_argument(self) {}
    fn with_parameter<R>(
        self,
        allocator: &mut impl Allocation,
        f: impl FnOnce(&dyn Parameter) -> Result<R>,
    ) -> Result<R> {
        let any = TypedAny::from_reference(self.0, allocator)?;
        any.invoke(f)
    }
}
