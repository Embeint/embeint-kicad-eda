// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/snap/include/snap/snap_resolver.h.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `snap/snap_resolver.h`: the snap constants, enumerations, stable identifiers, candidates,
//! results and the `SNAP_RESOLVER` state.
//!
//! The header's own bodies are the default member initializers (each type's `Default`, or its
//! constructor where a member has no default), the defaulted `SNAP_STABLE_ID::operator==`
//! (`PartialEq`) and the lambda that initializes `SNAP_RESOLVER::m_clock`
//! ([`ResolverClock::HeaderDefault`]). Every other function is declared here and defined in
//! `snap_resolver.cpp`; each returns [`SnapError::Unported`](crate::SnapError) naming
//! `libs.snap.application.ui.p001`.
//!
//! The header's default arguments (`aFeatureIndex = 0`, `aSolutionBranch = 0`) are applied by
//! callers; the Rust functions take every argument explicitly.
use crate::{unported, SnapFallible};
use kicad_core::profile::{Nanoseconds, TimePoint};
use kicad_core::throttle::SteadyClock;
use kicad_math::intersection::IntersectableGeom;
use kicad_math::Box2I;
use kicad_math::{Vector2D, Vector2I};

/// `SNAP_SCREEN_RADIUS`: the screen-space radius (px) inside which a candidate is snappable.
pub const SNAP_SCREEN_RADIUS: f64 = 25.0;

/// `SNAP_DEFAULT_RANKING_HYSTERESIS`: `5.0 / SNAP_SCREEN_RADIUS`, the correctly rounded
/// quotient the constant expression evaluates to.
pub const SNAP_DEFAULT_RANKING_HYSTERESIS: f64 = 5.0 / SNAP_SCREEN_RADIUS;

/// A scoped enumeration of the header. Every `enum class` has the fixed underlying type `int`,
/// so each `int` is a value of the type: the named enumerators and any other `int` reached by
/// `static_cast`. The underlying `int` is the only, private, representation; equality compares
/// it, as `==` on the C++ enumeration does, and `Default` is value initialization (0).
macro_rules! snap_enum {
    ($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $variant:ident = $value:literal,)+ }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
        pub struct $name(i32);
        impl $name {
            $($(#[$vdoc])* pub const $variant: Self = Self($value);)+
            /// Every enumerator with its name, in declaration order.
            pub const ENUMERATORS: &'static [(&'static str, Self)] =
                &[$((stringify!($variant), Self::$variant)),+];
            /// `static_cast` from the underlying `int`.
            pub const fn from_underlying(value: i32) -> Self {
                Self(value)
            }
            /// `static_cast<int>`.
            pub const fn underlying(self) -> i32 {
                self.0
            }
        }
        impl core::fmt::Debug for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                match Self::ENUMERATORS.iter().find(|(_, v)| v == self) {
                    Some((name, _)) => f.write_str(name),
                    None => write!(f, "{}({})", stringify!($name), self.0),
                }
            }
        }
    };
}

snap_enum! {
    /// `SNAP_EDITOR_PROFILE`.
    SnapEditorProfile {
        POINT_EDIT = 0,
        CONSTRAINED_MOVE = 1,
        DRAW = 2,
        RIGID_PLACEMENT = 3,
        PICKER = 4,
        VIEWER = 5,
        MEASUREMENT = 6,
    }
}

snap_enum! {
    /// `SNAP_PRIORITY_TIER`.
    SnapPriorityTier {
        AUTHORED_INTRINSIC = 0,
        ANGLE = 1,
        OBJECT = 2,
        GRID = 3,
        CURSOR = 4,
    }
}

snap_enum! {
    /// `SNAP_CANDIDATE_SUBTYPE`.
    SnapCandidateSubtype {
        INTRINSIC_ANCHOR = 0,
        CONSTRUCTED_POINT = 1,
        INTERSECTION = 2,
        TANGENT_NORMAL = 3,
        BBOX_LAYOUT = 4,
        FINITE_MANIFOLD = 5,
        ACTIVE_EXTENSION = 6,
        ANGLE_BRANCH = 7,
        GRID_AXIS = 8,
        CURSOR = 9,
    }
}

