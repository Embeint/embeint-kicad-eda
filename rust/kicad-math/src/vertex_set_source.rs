// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad geometry/vertex_set.cpp and vertex_set.h; copyright The KiCad Developers.
// Based on Uniform Plane Subdivision by Lamot and Žalik; derived from K-3D
// (C) 2005-2006 Romain Behar, GPL-2-or-later, and earcut (C) 2016 Mapbox, ISC:
// Permission to use, copy, modify, and/or distribute this software for any purpose
// with or without fee is hereby granted, provided that the above copyright notice
// and this permission notice appear in all copies.
// THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH
// REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY
// AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT,
// INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM
// LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR
// OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
// PERFORMANCE OF THIS SOFTWARE.
//! All source-owned vertex bodies. A single request arena owns both parent sets
//! and stable vertex identities; each set records its deque's allocation order.
use crate::box2::Box2I;
use crate::shape::ShapeError;
use crate::shape_line_chain::ShapeLineChain;
use crate::util::{max, min};
use crate::vertex_set::{
    ReflexEntry, Vertex, VertexArena, VertexError, VertexId, VertexResult, VertexSet,
};
use crate::{fp, Vector2, Vector2I};

pub const UNIT: &str = "libs.kimath.src.geometry.vertex_set.application.pure.p001";
fn req(v: Option<VertexId>) -> VertexResult<VertexId> {
    v.ok_or(VertexError::Undefined)
}

fn shape_error(e: ShapeError) -> VertexError {
    match e {
        ShapeError::Unported { upstream, unit } => VertexError::Unported { upstream, unit },
        _ => VertexError::Undefined,
    }
}
fn implicit_int(x: f64) -> VertexResult<i32> {
    let truncated = x.trunc();
    if !truncated.is_finite() || truncated < f64::from(i32::MIN) || truncated > f64::from(i32::MAX)
    {
        return Err(VertexError::Undefined);
    }
    Ok(truncated as i32)
}

impl VertexSet {
    pub fn set_bounding_box(&mut self, bbox: Box2I) {
        self.bbox = bbox;
    }

    #[allow(clippy::manual_clamp)] // Preserve the pinned std::clamp comparison order.
    pub fn z_order(&self, x: f64, y: f64) -> VertexResult<u32> {
        let clamp = |v: f64| {
            if v < 0.0 {
                0.0
            } else if 1.0 < v {
                1.0
            } else {
                v
            }
        };
        let lx = clamp((x - f64::from(self.bbox.x())) / self.bbox.width() as f64);
        let ly = clamp((y - f64::from(self.bbox.y())) / self.bbox.height() as f64);
        if lx.is_nan() || ly.is_nan() {
            return Err(VertexError::Undefined);
        }
        let mut x = (lx * 32767.0) as u32;
        let mut y = (ly * 32767.0) as u32;
        x = (x | (x << 8)) & 0x00ff00ff;
        x = (x | (x << 4)) & 0x0f0f0f0f;
        x = (x | (x << 2)) & 0x33333333;
        x = (x | (x << 1)) & 0x55555555;
        y = (y | (y << 8)) & 0x00ff00ff;
        y = (y | (y << 4)) & 0x0f0f0f0f;
        y = (y | (y << 2)) & 0x33333333;
        y = (y | (y << 1)) & 0x55555555;
        Ok(x | (y << 1))
    }
}

impl Vertex {
    /// A cached nonzero z skips the parent dereference, including a null parent.
    pub fn update_order(&mut self, parents: &[VertexSet]) -> VertexResult<()> {
        if self.z == 0 {
            let parent = self
                .parent
                .and_then(|p| parents.get(p))
                .ok_or(VertexError::Undefined)?;
            self.z = parent.z_order(self.x(), self.y())?;
        }
        Ok(())
    }
}

