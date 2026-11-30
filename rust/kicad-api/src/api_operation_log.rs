// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/api/api_operation_log.h` (fork source `3cd2c9afc6`; absent from the upstream pin):
//! `class API_OPERATION_LOG`, the outcomes of API mutations that carried
//! `ApiRequestHeader.operation_id`.
//!
//! One log per process in C++ (`Instance()`); here the host owns it. Only used on the UI
//! thread. The out-of-line members are in `common/api/api_operation_log.cpp` (unit
//! [`API_OPERATION_LOG_CPP_UNIT`]).

use alloc::collections::{BTreeMap, VecDeque};
use alloc::vec::Vec;

use crate::{ApiError, API_OPERATION_LOG_CPP_UNIT};

/// `API_OPERATION_LOG::CAPACITY`: operations remembered; the oldest is forgotten when a new one
/// would exceed this.
pub const CAPACITY: usize = 1024;

/// `API_OPERATION_LOG::MAX_ID_LENGTH`: the longest operation id accepted.
pub const MAX_ID_LENGTH: usize = 128;

/// `API_OPERATION_LOG`. `E` is `kiapi::common::commands::OperationStatusResponse`, a
/// generated protobuf message. Keys are the `std::string` bytes; [`Vec<u8>`]'s order is
/// `std::less<std::string>` (`char_traits<char>::compare`, an unsigned byte comparison, then
/// length).
#[derive(Debug, PartialEq, Eq)]
pub struct ApiOperationLog<E> {
    /// `std::map<std::string, OperationStatusResponse> m_entries`.
    pub entries: BTreeMap<Vec<u8>, E>,
    /// `std::deque<std::string> m_order`.
    pub order: VecDeque<Vec<u8>>,
}

fn unported(upstream: &'static str) -> ApiError {
    // UNPORTED(common.api.application.pure.p001): the named API_OPERATION_LOG member.
    ApiError::Unported {
        upstream,
        unit: API_OPERATION_LOG_CPP_UNIT,
    }
}

impl<E> ApiOperationLog<E> {
    /// `API_OPERATION_LOG() = default` (private in C++, reached through `Instance()`): an empty
    /// map and an empty deque. Neither allocates.
    pub const fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
            order: VecDeque::new(),
        }
    }

    /// `bool Contains( const std::string& aId ) const { return m_entries.contains( aId ); }`.
    pub fn contains(&self, id: &[u8]) -> bool {
        self.entries.contains_key(id)
    }

    /// `static API_OPERATION_LOG& Instance()`.
    pub fn instance() -> Result<Self, ApiError> {
        Err(unported("API_OPERATION_LOG::Instance"))
    }

    /// `static std::optional<std::string> CheckId( const std::string& aId )`: an error message
    /// if `id` is not a usable operation id.
    pub fn check_id(id: &[u8]) -> Result<Option<Vec<u8>>, ApiError> {
        let _ = id;
        Err(unported("API_OPERATION_LOG::CheckId"))
    }

    /// `void Record( const OperationStatusResponse& aEntry )`.
    pub fn record(&mut self, entry: &E) -> Result<(), ApiError> {
        let _ = entry;
        Err(unported("API_OPERATION_LOG::Record"))
    }

    /// `void Resolve( const std::string& aId, OperationState aState,
    /// const std::string& aRevisionAfter, const std::string& aMessage )`. `S` is the generated
    /// `kiapi::common::commands::OperationState` enumeration.
    pub fn resolve<S>(
        &mut self,
        id: &[u8],
        state: S,
        revision_after: &[u8],
        message: &[u8],
    ) -> Result<(), ApiError> {
        let _ = (id, state, revision_after, message);
        Err(unported("API_OPERATION_LOG::Resolve"))
    }

    /// `OperationStatusResponse Find( const std::string& aId ) const`.
    pub fn find(&self, id: &[u8]) -> Result<E, ApiError> {
        let _ = id;
        Err(unported("API_OPERATION_LOG::Find"))
    }

    /// `void Clear()`.
    pub fn clear(&mut self) -> Result<(), ApiError> {
        Err(unported("API_OPERATION_LOG::Clear"))
    }
}

impl<E> Default for ApiOperationLog<E> {
    fn default() -> Self {
        Self::new()
    }
}
