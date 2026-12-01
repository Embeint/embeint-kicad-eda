// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/api/serializable.h`: `class SERIALIZABLE`.

use crate::{ApiError, API_COMMON_CPP_UNIT};

/// `SERIALIZABLE`, the interface of objects that serialise to protobuf messages.
///
/// The header forward-declares `google::protobuf::Any`; its contents belong to the protobuf
/// runtime, so the container is the implementor's [`Serializable::Any`] type.
///
/// `virtual ~SERIALIZABLE() = default` is the implementor's `Drop`: destroying a
/// `Box<dyn Serializable<Any = A>>` (C++ `delete` through a `SERIALIZABLE*`) runs the most
/// derived destructor, then the members, then the empty base destructor.
pub trait Serializable {
    /// The `google::protobuf::Any` message type.
    type Any: ?Sized;

    /// `virtual void Serialize( google::protobuf::Any& aContainer ) const`. The base body is
    /// out-of-line in `common/api/serializable.cpp`.
    fn serialize(&self, container: &mut Self::Any) -> Result<(), ApiError> {
        let _ = container;
        Err(unported("SERIALIZABLE::Serialize"))
    }

    /// `virtual bool Deserialize( const google::protobuf::Any& aContainer )`. The base body is
    /// out-of-line in `common/api/serializable.cpp`.
    fn deserialize(&mut self, container: &Self::Any) -> Result<bool, ApiError> {
        let _ = container;
        Err(unported("SERIALIZABLE::Deserialize"))
    }
}

fn unported(upstream: &'static str) -> ApiError {
    // UNPORTED(common.api.application.ui.p005): SERIALIZABLE::Serialize, SERIALIZABLE::Deserialize
    ApiError::Unported {
        upstream,
        unit: API_COMMON_CPP_UNIT,
    }
}