impl VertexArena {
    pub fn add_parent(&mut self, set: VertexSet) -> VertexResult<usize> {
        // Importing preexisting identities would transfer unknown ownership.
        if !set.vertices.is_empty() {
            return Err(VertexError::Undefined);
        }
        self.parents
            .try_reserve(1)
            .map_err(|_| VertexError::Allocation)?;
        let id = self.parents.len();
        self.parents.push(set);
        Ok(id)
    }
    pub fn parent_sets(&self) -> &[VertexSet] {
        &self.parents
    }
    pub fn parent_set(&self, id: usize) -> VertexResult<&VertexSet> {
        self.parents.get(id).ok_or(VertexError::Undefined)
    }
    pub fn set_bounding_box(&mut self, parent: usize, bbox: Box2I) -> VertexResult<()> {
        self.parents
            .get_mut(parent)
            .ok_or(VertexError::Undefined)?
            .set_bounding_box(bbox);
        Ok(())
    }
    /// Explicit fixture-only index state, corresponding to protected native members.
    pub fn set_reflex_fixture(
        &mut self,
        parent: usize,
        index: Vec<ReflexEntry>,
        valid: bool,
    ) -> VertexResult<()> {
        let set = self.parents.get_mut(parent).ok_or(VertexError::Undefined)?;
        set.reflex_index = index;
        set.reflex_index_valid = valid;
        Ok(())
    }
    fn allocate_owned(&mut self, parent: usize, vertex: Vertex) -> VertexResult<VertexId> {
        self.parents
            .get_mut(parent)
            .ok_or(VertexError::Undefined)?
            .vertices
            .try_reserve(1)
            .map_err(|_| VertexError::Allocation)?;
        let id = self.allocate(vertex)?;
        self.parents
            .get_mut(parent)
            .ok_or(VertexError::Undefined)?
            .vertices
            .push(id);
        Ok(id)
    }
    pub fn insert_vertex(
        &mut self,
        parent: usize,
        index: i32,
        point: Vector2I,
        last: Option<VertexId>,
        user: Option<u64>,
    ) -> VertexResult<VertexId> {
        let id = self.allocate_owned(
            parent,
            Vertex::new(
                index,
                f64::from(point.x),
                f64::from(point.y),
                Some(parent),
                user,
            ),
        )?;
        if let Some(last) = last {
            self.get_mut(id)?.next = self.get(last)?.next;
            self.get_mut(id)?.prev = Some(last);
            let next = req(self.get(last)?.next)?;
            self.get_mut(next)?.prev = Some(id);
            self.get_mut(last)?.next = Some(id);
        } else {
            self.get_mut(id)?.prev = Some(id);
            self.get_mut(id)?.next = Some(id);
        }
        Ok(id)
    }
    pub fn create_list(
        &mut self,
        parent: usize,
        points: &ShapeLineChain,
        mut tail: Option<VertexId>,
        user: Option<u64>,
    ) -> VertexResult<Option<VertexId>> {
        self.parent_set(parent)?;
        let mut sum = 0.0;
        for i in 0..points.point_count() {
            let p = points.cpoint(i).map_err(shape_error)?;
            let q = points.cpoint(i + 1).map_err(shape_error)?;
            sum += (f64::from(q.x) - f64::from(p.x)) * (f64::from(q.y) + f64::from(p.y));
        }
        let mut last = Vector2I::default();
        let mut first = true;
        let count = points.point_count();
        for j in 0..count {
            let i = if sum > 0.0 { count - 1 - j } else { j };
            let p = points.cpoint(i).map_err(shape_error)?;
            if first
                || p.squared_distance(last)
                    .map_err(|_| VertexError::Undefined)?
                    > self.parent_set(parent)?.simplification_level
            {
                tail = Some(self.insert_vertex(parent, i, p, tail, user)?);
                last = p;
                first = false;
            }
        }
        if let Some(id) = tail {
            let next = req(self.get(id)?.next)?;
            if self.get(id)? == self.get(next)? {
                self.remove(next)?;
            }
        }
        Ok(tail)
    }
    pub fn split_vertex(&mut self, a: VertexId, b: Option<VertexId>) -> VertexResult<VertexId> {
        // A non-null input identity must exist before this call allocates a2.
        // Otherwise a fabricated future ID could accidentally resolve to a2.
        if let Some(b) = b {
            self.get(b)?;
        }
        let v = self.get(a)?;
        let parent = v.parent.ok_or(VertexError::Undefined)?;
        let index = v.index();
        let user = v.user_data;
        let point = Vector2::new(implicit_int(v.x())?, implicit_int(v.y())?);
        let a2 = self.insert_vertex(parent, index, point, None, user)?;
        let b = req(b)?;
        let v = self.get(b)?;
        let b2 = self.allocate_owned(
            parent,
            Vertex::new(v.index(), v.x(), v.y(), Some(parent), user),
        )?;
        let an = self.get(a)?.next;
        let bp = self.get(b)?.prev;
        self.get_mut(a)?.next = Some(b);
        self.get_mut(b)?.prev = Some(a);
        self.get_mut(a2)?.next = an;
        self.get_mut(req(an)?)?.prev = Some(a2);
        self.get_mut(b2)?.next = Some(a2);
        self.get_mut(a2)?.prev = Some(b2);
        self.get_mut(req(bp)?)?.next = Some(b2);
        self.get_mut(b2)?.prev = bp;
        Ok(b2)
    }
    pub fn update_order(&mut self, id: VertexId) -> VertexResult<()> {
        let Self { vertices, parents } = self;
        vertices
            .get_mut(id.0)
            .ok_or(VertexError::Undefined)?
            .update_order(parents)
    }
    pub fn triangle_area(
        &self,
        parent: usize,
        p: VertexId,
        q: VertexId,
        r: VertexId,
    ) -> VertexResult<f64> {
        self.parent_set(parent)?;
        let (p, q, r) = (self.get(p)?, self.get(q)?, self.get(r)?);
        Ok(fp::sub(
            fp::mul(fp::sub(q.y(), p.y()), fp::sub(r.x(), q.x())),
            fp::mul(fp::sub(q.x(), p.x()), fp::sub(r.y(), q.y())),
        ))
    }
    pub fn build_reflex_index(&mut self, parent: usize, start: VertexId) -> VertexResult<()> {
        self.parents
            .get_mut(parent)
            .ok_or(VertexError::Undefined)?
            .reflex_index
            .clear();
        let mut p = start;
        let mut visited = 0;
        loop {
            if visited >= self.vertices.len() {
                return Err(VertexError::NonTerminating);
            }
            visited += 1;
            let v = self.get(p)?;
            let reflex = self.triangle_area(parent, req(v.prev)?, p, req(v.next)?)? >= 0.0;
            self.get_mut(p)?.in_reflex_index = reflex;
            if reflex {
                self.update_order(p)?;
                let v = self.get(p)?;
                let entry = ReflexEntry {
                    z: v.z,
                    x: v.x(),
                    y: v.y(),
                    vertex: p,
                };
                let set = self.parents.get_mut(parent).ok_or(VertexError::Undefined)?;
                set.reflex_index
                    .try_reserve(1)
                    .map_err(|_| VertexError::Allocation)?;
                set.reflex_index.push(entry);
            }
            p = req(self.get(p)?.next)?;
            if p == start {
                break;
            }
        }
        let set = self.parents.get_mut(parent).ok_or(VertexError::Undefined)?;
        kicad_rtree::order::sort(&mut set.reflex_index, |a, b| a.z < b.z)
            .map_err(VertexError::Ordering)?;
        set.reflex_index_valid = true;
        Ok(())
    }
    pub fn same_point(&self, a: Option<VertexId>, b: Option<VertexId>) -> VertexResult<bool> {
        match (a, b) {
            (Some(a), Some(b)) => Ok(self.get(a)? == self.get(b)?),
            _ => Ok(false),
        }
    }
    pub fn next_outline_vertex(
        &self,
        parent: usize,
        p: VertexId,
    ) -> VertexResult<Option<VertexId>> {
        self.parent_set(parent)?;
        let a = self.get(p)?;
        let (nz, pz) = (a.next_z, a.prev_z);
        for z in [nz, pz] {
            if self.same_point(Some(p), z)? {
                let z = self.get(req(z)?)?;
                if self.same_point(a.next, z.prev)? && a.y() == self.get(req(a.next)?)?.y() {
                    return Ok(z.next);
                }
            }
        }
        Ok(a.next)
    }
    pub fn prev_outline_vertex(
        &self,
        parent: usize,
        p: VertexId,
    ) -> VertexResult<Option<VertexId>> {
        self.parent_set(parent)?;
        let a = self.get(p)?;
        for z in [a.next_z, a.prev_z] {
            if self.same_point(Some(p), z)? && a.y() == self.get(req(a.prev)?)?.y() {
                return Ok(self.get(req(z)?)?.prev);
            }
        }
        Ok(a.prev)
    }
    pub fn locally_inside(&self, parent: usize, a: VertexId, b: VertexId) -> VertexResult<bool> {
        let an = req(self.next_outline_vertex(parent, a)?)?;
        let ap = req(self.prev_outline_vertex(parent, a)?)?;
        Ok(if self.triangle_area(parent, ap, a, an)? < 0.0 {
            self.triangle_area(parent, a, b, an)? >= 0.0
                && self.triangle_area(parent, a, ap, b)? >= 0.0
        } else {
            self.triangle_area(parent, a, b, ap)? < 0.0
                || self.triangle_area(parent, a, an, b)? < 0.0
        })
    }
    pub fn middle_inside(&self, parent: usize, a: VertexId, b: VertexId) -> VertexResult<bool> {
        self.parent_set(parent)?;
        let (va, vb) = (self.get(a)?, self.get(b)?);
        let px = fp::add(va.x(), vb.x()) / 2.0;
        let py = fp::add(va.y(), vb.y()) / 2.0;
        let mut p = a;
        let mut inside = false;
        let mut visited = 0;
        loop {
            if visited >= self.vertices.len() {
                return Err(VertexError::NonTerminating);
            }
            visited += 1;
            let v = self.get(p)?;
            let next = req(v.next)?;
            let n = self.get(next)?;
            if ((v.y() > py) != (n.y() > py))
                && px
                    < fp::add(
                        fp::mul(fp::sub(n.x(), v.x()), fp::sub(py, v.y())) / fp::sub(n.y(), v.y()),
                        v.x(),
                    )
            {
                inside = !inside;
            }
            p = next;
            if p == a {
                break;
            }
        }
        Ok(inside)
    }
    fn blocks_ear(
        &self,
        parent: usize,
        p: VertexId,
        triangle: [VertexId; 3],
        matching: bool,
        user: Option<u64>,
    ) -> VertexResult<bool> {
        let [a, b, c] = triangle;
        let v = self.get(p)?;
        Ok((!matching || v.user_data == user)
            && p != a
            && p != c
            && v.in_triangle(self.get(a)?, self.get(b)?, self.get(c)?)
            && self.triangle_area(parent, req(v.prev)?, p, req(v.next)?)? >= 0.0)
    }
    pub fn is_ear(&mut self, b: VertexId, matching: bool) -> VertexResult<bool> {
        let v = self.get(b)?;
        let user = v.user_data;
        let mut neighbors = [v.prev, v.next];
        if matching {
            for (direction, neighbor) in neighbors.iter_mut().enumerate() {
                let mut p = req(*neighbor)?;
                let mut visited = 0;
                while self.get(p)?.user_data != user {
                    if visited >= self.vertices.len() {
                        return Err(VertexError::NonTerminating);
                    }
                    visited += 1;
                    p = req(if direction == 1 {
                        self.get(p)?.next
                    } else {
                        self.get(p)?.prev
                    })?;
                }
                *neighbor = Some(p);
            }
        }
        let [a, c] = [req(neighbors[0])?, req(neighbors[1])?];
        let parent = self.get(b)?.parent.ok_or(VertexError::Undefined)?;
        if self.triangle_area(parent, a, b, c)? >= 0.0 {
            return Ok(false);
        }
        if let Some(blocker) = self.get(b)?.ear_blocker {
            if self.get(blocker)?.next.is_some()
                && self.blocks_ear(parent, blocker, [a, b, c], matching, user)?
            {
                return Ok(false);
            }
        }
        let (av, bv, cv) = (self.get(a)?, self.get(b)?, self.get(c)?);
        let min_x = min(av.x(), min(bv.x(), cv.x()));
        let min_y = min(av.y(), min(bv.y(), cv.y()));
        let max_x = max(av.x(), max(bv.x(), cv.x()));
        let max_y = max(av.y(), max(bv.y(), cv.y()));
        let set = self.parent_set(parent)?;
        let min_z = set.z_order(min_x, min_y)?;
        let max_z = set.z_order(max_x, max_y)?;
        if !matching && set.reflex_index_valid {
            // lower_bound requires partitioning for this min_z, not a stronger
            // global sortedness condition. Stale copied entries are retained.
            let mut false_seen = false;
            for e in &set.reflex_index {
                if e.z < min_z {
                    if false_seen {
                        return Err(VertexError::Undefined);
                    }
                } else {
                    false_seen = true;
                }
            }
            let mut first = 0;
            let mut count = set.reflex_index.len();
            while count > 0 {
                let step = count / 2;
                let at = first + step;
                if set.reflex_index.get(at).ok_or(VertexError::Undefined)?.z < min_z {
                    first = at + 1;
                    count -= step + 1;
                } else {
                    count = step;
                }
            }
            let mut i = first;
            while let Some(e) = self.parent_set(parent)?.reflex_index.get(i) {
                if e.z > max_z {
                    break;
                }
                let (av, bv, cv) = (self.get(a)?, self.get(b)?, self.get(c)?);
                let cross = |u: &Vertex, v: &Vertex| {
                    fp::sub(
                        fp::mul(fp::sub(u.x(), e.x), fp::sub(v.y(), e.y)),
                        fp::mul(fp::sub(v.x(), e.x), fp::sub(u.y(), e.y)),
                    )
                };
                if cross(cv, av) < 0.0 || cross(av, bv) < 0.0 || cross(bv, cv) < 0.0 {
                    i += 1;
                    continue;
                }
                let id = e.vertex;
                if self.get(id)?.next.is_some()
                    && self.blocks_ear(parent, id, [a, b, c], matching, user)?
                {
                    self.get_mut(b)?.ear_blocker = Some(id);
                    return Ok(false);
                }
                i += 1;
            }
            return Ok(true);
        }
        for forward in [true, false] {
            let mut p = if forward {
                self.get(b)?.next_z
            } else {
                self.get(b)?.prev_z
            };
            let mut visited = 0;
            while let Some(id) = p {
                let v = self.get(id)?;
                if if forward { v.z > max_z } else { v.z < min_z } {
                    break;
                }
                if visited >= self.vertices.len() {
                    return Err(VertexError::NonTerminating);
                }
                visited += 1;
                if self.blocks_ear(parent, id, [a, b, c], matching, user)? {
                    self.get_mut(b)?.ear_blocker = Some(id);
                    return Ok(false);
                }
                p = if forward {
                    self.get(id)?.next_z
                } else {
                    self.get(id)?.prev_z
                };
            }
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn arena() -> VertexResult<VertexArena> {
        let mut a = VertexArena::new();
        let mut p = VertexSet::new(0);
        p.bbox.set_origin(Vector2::new(-10, -10));
        p.bbox.set_size(Vector2::new(20, 20));
        a.add_parent(p)?;
        Ok(a)
    }
    fn ring(a: &mut VertexArena, points: &[(f64, f64)]) -> VertexResult<()> {
        for (i, &(x, y)) in points.iter().enumerate() {
            a.allocate(Vertex::new(i as i32, x, y, Some(0), Some(i as u64)))?;
        }
        let n = points.len();
        for i in 0..n {
            let v = a.get_mut(VertexId(i))?;
            v.prev = Some(VertexId((i + n - 1) % n));
            v.next = Some(VertexId((i + 1) % n));
        }
        Ok(())
    }
    #[test]
    fn singleton_create_returns_detached_owned_node() -> VertexResult<()> {
        let mut a = arena()?;
        let mut c = ShapeLineChain::new();
        c.append(Vector2::new(3, 4), true).map_err(shape_error)?;
        let id = req(a.create_list(0, &c, None, Some(7))?)?;
        assert_eq!(a.parent_set(0)?.vertices, vec![id]);
        assert_eq!(a.get(id)?.next, None);
        assert_eq!(a.get(id)?.prev, None);
        assert_eq!(a.get(id)?.user_data, Some(7));
        Ok(())
    }
    #[test]
    fn split_self_preserves_sequential_alias_writes_and_fractional_copy() -> VertexResult<()> {
        let mut a = arena()?;
        ring(&mut a, &[(1.75, -2.75)])?;
        let b2 = a.split_vertex(VertexId(0), Some(VertexId(0)))?;
        let a2 = VertexId(1);
        assert_eq!(a.get(a2)?.x(), 1.0);
        assert_eq!(a.get(a2)?.y(), -2.0);
        assert_eq!(a.get(b2)?.x(), 1.75);
        assert_eq!(a.get(VertexId(0))?.next, Some(b2));
        assert_eq!(a.get(VertexId(0))?.prev, Some(a2));
        assert_eq!(a.parent_set(0)?.vertices, vec![a2, b2]);
        assert_eq!(implicit_int(f64::from(i32::MIN) - 0.5)?, i32::MIN);
        assert_eq!(implicit_int(f64::from(i32::MAX) + 0.5)?, i32::MAX);
        assert_eq!(
            implicit_int(f64::from(i32::MAX) + 1.0),
            Err(VertexError::Undefined)
        );
        Ok(())
    }
    #[test]
    fn split_refusal_retains_already_allocated_prefix() -> VertexResult<()> {
        let mut a = arena()?;
        ring(&mut a, &[(1.0, 2.0)])?;
        assert_eq!(
            a.split_vertex(VertexId(0), None),
            Err(VertexError::Undefined)
        );
        assert_eq!(a.parent_set(0)?.vertices, vec![VertexId(1)]);
        assert_eq!(a.get(VertexId(1))?.next, Some(VertexId(1)));
        let before = a.vertices().len();
        assert_eq!(
            a.split_vertex(VertexId(0), Some(VertexId(before))),
            Err(VertexError::Undefined)
        );
        assert_eq!(a.vertices().len(), before);
        Ok(())
    }
    #[test]
    fn cached_order_skips_missing_parent_and_zero_extent_only_refuses_nan_cast() -> VertexResult<()>
    {
        let mut v = Vertex::new(0, f64::NAN, 0.0, None, None);
        v.z = 42;
        v.update_order(&[])?;
        v.z = 0;
        assert_eq!(v.update_order(&[]), Err(VertexError::Undefined));
        let p = VertexSet::new(0);
        assert_eq!(p.z_order(1.0, -1.0)?, 0x1555_5555);
        assert_eq!(p.z_order(0.0, 1.0), Err(VertexError::Undefined));
        Ok(())
    }
    #[test]
    fn reflex_rebuild_clears_stale_entries_but_refusal_preserves_valid_flag() -> VertexResult<()> {
        let mut a = arena()?;
        ring(&mut a, &[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)])?;
        a.set_reflex_fixture(0, vec![], true)?;
        a.build_reflex_index(0, VertexId(0))?;
        assert_eq!(a.parent_set(0)?.reflex_index.len(), 3);
        assert!(a
            .parent_set(0)?
            .reflex_index
            .windows(2)
            .all(|w| w[0].z <= w[1].z));
        a.get_mut(VertexId(0))?.prev = None;
        assert_eq!(
            a.build_reflex_index(0, VertexId(0)),
            Err(VertexError::Undefined)
        );
        assert!(a.parent_set(0)?.reflex_index.is_empty());
        assert!(a.parent_set(0)?.reflex_index_valid);
        Ok(())
    }
    #[test]
    fn stale_dead_index_entry_is_skipped_and_matching_walk_detects_cycle() -> VertexResult<()> {
        let mut a = arena()?;
        ring(&mut a, &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (0.25, 0.25)])?;
        let dead = VertexId(3);
        a.get_mut(dead)?.next = None;
        let z = a.parent_set(0)?.z_order(0.25, 0.25)?;
        a.set_reflex_fixture(
            0,
            vec![ReflexEntry {
                z,
                x: 0.25,
                y: 0.25,
                vertex: dead,
            }],
            true,
        )?;
        assert!(a.is_ear(VertexId(1), false)?);
        a.get_mut(VertexId(0))?.prev = Some(VertexId(0));
        assert_eq!(
            a.is_ear(VertexId(1), true),
            Err(VertexError::NonTerminating)
        );
        Ok(())
    }
}