snap_enum! {
    /// `SNAP_RELATION`.
    SnapRelation {
        COINCIDENCE = 0,
        X_COORDINATE = 1,
        Y_COORDINATE = 2,
        POINT_ON_LINE = 3,
        POINT_ON_RAY = 4,
        POINT_ON_SEGMENT = 5,
        POINT_ON_CIRCLE = 6,
        POINT_ON_ARC = 7,
        ANGLE = 8,
        TANGENT = 9,
        NORMAL = 10,
        BBOX_ALIGNMENT = 11,
        BBOX_EQUAL_GAP = 12,
        GRID_X = 13,
        GRID_Y = 14,
    }
}

snap_enum! {
    /// `SNAP_RESULT_STATUS`.
    SnapResultStatus {
        SUCCESS = 0,
        BASE_CONFLICT = 1,
        INCOMPATIBLE = 2,
        NONCONVERGENT = 3,
        INVALID_GEOMETRY = 4,
        BUDGET_EXHAUSTED = 5,
    }
}

snap_enum! {
    /// `SNAP_ID_KIND`.
    SnapIdKind {
        ITEM_GEOMETRY = 0,
        INTRINSIC_ANCHOR = 1,
        CONSTRUCTED_ANCHOR = 2,
        SELF_SEGMENT = 3,
        SELF_ENDPOINT = 4,
        SELF_POINT = 5,
        CONSTRUCTION = 6,
        INTERSECTION = 7,
        TANGENT = 8,
        NORMAL = 9,
        ANGLE_BRANCH = 10,
        BOUNDS_X = 11,
        BOUNDS_Y = 12,
        ANCHOR_POINT_X = 13,
        ANCHOR_POINT_Y = 14,
        EQUAL_GAP_X = 15,
        EQUAL_GAP_Y = 16,
        COPY_GAP_X = 17,
        COPY_GAP_Y = 18,
        GRID_X = 19,
        GRID_Y = 20,
    }
}

snap_enum! {
    /// `SNAP_GUIDE_STYLE`.
    SnapGuideStyle {
        SNAP_LINE = 0,
        DIMENSION_BRACKET = 1,
    }
}

snap_enum! {
    /// `SNAP_REFERENCE_KIND`.
    SnapReferenceKind {
        NONE = 0,
        BOUNDS_FEATURE = 1,
        ANCHOR_POINT = 2,
    }
}

/// `operator<<( std::ostream&, SNAP_RESULT_STATUS )`, defined in snap_resolver.cpp.
pub fn format_result_status(_status: SnapResultStatus) -> SnapFallible<&'static str> {
    // UNPORTED(libs.snap.application.ui.p001): operator<<(std::ostream&, SNAP_RESULT_STATUS)
    unported("operator<<(std::ostream&, SNAP_RESULT_STATUS)")
}

/// `SNAP_TARGET_ID`: `std::array<uint8_t, 16>`, in source byte order.
pub type SnapTargetId = [u8; 16];

/// `SNAP_STABLE_ID`. `Default` is the member initializers: `ITEM_GEOMETRY`, a value-initialized
/// (all zero) target and both indices 0. `PartialEq` is the defaulted `operator==`: the four
/// members compared in declaration order, the target byte by byte; `!=` is its negation (the
/// C++20 rewritten candidate).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SnapStableId {
    pub kind: SnapIdKind,
    pub target: SnapTargetId,
    pub feature_index: i32,
    pub solution_branch: i32,
}

impl SnapStableId {
    /// `operator<`, defined in snap_resolver.cpp.
    pub fn lt(&self, _other: &Self) -> SnapFallible<bool> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_STABLE_ID::operator<
        unported("SNAP_STABLE_ID::operator<")
    }
}

/// `MakeDerivedSnapId( aKind, aSource, aFeatureIndex = 0, aSolutionBranch = 0 )`.
pub fn make_derived_snap_id(
    _kind: SnapIdKind,
    _source: &SnapStableId,
    _feature_index: i32,
    _solution_branch: i32,
) -> SnapFallible<SnapStableId> {
    // UNPORTED(libs.snap.application.ui.p001): MakeDerivedSnapId
    unported("MakeDerivedSnapId")
}

