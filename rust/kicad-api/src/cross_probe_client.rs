// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/api/cross_probe_client.h`: `class CROSS_PROBE_CLIENT`, which routes cross-probe
//! messages between standalone KiCad instances over the IPC API.
//!
//! Every member is static and out-of-line in `common/api/cross_probe_client.cpp` (unit
//! [`API_COMMON_CPP_UNIT`]), including the definitions of `s_mutex` and `s_peers`. The static
//! peer map is a host-owned [`CrossProbeClient`] here (no global state); the mutex is the
//! host's. `F` is `FRAME_T` (`include/frame_type.h`), owned by another unit.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::{ApiError, API_COMMON_CPP_UNIT};

/// `CROSS_PROBE_CLIENT`'s static state.
#[derive(Debug, PartialEq, Eq)]
pub struct CrossProbeClient<F> {
    /// `static std::map<FRAME_T, std::string> s_peers`.
    pub peers: BTreeMap<F, Vec<u8>>,
}

fn unported(upstream: &'static str) -> ApiError {
    // UNPORTED(common.api.application.ui.p005): the named CROSS_PROBE_CLIENT member.
    ApiError::Unported {
        upstream,
        unit: API_COMMON_CPP_UNIT,
    }
}

impl<F> CrossProbeClient<F> {
    /// The definition `std::map<FRAME_T, std::string> CROSS_PROBE_CLIENT::s_peers;`.
    pub fn define() -> Result<Self, ApiError> {
        Err(unported("CROSS_PROBE_CLIENT::s_peers"))
    }

    /// `static bool SendToFrame( FRAME_T aTarget, const google::protobuf::Message& aRequest )`.
    /// `M` is the protobuf message.
    pub fn send_to_frame<M: ?Sized>(&self, target: F, request: &M) -> Result<bool, ApiError> {
        let _ = (target, request);
        Err(unported("CROSS_PROBE_CLIENT::SendToFrame"))
    }

    /// `static void AnnounceToPrimary( FRAME_T aFrameType )`.
    pub fn announce_to_primary(&self, frame_type: F) -> Result<(), ApiError> {
        let _ = frame_type;
        Err(unported("CROSS_PROBE_CLIENT::AnnounceToPrimary"))
    }

    /// `static void RegisterPeer( FRAME_T aFrameType, const std::string& aSocketPath )`.
    pub fn register_peer(&mut self, frame_type: F, socket_path: &[u8]) -> Result<(), ApiError> {
        let _ = (frame_type, socket_path);
        Err(unported("CROSS_PROBE_CLIENT::RegisterPeer"))
    }

    /// `static bool IsOnStandardSocketPath()`.
    pub fn is_on_standard_socket_path() -> Result<bool, ApiError> {
        Err(unported("CROSS_PROBE_CLIENT::IsOnStandardSocketPath"))
    }
}
