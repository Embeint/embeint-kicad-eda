// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/project_pcb.h`: `PROJECT_PCB`, the static PCB accessors of a project.
//!
//! Every static member, and the static `s_libAdapterMutex`, is defined in
//! `pcbnew/project_pcb.cpp`, owned by [`PCBNEW_UI_P068`]. [`ProjectPcbApi`] is the interface,
//! with the header's default argument `updateProjDir = false` of `Get3DCacheManager` as a
//! provided method; [`ProjectPcb`] is the production implementation. The private inline
//! constructor `PROJECT_PCB() {}` has an empty body and no members to set.

use crate::{unported, Result, PCBNEW_UI_P068};

/// An opaque `PROJECT*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectRef(pub u64);

/// An opaque `FOOTPRINT_LIBRARY_ADAPTER*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FootprintLibraryAdapterRef(pub u64);

/// An opaque `S3D_CACHE*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct S3dCacheRef(pub u64);

/// An opaque `FILENAME_RESOLVER*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilenameResolverRef(pub u64);

/// The static members of `PROJECT_PCB`.
pub trait ProjectPcbApi {
    /// `static FOOTPRINT_LIBRARY_ADAPTER* FootprintLibAdapter( PROJECT* aProject )`.
    fn footprint_lib_adapter(
        &mut self,
        project: Option<ProjectRef>,
    ) -> Result<Option<FootprintLibraryAdapterRef>>;

    /// `static S3D_CACHE* Get3DCacheManager( PROJECT* aProject, bool updateProjDir )`.
    fn get_3d_cache_manager(
        &mut self,
        project: Option<ProjectRef>,
        update_proj_dir: bool,
    ) -> Result<Option<S3dCacheRef>>;

    /// `Get3DCacheManager( aProject )`: the default argument `updateProjDir = false`.
    fn get_3d_cache_manager_default(
        &mut self,
        project: Option<ProjectRef>,
    ) -> Result<Option<S3dCacheRef>> {
        self.get_3d_cache_manager(project, false)
    }

    /// `static void Cleanup3DCache( PROJECT* aProject )`.
    fn cleanup_3d_cache(&mut self, project: Option<ProjectRef>) -> Result<()>;

    /// `static FILENAME_RESOLVER* Get3DFilenameResolver( PROJECT* aProject )`.
    fn get_3d_filename_resolver(
        &mut self,
        project: Option<ProjectRef>,
    ) -> Result<Option<FilenameResolverRef>>;
}

/// `class PROJECT_PCB`: the production bodies, in `pcbnew/project_pcb.cpp`.
#[derive(Debug)]
pub struct ProjectPcb {
    _private: (),
}

impl ProjectPcb {
    /// `PROJECT_PCB() {}` (private): the empty body. The port exposes it so a host can reach
    /// the static members through [`ProjectPcbApi`].
    pub const fn new() -> Self {
        Self { _private: () }
    }
}

impl Default for ProjectPcb {
    fn default() -> Self {
        Self::new()
    }
}

impl ProjectPcbApi for ProjectPcb {
    fn footprint_lib_adapter(
        &mut self,
        _project: Option<ProjectRef>,
    ) -> Result<Option<FootprintLibraryAdapterRef>> {
        // UNPORTED(pcbnew.application.ui.p068): PROJECT_PCB::FootprintLibAdapter(PROJECT*)
        unported("PROJECT_PCB::FootprintLibAdapter(PROJECT*)", PCBNEW_UI_P068)
    }

    fn get_3d_cache_manager(
        &mut self,
        _project: Option<ProjectRef>,
        _update_proj_dir: bool,
    ) -> Result<Option<S3dCacheRef>> {
        // UNPORTED(pcbnew.application.ui.p068): PROJECT_PCB::Get3DCacheManager(PROJECT*, bool)
        unported(
            "PROJECT_PCB::Get3DCacheManager(PROJECT*, bool)",
            PCBNEW_UI_P068,
        )
    }

    fn cleanup_3d_cache(&mut self, _project: Option<ProjectRef>) -> Result<()> {
        // UNPORTED(pcbnew.application.ui.p068): PROJECT_PCB::Cleanup3DCache(PROJECT*)
        unported("PROJECT_PCB::Cleanup3DCache(PROJECT*)", PCBNEW_UI_P068)
    }

    fn get_3d_filename_resolver(
        &mut self,
        _project: Option<ProjectRef>,
    ) -> Result<Option<FilenameResolverRef>> {
        // UNPORTED(pcbnew.application.ui.p068): PROJECT_PCB::Get3DFilenameResolver(PROJECT*)
        unported(
            "PROJECT_PCB::Get3DFilenameResolver(PROJECT*)",
            PCBNEW_UI_P068,
        )
    }
}