/// `MakeIntersectionSnapId( aFirst, aSecond, aSolutionBranch )`.
pub fn make_intersection_snap_id(
    _first: &SnapStableId,
    _second: &SnapStableId,
    _solution_branch: i32,
) -> SnapFallible<SnapStableId> {
    // UNPORTED(libs.snap.application.ui.p001): MakeIntersectionSnapId
    unported("MakeIntersectionSnapId")
}

/// `MakePointSnapId( aKind, aPoint, aFeatureIndex = 0 )`.
pub fn make_point_snap_id(
    _kind: SnapIdKind,
    _point: Vector2I,
    _feature_index: i32,
) -> SnapFallible<SnapStableId> {
    // UNPORTED(libs.snap.application.ui.p001): MakePointSnapId
    unported("MakePointSnapId")
}

/// `MakeCompositeSnapId( aKind, aTargets, aFeatureIndex = 0 )`.
pub fn make_composite_snap_id(
    _kind: SnapIdKind,
    _targets: &[SnapTargetId],
    _feature_index: i32,
) -> SnapFallible<SnapStableId> {
    // UNPORTED(libs.snap.application.ui.p001): MakeCompositeSnapId
    unported("MakeCompositeSnapId")
}

/// `SNAP_GUIDE`. `Default`: both points (0, 0), style `SNAP_LINE`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SnapGuide {
    pub start: Vector2I,
    pub end: Vector2I,
    pub style: SnapGuideStyle,
}

/// `SNAP_REFERENCE_PREFERENCE`. `Default`: kind `NONE`, both features -1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapReferencePreference {
    pub kind: SnapReferenceKind,
    pub horizontal_feature: i32,
    pub vertical_feature: i32,
}

impl Default for SnapReferencePreference {
    fn default() -> Self {
        Self {
            kind: SnapReferenceKind::NONE,
            horizontal_feature: -1,
            vertical_feature: -1,
        }
    }
}

/// `SNAP_SOURCE_CONTEXT`. `Default`: profile `PICKER`, source point (0, 0), every optional
/// disengaged, both feature lists empty and the default reference preference.
#[derive(Clone, Debug)]
pub struct SnapSourceContext {
    pub profile: SnapEditorProfile,
    pub source_point: Vector2I,
    pub stationary_source_leg: Option<Vector2I>,
    pub moving_features: Vec<SnapStableId>,
    pub stationary_self_features: Vec<SnapStableId>,
    pub moving_item: Option<SnapStableId>,
    pub moving_bounds: Option<Box2I>,
    /// Reference point represented by the live bounds; inference projects them to
    /// `source_point`.
    pub moving_reference_point: Option<Vector2I>,
    pub reference_preference: SnapReferencePreference,
}

impl Default for SnapSourceContext {
    fn default() -> Self {
        Self {
            profile: SnapEditorProfile::PICKER,
            source_point: Vector2I::default(),
            stationary_source_leg: None,
            moving_features: Vec::new(),
            stationary_self_features: Vec::new(),
            moving_item: None,
            moving_bounds: None,
            moving_reference_point: None,
            reference_preference: SnapReferencePreference::default(),
        }
    }
}

/// `SNAP_CANDIDATE`. `Default`: the default id, tier and subtype `CURSOR`, relation
/// `COINCIDENCE`, origin and direction (0, 0), every number 0, not finite, no guides and no
/// manifold.
#[derive(Debug)]
pub struct SnapCandidate {
    pub id: SnapStableId,
    pub priority: SnapPriorityTier,
    pub subtype: SnapCandidateSubtype,
    pub relation: SnapRelation,
    pub origin: Vector2D,
    pub direction: Vector2D,
    pub normalized_screen_residual: f64,
    pub reference_affinity: i32,
    pub consumed_dof: i32,
    pub finite: bool,
    pub domain_start: f64,
    pub domain_end: f64,
    pub guides: Vec<SnapGuide>,
    pub manifold: Option<IntersectableGeom>,
}

