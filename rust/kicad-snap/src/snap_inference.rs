// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/snap/include/snap/snap_inference.h.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `snap/snap_inference.h`: the object paths, bounds and alignment points an editor offers for
//! inference, and the `SNAP_INFERENCE_PROVIDER` that collects candidates from them.
//!
//! The header's own bodies are the default member initializers. Every member function of
//! `SNAP_INFERENCE_PROVIDER` is defined in `snap_inference.cpp`; each returns
//! [`SnapError::Unported`](crate::SnapError) naming `libs.snap.application.ui.p001`.
use crate::snap_resolver::{SnapCandidate, SnapSourceContext, SnapStableId, SnapTargetId};
use crate::{unported, SnapFallible};
use kicad_math::intersection::IntersectableGeom;
use kicad_math::{Box2I, Vector2I};

/// `SNAP_OBJECT_PATH`. Its `INTERSECTABLE_GEOM` member has no default (the first alternative,
/// `LINE`, has no default constructor), so the type has no default constructor either; the
/// aggregate initialization `SNAP_OBJECT_PATH{ id, geometry }` is [`SnapObjectPath::new`],
/// with both flags at their initializers (false).
#[derive(Debug)]
pub struct SnapObjectPath {
    pub id: SnapStableId,
    pub geometry: IntersectableGeom,
    pub intrinsic: bool,
    pub active_extension: bool,
}

impl SnapObjectPath {
    /// `SNAP_OBJECT_PATH{ aId, aGeometry }`: `intrinsic` and `activeExtension` false.
    pub fn new(id: SnapStableId, geometry: IntersectableGeom) -> Self {
        Self {
            id,
            geometry,
            intrinsic: false,
            active_extension: false,
        }
    }
}

/// `SNAP_OBJECT_BOUNDS`. `Default`: the default id, `BOX2I()` and no parent.
#[derive(Clone, Copy, Debug, Default)]
pub struct SnapObjectBounds {
    pub id: SnapStableId,
    pub bounds: Box2I,
    pub parent: Option<SnapTargetId>,
}

/// `SNAP_ALIGNMENT_POINT`: a named point a parent object offers for alignment, such as a pad
/// center or a pin end. `Default`: the default id, (0, 0) and no parent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SnapAlignmentPoint {
    pub id: SnapStableId,
    pub position: Vector2I,
    pub parent: Option<SnapTargetId>,
}

/// `SNAP_INFERENCE_PROVIDER`. `Default`: four empty lists.
///
/// The lists are private in C++ and only the out-of-line bodies read them; the read-only views
/// below expose them to the parity adapter, which reads the C++ members through explicit
/// member-pointer instantiation. The three private `eligible` overloads are called only by
/// those bodies and arrive with them.
#[derive(Debug, Default)]
pub struct SnapInferenceProvider {
    paths: Vec<SnapObjectPath>,
    bounds: Vec<SnapObjectBounds>,
    alignment_points: Vec<SnapAlignmentPoint>,
    active_extensions: Vec<SnapStableId>,
}

impl SnapInferenceProvider {
    /// `m_paths`.
    pub fn paths(&self) -> &[SnapObjectPath] {
        &self.paths
    }

    /// `m_bounds`.
    pub fn bounds(&self) -> &[SnapObjectBounds] {
        &self.bounds
    }

    /// `m_alignmentPoints`.
    pub fn alignment_points(&self) -> &[SnapAlignmentPoint] {
        &self.alignment_points
    }

    /// `m_activeExtensions`.
    pub fn active_extensions(&self) -> &[SnapStableId] {
        &self.active_extensions
    }

    /// `AddPath`.
    pub fn add_path(&mut self, _path: SnapObjectPath) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_INFERENCE_PROVIDER::AddPath
        unported("SNAP_INFERENCE_PROVIDER::AddPath")
    }

    /// `AddBounds`.
    pub fn add_bounds(&mut self, _bounds: SnapObjectBounds) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_INFERENCE_PROVIDER::AddBounds
        unported("SNAP_INFERENCE_PROVIDER::AddBounds")
    }

    /// `AddAlignmentPoint`.
    pub fn add_alignment_point(&mut self, _point: SnapAlignmentPoint) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_INFERENCE_PROVIDER::AddAlignmentPoint
        unported("SNAP_INFERENCE_PROVIDER::AddAlignmentPoint")
    }

    /// `Clear`.
    pub fn clear(&mut self) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_INFERENCE_PROVIDER::Clear
        unported("SNAP_INFERENCE_PROVIDER::Clear")
    }

    /// `ActivateExtension`.
    pub fn activate_extension(&mut self, _id: &SnapStableId) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_INFERENCE_PROVIDER::ActivateExtension
        unported("SNAP_INFERENCE_PROVIDER::ActivateExtension")
    }

    /// `ClearExtensions`.
    pub fn clear_extensions(&mut self) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_INFERENCE_PROVIDER::ClearExtensions
        unported("SNAP_INFERENCE_PROVIDER::ClearExtensions")
    }

    /// `CollectObjectGeometry`.
    pub fn collect_object_geometry(
        &self,
        _context: &SnapSourceContext,
        _radius: i32,
    ) -> SnapFallible<Vec<SnapCandidate>> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_INFERENCE_PROVIDER::CollectObjectGeometry
        unported("SNAP_INFERENCE_PROVIDER::CollectObjectGeometry")
    }

    /// `CollectTangentNormal`.
    pub fn collect_tangent_normal(
        &self,
        _context: &SnapSourceContext,
        _radius: i32,
        _tangent_enabled: bool,
        _normal_enabled: bool,
    ) -> SnapFallible<Vec<SnapCandidate>> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_INFERENCE_PROVIDER::CollectTangentNormal
        unported("SNAP_INFERENCE_PROVIDER::CollectTangentNormal")
    }

    /// `CollectAlignment`.
    pub fn collect_alignment(
        &self,
        _context: &SnapSourceContext,
        _radius: i32,
    ) -> SnapFallible<Vec<SnapCandidate>> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_INFERENCE_PROVIDER::CollectAlignment
        unported("SNAP_INFERENCE_PROVIDER::CollectAlignment")
    }

    /// `CollectEqualSpacing`.
    pub fn collect_equal_spacing(
        &self,
        _context: &SnapSourceContext,
        _radius: i32,
    ) -> SnapFallible<Vec<SnapCandidate>> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_INFERENCE_PROVIDER::CollectEqualSpacing
        unported("SNAP_INFERENCE_PROVIDER::CollectEqualSpacing")
    }
}
