// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/git/git_editor_snapshot.h`: values only, no filesystem or Git service.
use crate::frame_type::FrameT;
use alloc::collections::BTreeMap;
use kicad_map_helpers::wx_string::WxString;
pub const UNIT: &str = "include.git.application.pure.p001";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileStamp {
    pub modified: i64,
    pub size: i64,
}
#[derive(Debug, Default, PartialEq, Eq)]
pub struct DocumentSnapshot {
    pub files: BTreeMap<WxString, FileStamp>,
}
#[derive(Debug, Default, PartialEq, Eq)]
pub struct EditorSnapshot {
    pub editors: BTreeMap<FrameT, DocumentSnapshot>,
    pub settings: DocumentSnapshot,
}