impl Default for SnapCandidate {
    fn default() -> Self {
        Self {
            id: SnapStableId::default(),
            priority: SnapPriorityTier::CURSOR,
            subtype: SnapCandidateSubtype::CURSOR,
            relation: SnapRelation::COINCIDENCE,
            origin: Vector2D::default(),
            direction: Vector2D::default(),
            normalized_screen_residual: 0.0,
            reference_affinity: 0,
            consumed_dof: 0,
            finite: false,
            domain_start: 0.0,
            domain_end: 0.0,
            guides: Vec::new(),
            manifold: None,
        }
    }
}

impl SnapCandidate {
    /// `SNAP_CANDIDATE::Point`.
    pub fn point(
        _id: SnapStableId,
        _priority: SnapPriorityTier,
        _subtype: SnapCandidateSubtype,
        _point: Vector2I,
        _residual: f64,
    ) -> SnapFallible<Self> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_CANDIDATE::Point
        unported("SNAP_CANDIDATE::Point")
    }

    /// `SNAP_CANDIDATE::Line`.
    pub fn line(
        _id: SnapStableId,
        _priority: SnapPriorityTier,
        _subtype: SnapCandidateSubtype,
        _origin: Vector2I,
        _direction: Vector2D,
        _residual: f64,
    ) -> SnapFallible<Self> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_CANDIDATE::Line
        unported("SNAP_CANDIDATE::Line")
    }

    /// `SNAP_CANDIDATE::AxisX`.
    pub fn axis_x(
        _id: SnapStableId,
        _priority: SnapPriorityTier,
        _subtype: SnapCandidateSubtype,
        _coordinate: i32,
        _residual: f64,
    ) -> SnapFallible<Self> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_CANDIDATE::AxisX
        unported("SNAP_CANDIDATE::AxisX")
    }

    /// `SNAP_CANDIDATE::AxisY`.
    pub fn axis_y(
        _id: SnapStableId,
        _priority: SnapPriorityTier,
        _subtype: SnapCandidateSubtype,
        _coordinate: i32,
        _residual: f64,
    ) -> SnapFallible<Self> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_CANDIDATE::AxisY
        unported("SNAP_CANDIDATE::AxisY")
    }
}

/// `SNAP_RESULT`. `Default`: `SUCCESS`, nothing accepted, position (0, 0), two remaining
/// degrees of freedom, no residuals and no guides.
#[derive(Clone, Debug, PartialEq)]
pub struct SnapResult {
    pub status: SnapResultStatus,
    pub accepted: Vec<SnapStableId>,
    pub position: Vector2I,
    pub remaining_dof: i32,
    pub quantized_residuals: Vec<f64>,
    pub guides: Vec<SnapGuide>,
}

impl Default for SnapResult {
    fn default() -> Self {
        Self {
            status: SnapResultStatus::SUCCESS,
            accepted: Vec::new(),
            position: Vector2I::default(),
            remaining_dof: 2,
            quantized_residuals: Vec::new(),
            guides: Vec::new(),
        }
    }
}

impl SnapResult {
    /// `SNAP_RESULT::Accepted( aId )`, defined in snap_resolver.cpp.
    pub fn accepted(&self, _id: &SnapStableId) -> SnapFallible<bool> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_RESULT::Accepted
        unported("SNAP_RESULT::Accepted")
    }
}

/// `SNAP_RESOLVER::CLOCK::duration`: libstdc++'s `steady_clock::duration`, signed 64-bit
/// nanoseconds.
pub type ClockDuration = Nanoseconds;

/// `SNAP_RESOLVER::FEASIBILITY_CALLBACK`, engaged. The candidate slice is valid only during
/// the synchronous call and must not be retained.
pub type FeasibilityCallback = Box<dyn Fn(&SnapSourceContext, &[SnapCandidate]) -> SnapResult>;

/// `SNAP_RESOLVER::TRACE_CALLBACK`, engaged.
pub type TraceCallback = Box<dyn Fn(&str)>;

