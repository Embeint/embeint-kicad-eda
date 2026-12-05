// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! POLYGON_GEOM_MANAGER's seven inline bodies, including CLIENT's empty virtual destructor.
//! All construction, validation, point editing, callback sequencing and leader computation
//! are out of line in common.preview_items.application.ui.p002, not owned by this header.
use crate::two_point_geom_manager::LeaderMode;
use crate::{unported, PreviewResult, PREVIEW_SOURCES_P002_UNIT};
use kicad_math::shape_line_chain::ShapeLineChain;

/// The listener borrows the manager during each call. Rust trait-object destruction calls
/// the implementor's Drop and then the empty CLIENT base destructor, without allocation.
pub trait PolygonClient {
    fn on_first_point(&mut self, manager: &mut PolygonGeomManager<'_>) -> PreviewResult<bool>;
    fn on_geometry_change(&mut self, manager: &PolygonGeomManager<'_>) -> PreviewResult<()>;
    fn on_complete(&mut self, manager: &PolygonGeomManager<'_>) -> PreviewResult<()>;
}

/// Borrowed CLIENT& and owned genuine accepted chains, as in the native class. No cloning
/// or allocation occurs when these getters return their const references.
pub struct PolygonGeomManager<'a> {
    client: &'a mut dyn PolygonClient,
    leader_mode: LeaderMode,
    intersections_allowed: bool,
    locked_points: ShapeLineChain,
    leader_points: ShapeLineChain,
    loop_points: ShapeLineChain,
}

impl<'a> PolygonGeomManager<'a> {
    pub fn new(_client: &'a mut dyn PolygonClient) -> PreviewResult<Self> {
        // UNPORTED(common.preview_items.application.ui.p002): POLYGON_GEOM_MANAGER constructor
        unported(
            "POLYGON_GEOM_MANAGER::POLYGON_GEOM_MANAGER",
            PREVIEW_SOURCES_P002_UNIT,
        )
    }
    /// Explicit native member fixture; does not qualify the unavailable public constructor.
    pub fn from_members(
        client: &'a mut dyn PolygonClient,
        leader_mode: LeaderMode,
        intersections_allowed: bool,
        locked_points: ShapeLineChain,
        leader_points: ShapeLineChain,
        loop_points: ShapeLineChain,
    ) -> Self {
        Self {
            client,
            leader_mode,
            intersections_allowed,
            locked_points,
            leader_points,
            loop_points,
        }
    }
    pub fn get_leader_mode(&self) -> LeaderMode {
        self.leader_mode
    }
    /// The pinned header ignores aEnabled and always enables intersections.
    pub fn allow_intersections(&mut self, _enabled: bool) {
        self.intersections_allowed = true;
    }
    pub fn intersections_allowed(&self) -> bool {
        self.intersections_allowed
    }
    pub fn get_locked_in_points(&self) -> &ShapeLineChain {
        &self.locked_points
    }
    pub fn get_leader_line_points(&self) -> &ShapeLineChain {
        &self.leader_points
    }
    pub fn get_loop_line_points(&self) -> &ShapeLineChain {
        &self.loop_points
    }
    /// The listener reference for the source owner's continuation; no invocation in a header body.
    pub fn client(&mut self) -> &mut dyn PolygonClient {
        self.client
    }
}
