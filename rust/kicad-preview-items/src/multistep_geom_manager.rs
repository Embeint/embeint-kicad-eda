// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `KIGFX::PREVIEW::MULTISTEP_GEOM_MANAGER` (`include/preview_items/multistep_geom_manager.h`).
//!
//! A geometry manager that works by accepting a sequence of points and advancing though stages
//! of geometric construction with each point "locked in". For example, constructing an arc
//! might go: set origin, set start point, set end point. The exact steps and how the points
//! translate to geometry depends on the subclass.
//!
//! The virtual members are [`MultistepGeomManager`]; the non-virtual ones are
//! [`MultistepGeomManagerExt`], implemented for every manager and not overridable. Every member
//! is inline in the header, so nothing here defers. The virtual destructor is empty: dropping
//! the implementor is its port.

use kicad_math::Vector2I;
use kicad_view::ViewError;

use crate::PreviewResult;

/// The private members `MULTISTEP_GEOM_MANAGER` declares. The derived `Default` is their in-class
/// initialisers (`false`, `VECTOR2I()` and `0`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MultistepState {
    /// `m_changed = false`: has the geometry changed such that a client should redraw?
    changed: bool,
    /// `m_lastPoint`: the last (raw) point added, which is usually the cursor position.
    last_point: Vector2I,
    /// `m_step = 0`: the current manager step, from 0 to some highest number that depends on
    /// the manager.
    step: i32,
}

impl MultistepState {
    /// The members as the in-class initialisers leave them (the implicit constructor).
    pub fn new() -> Self {
        Self::default()
    }

    /// Explicit member fixture corresponding to the native harness's member-pointer writes.
    /// This does not qualify a public constructor or a source-owned state transition.
    pub fn from_members(changed: bool, last_point: Vector2I, step: i32) -> Self {
        Self {
            changed,
            last_point,
            step,
        }
    }
}

/// The virtual members of `MULTISTEP_GEOM_MANAGER`. A subclass embeds a [`MultistepState`] and
/// implements the two pure virtuals; `rejectRegresses` and `Reset` have the header's bodies as
/// defaults. An override that reaches an unported body returns its deferral.
pub trait MultistepGeomManager {
    /// The embedded `MULTISTEP_GEOM_MANAGER` members.
    fn multistep(&self) -> &MultistepState;

    /// The embedded `MULTISTEP_GEOM_MANAGER` members, mutably.
    fn multistep_mut(&mut self) -> &mut MultistepState;

    /// `acceptPoint( const VECTOR2I& aPt )` (pure virtual, private): accepts a point for a
    /// stage, or rejects it to return to the previous stage.
    fn accept_point(&mut self, pt: Vector2I) -> PreviewResult<bool>;

    /// `rejectRegresses() const` (private): false if a rejected point should leave the manager
    /// on its current stage instead of returning it to the previous one. The header returns
    /// true.
    fn reject_regresses(&self) -> PreviewResult<bool> {
        Ok(true)
    }

    /// `getMaxStep() const` (pure virtual, private): the highest step this manager has, used
    /// to recognize completion and to clamp the step as it advances.
    fn get_max_step(&self) -> PreviewResult<i32>;

    /// `Reset()`: reset the manager to the initial state. Subclasses that hold construction
    /// state beyond the step counter must override this and clear that state too; an override
    /// calls [`reset_base`] for the header body.
    fn reset(&mut self) -> PreviewResult<()> {
        reset_base(self);
        Ok(())
    }
}

/// `MULTISTEP_GEOM_MANAGER::Reset()`, the header's body, for overrides that call it
/// explicitly.
pub fn reset_base<M: MultistepGeomManager + ?Sized>(manager: &mut M) {
    let state = manager.multistep_mut();
    state.step = 0;
    state.last_point = Vector2I::default();
    manager.set_geometry_changed();
}

mod sealed {
    pub trait Sealed {}
    impl<M: super::MultistepGeomManager + ?Sized> Sealed for M {}
}