/// `SNAP_RESOLVER::CLOCK_CALLBACK`, `std::function<CLOCK::time_point()>`.
pub enum ResolverClock {
    /// The member initializer `[] { return CLOCK::now(); }`.
    HeaderDefault,
    /// A callable installed by `SetClock`.
    Custom(Box<dyn FnMut() -> TimePoint>),
}

impl ResolverClock {
    /// Invoke the callback. The header lambda's body is `return CLOCK::now();`: one reading
    /// of the host's `std::chrono::steady_clock`.
    pub fn now(&mut self, host: &mut dyn SteadyClock) -> TimePoint {
        match self {
            Self::HeaderDefault => host.now(),
            Self::Custom(callback) => callback(),
        }
    }
}

/// `SNAP_RESOLVER`. `Default` is the member initializers: no candidates, no retained or
/// sticky candidates, the ranking hysteresis `SNAP_DEFAULT_RANKING_HYSTERESIS`, empty
/// feasibility and trace callbacks, the header clock lambda and an 8 ms deadline.
///
/// The members are private in C++ and only the out-of-line bodies read them; the read-only
/// views below expose them to the parity adapter, which reads the C++ members through explicit
/// member-pointer instantiation. The private `hasHysteresis` is called only by those bodies
/// and arrives with them.
pub struct SnapResolver {
    candidates: Vec<SnapCandidate>,
    retained_candidate: Option<SnapStableId>,
    sticky_candidates: Vec<SnapStableId>,
    ranking_hysteresis: f64,
    feasibility_callback: Option<FeasibilityCallback>,
    trace_callback: Option<TraceCallback>,
    clock: ResolverClock,
    deadline: ClockDuration,
}

impl Default for SnapResolver {
    fn default() -> Self {
        Self {
            candidates: Vec::new(),
            retained_candidate: None,
            sticky_candidates: Vec::new(),
            ranking_hysteresis: SNAP_DEFAULT_RANKING_HYSTERESIS,
            feasibility_callback: None,
            trace_callback: None,
            clock: ResolverClock::HeaderDefault,
            // std::chrono::milliseconds( 8 ) converted to nanoseconds.
            deadline: Nanoseconds(8_000_000),
        }
    }
}

impl SnapResolver {
    /// `m_candidates`.
    pub fn candidates(&self) -> &[SnapCandidate] {
        &self.candidates
    }

    /// `m_retainedCandidate`.
    pub fn retained_candidate(&self) -> Option<&SnapStableId> {
        self.retained_candidate.as_ref()
    }

    /// `m_stickyCandidates`.
    pub fn sticky_candidates(&self) -> &[SnapStableId] {
        &self.sticky_candidates
    }

    /// `m_rankingHysteresis`.
    pub fn ranking_hysteresis(&self) -> f64 {
        self.ranking_hysteresis
    }

    /// `static_cast<bool>( m_feasibilityCallback )`.
    pub fn has_feasibility_callback(&self) -> bool {
        self.feasibility_callback.is_some()
    }

    /// `static_cast<bool>( m_traceCallback )`.
    pub fn has_trace_callback(&self) -> bool {
        self.trace_callback.is_some()
    }

    /// `m_clock`.
    pub fn clock(&self) -> &ResolverClock {
        &self.clock
    }

    /// `m_clock`, to invoke it.
    pub fn clock_mut(&mut self) -> &mut ResolverClock {
        &mut self.clock
    }

    /// `m_deadline`.
    pub fn deadline(&self) -> ClockDuration {
        self.deadline
    }

