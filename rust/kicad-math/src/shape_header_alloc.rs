// SPDX-License-Identifier: GPL-3.0-or-later
//! Host allocation boundary for the p006 shapes. There is no global/default allocator.
//! Every constructor requires a backend; copies retain it. The backend must allocate storage
//! before calling `construct` exactly once, propagate construction errors, and release storage
//! on error. A failed allocation must return `Allocation` without calling `construct`.
//! The backend owns the fixed object allocation; dynamic member allocations use the accepted
//! fallible storage operations. Portable code never manufactures allocation failure.
use crate::shape::{Shape, ShapeResult};

pub type ShapeAllocator<T> =
    fn(construct: &mut dyn FnMut() -> ShapeResult<T>) -> ShapeResult<Box<dyn Shape>>;