/// The non-virtual members of `MULTISTEP_GEOM_MANAGER`, for every manager.
pub trait MultistepGeomManagerExt: MultistepGeomManager + sealed::Sealed {
    /// `AddPoint( const VECTOR2I& aPt, bool aLockIn )`: add a point to the construction
    /// manager. `lock_in` "locks in" the point and moves the manager to the next (or previous)
    /// step; false updates the geometry without affecting the manager state.
    fn add_point(&mut self, pt: Vector2I, lock_in: bool) -> PreviewResult<()> {
        // hold onto the raw point separately to the managed geometry
        self.multistep_mut().last_point = pt;

        // update the geometry
        let accepted = self.accept_point(pt)?;

        // advance or regress the manager (rejectRegresses is not called for an accepted point)
        if lock_in && (accepted || self.reject_regresses()?) {
            self.perform_step(accepted)?;
        }

        self.set_geometry_changed();
        Ok(())
    }

    /// `RemoveLastPoint()`: undo the last point, and move the manager back to the previous
    /// step.
    fn remove_last_point(&mut self) -> PreviewResult<()> {
        self.perform_step(false)?;

        // process the last point again, but in the previous step mode it doesn't matter if
        // accepted or not, as long as the geometry is regenerated if needed.
        let last = self.get_last_point();
        self.accept_point(last)?;
        self.set_geometry_changed();
        Ok(())
    }

    /// `IsReset() const`: true if the manager is in the initial state.
    fn is_reset(&self) -> bool {
        self.multistep().step == 0
    }

    /// `IsComplete() const`: true if the manager reached the final state.
    fn is_complete(&self) -> PreviewResult<bool> {
        Ok(self.multistep().step == self.get_max_step()?)
    }

    /// `GetLastPoint() const`: the last point added (locked in or not).
    fn get_last_point(&self) -> Vector2I {
        self.multistep().last_point
    }

    /// `HasGeometryChanged() const`: true if the geometry has changed, eg such that a client
    /// should redraw.
    fn has_geometry_changed(&self) -> bool {
        self.multistep().changed
    }

    /// `ClearGeometryChanged()`: clear the geometry changed flag, call after the client code
    /// has updated everything as needed.
    fn clear_geometry_changed(&mut self) {
        self.multistep_mut().changed = false;
    }

    /// `setGeometryChanged()` (protected): mark the geometry as changed for clients to notice.
    fn set_geometry_changed(&mut self) {
        self.multistep_mut().changed = true;
    }

    /// `getStep() const` (protected): the current stage of the manager.
    fn get_step(&self) -> i32 {
        self.multistep().step
    }

    /// `performStep( bool aForward )` (private): moves the manager forward or backward through
    /// the stages, then clamps the step to `0..=getMaxStep()`.
    ///
    /// `m_step += aForward ? 1 : -1` is written before `getMaxStep()` is called (an override
    /// can observe it through `getStep()`). `std::clamp( m_step, 0, getMaxStep() )` requires
    /// `getMaxStep() >= 0`; a negative maximum is undefined and refused after the call. The
    /// increment overflows only from `INT_MAX`, which the clamp makes unreachable unless
    /// `getMaxStep()` is `INT_MAX`; that too is refused rather than wrapped.
    fn perform_step(&mut self, forward: bool) -> PreviewResult<()> {
        let step = self.multistep().step;
        let moved = if forward {
            step.checked_add(1)
        } else {
            step.checked_sub(1)
        }
        .ok_or(ViewError::Undefined {
            operation: "MULTISTEP_GEOM_MANAGER::performStep signed overflow",
        })?;
        self.multistep_mut().step = moved;

        // clamp to allowed values
        let max = self.get_max_step()?;
        if max < 0 {
            return Err(ViewError::Undefined {
                operation: "std::clamp with getMaxStep() < 0",
            });
        }
        self.multistep_mut().step = moved.clamp(0, max);
        Ok(())
    }
}

impl<M: MultistepGeomManager + ?Sized> MultistepGeomManagerExt for M {}