    /// `AddCandidate`.
    pub fn add_candidate(&mut self, _candidate: SnapCandidate) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_RESOLVER::AddCandidate
        unported("SNAP_RESOLVER::AddCandidate")
    }

    /// `Clear`.
    pub fn clear(&mut self) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_RESOLVER::Clear
        unported("SNAP_RESOLVER::Clear")
    }

    /// `SetRetainedCandidate`.
    pub fn set_retained_candidate(&mut self, _id: Option<SnapStableId>) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_RESOLVER::SetRetainedCandidate
        unported("SNAP_RESOLVER::SetRetainedCandidate")
    }

    /// `SetStickyCandidates`: bias the ranking toward candidates accepted on a previous
    /// resolve.
    pub fn set_sticky_candidates(&mut self, _ids: Vec<SnapStableId>) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_RESOLVER::SetStickyCandidates
        unported("SNAP_RESOLVER::SetStickyCandidates")
    }

    /// `SetRankingHysteresis`: how strongly a candidate with hysteresis is favoured, as a
    /// fraction of the snap radius.
    pub fn set_ranking_hysteresis(&mut self, _normalized_residual: f64) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_RESOLVER::SetRankingHysteresis
        unported("SNAP_RESOLVER::SetRankingHysteresis")
    }

    /// `SetFeasibilityCallback`.
    pub fn set_feasibility_callback(
        &mut self,
        _callback: Option<FeasibilityCallback>,
    ) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_RESOLVER::SetFeasibilityCallback
        unported("SNAP_RESOLVER::SetFeasibilityCallback")
    }

    /// `SetTraceCallback`.
    pub fn set_trace_callback(&mut self, _callback: Option<TraceCallback>) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_RESOLVER::SetTraceCallback
        unported("SNAP_RESOLVER::SetTraceCallback")
    }

    /// `SetClock`.
    pub fn set_clock(&mut self, _clock: ResolverClock) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_RESOLVER::SetClock
        unported("SNAP_RESOLVER::SetClock")
    }

    /// `SetDeadline`: the time after which `Resolve` stops trialling optional candidates.
    pub fn set_deadline(&mut self, _deadline: ClockDuration) -> SnapFallible<()> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_RESOLVER::SetDeadline
        unported("SNAP_RESOLVER::SetDeadline")
    }

    /// `Resolve`.
    pub fn resolve(&self, _context: &SnapSourceContext) -> SnapFallible<SnapResult> {
        // UNPORTED(libs.snap.application.ui.p001): SNAP_RESOLVER::Resolve
        unported("SNAP_RESOLVER::Resolve")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SnapError, SOURCE_UNIT};

    #[test]
    fn enumerations_hold_every_int() {
        assert_eq!(SnapIdKind::default(), SnapIdKind::ITEM_GEOMETRY);
        assert_eq!(SnapIdKind::from_underlying(20), SnapIdKind::GRID_Y);
        assert_eq!(SnapIdKind::from_underlying(i32::MIN).underlying(), i32::MIN);
        assert_eq!(format!("{:?}", SnapRelation::GRID_Y), "GRID_Y");
        assert_eq!(
            format!("{:?}", SnapRelation::from_underlying(15)),
            "SnapRelation(15)"
        );
        assert_eq!(SnapIdKind::ENUMERATORS.len(), 21);
        assert_eq!(SnapRelation::ENUMERATORS.len(), 15);
    }

    #[test]
    fn hysteresis_is_the_folded_quotient() {
        assert_eq!(
            SNAP_DEFAULT_RANKING_HYSTERESIS.to_bits(),
            0x3fc9_9999_9999_999a
        );
        assert_eq!(SnapResolver::default().ranking_hysteresis(), 0.2);
    }

    #[test]
    fn identifiers_compare_member_wise() {
        let a = SnapStableId::default();
        let mut b = a;
        assert_eq!(a, b);
        b.target[15] = 1;
        assert_ne!(a, b);
        assert_eq!(
            a.lt(&b),
            Err(SnapError::Unported {
                upstream: "SNAP_STABLE_ID::operator<",
                unit: SOURCE_UNIT
            })
        );
    }

    #[test]
    fn custom_clock_is_called() {
        struct Never;
        impl SteadyClock for Never {
            fn now(&mut self) -> TimePoint {
                -1
            }
        }
        let mut clock = ResolverClock::Custom(Box::new(|| 42));
        assert_eq!(clock.now(&mut Never), 42);
        assert_eq!(ResolverClock::HeaderDefault.now(&mut Never), -1);
    }
}
