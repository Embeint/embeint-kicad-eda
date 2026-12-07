// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad geometry/vertex_set.h; copyright The KiCad Developers.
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
//! Header-owned vertex operations. IDs are stable request-owned pointer identity;
//! every write is sequenced against the live arena, including self/neighbor aliases.
//! Source bodies and request-owned parent state are in [`crate::vertex_set_source`].
use crate::{box2::Box2I, fp};

pub const UNIT: &str = "libs.kimath.include.geometry.application.pure.p002";
pub const SOURCE_UNIT: &str = "libs.kimath.src.geometry.vertex_set.application.pure.p001";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VertexError {
    Undefined,
    /// The source walk repeats without reaching its sentinel. This is an explicit
    /// liveness refusal, separate from undefined arithmetic/pointer access.
    NonTerminating,
    Allocation,
    Ordering(kicad_rtree::Error),
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}
pub type VertexResult<T> = Result<T, VertexError>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct VertexId(pub usize);

/// `VERTEX` const coordinates/index remain private; public links and flags match
/// the C++ fields. Parent/user-data identities are opaque caller tokens.
#[derive(Debug)]
pub struct Vertex {
    index: i32,
    x: f64,
    y: f64,
    pub parent: Option<usize>,
    pub prev: Option<VertexId>,
    pub next: Option<VertexId>,
    pub z: u32,
    pub prev_z: Option<VertexId>,
    pub next_z: Option<VertexId>,
    pub user_data: Option<u64>,
    pub ear_blocker: Option<VertexId>,
    pub in_reflex_index: bool,
}
impl Vertex {
    pub const fn new(
        index: i32,
        x: f64,
        y: f64,
        parent: Option<usize>,
        user_data: Option<u64>,
    ) -> Self {
        Self {
            index,
            x,
            y,
            parent,
            prev: None,
            next: None,
            z: 0,
            prev_z: None,
            next_z: None,
            user_data,
            ear_blocker: None,
            in_reflex_index: false,
        }
    }
    pub const fn index(&self) -> i32 {
        self.index
    }
    pub const fn x(&self) -> f64 {
        self.x
    }
    pub const fn y(&self) -> f64 {
        self.y
    }
    pub const fn get_user_data(&self) -> Option<u64> {
        self.user_data
    }
    /// Comparisons short-circuit in the pinned order. The result cannot expose
    /// a NaN payload, including when infinity subtraction makes an indefinite NaN.
    pub fn in_triangle(&self, a: &Self, b: &Self, c: &Self) -> bool {
        let cross = |a: &Self, b: &Self| {
            fp::sub(
                fp::mul(fp::sub(a.x, self.x), fp::sub(b.y, self.y)),
                fp::mul(fp::sub(b.x, self.x), fp::sub(a.y, self.y)),
            )
        };
        cross(c, a) >= 0.0 && cross(a, b) >= 0.0 && cross(b, c) >= 0.0
    }
}
impl PartialEq for Vertex {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

#[derive(Clone, Debug)]
pub struct ReflexEntry {
    pub z: u32,
    pub x: f64,
    pub y: f64,
    pub vertex: VertexId,
}

/// Header constructor/destructor state. Source-owned insertion and triangulation
/// retain their source unit. The int64 square is defined for every signed int.
#[derive(Debug)]
pub struct VertexSet {
    pub bbox: Box2I,
    /// Stable arena identities in the source deque's insertion order. The arena
    /// owns both parents and vertices for their common request lifetime.
    pub vertices: Vec<VertexId>,
    pub simplification_level: i64,
    pub reflex_index: Vec<ReflexEntry>,
    pub reflex_index_valid: bool,
}
impl VertexSet {
    pub fn new(level: i32) -> Self {
        Self {
            bbox: Box2I::default(),
            vertices: Vec::new(),
            simplification_level: i64::from(level) * i64::from(level),
            reflex_index: Vec::new(),
            reflex_index_valid: false,
        }
    }
}

/// Explicit dependency boundary used only by the header's updateList. A diagnostic
/// returning host can exercise the owned continuation without replacing a native
/// reference method. Production does not invent an updateOrder result.
pub trait VertexOrderHost {
    fn update_order(&mut self, id: VertexId, vertex: &mut Vertex) -> VertexResult<()>;
}
pub struct ProductionOrder<'a> {
    pub parents: &'a [VertexSet],
}
impl VertexOrderHost for ProductionOrder<'_> {
    fn update_order(&mut self, _id: VertexId, vertex: &mut Vertex) -> VertexResult<()> {
        vertex.update_order(self.parents)
    }
}

#[derive(Clone)]
struct SortKey {
    index: i32,
    x: f64,
    y: f64,
    z: u32,
}

#[derive(Default, Debug)]
pub struct VertexArena {
    pub(crate) vertices: Vec<Vertex>,
    pub(crate) parents: Vec<VertexSet>,
}
impl VertexArena {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn vertices(&self) -> &[Vertex] {
        &self.vertices
    }
    pub fn allocate(&mut self, vertex: Vertex) -> VertexResult<VertexId> {
        self.vertices
            .try_reserve(1)
            .map_err(|_| VertexError::Allocation)?;
        let id = VertexId(self.vertices.len());
        self.vertices.push(vertex);
        Ok(id)
    }
    pub fn get(&self, id: VertexId) -> VertexResult<&Vertex> {
        self.vertices.get(id.0).ok_or(VertexError::Undefined)
    }
    pub fn get_mut(&mut self, id: VertexId) -> VertexResult<&mut Vertex> {
        self.vertices.get_mut(id.0).ok_or(VertexError::Undefined)
    }
    fn required(id: Option<VertexId>) -> VertexResult<VertexId> {
        id.ok_or(VertexError::Undefined)
    }
    /// Each statement re-reads the live fields: snapshotting all four links before
    /// writing would change defined cases where a link aliases the removed node.
    pub fn remove(&mut self, id: VertexId) -> VertexResult<()> {
        let next = Self::required(self.get(id)?.next)?;
        let prev = self.get(id)?.prev;
        self.get_mut(next)?.prev = prev;
        let prev = Self::required(self.get(id)?.prev)?;
        let next = self.get(id)?.next;
        self.get_mut(prev)?.next = next;
        if let Some(prev_z) = self.get(id)?.prev_z {
            let next_z = self.get(id)?.next_z;
            self.get_mut(prev_z)?.next_z = next_z;
        }
        if let Some(next_z) = self.get(id)?.next_z {
            let prev_z = self.get(id)?.prev_z;
            self.get_mut(next_z)?.prev_z = prev_z;
        }
        let v = self.get_mut(id)?;
        v.next = None;
        v.prev = None;
        v.next_z = None;
        v.prev_z = None;
        Ok(())
    }
    fn chain(&self, start: VertexId) -> VertexResult<Vec<VertexId>> {
        self.get(start)?;
        let mut ids = Vec::new();
        ids.try_reserve(self.vertices.len())
            .map_err(|_| VertexError::Allocation)?;
        ids.push(start);
        let mut next = self.get(start)?.next;
        while let Some(id) = next {
            if id == start {
                break;
            }
            if ids.len() >= self.vertices.len() {
                return Err(VertexError::NonTerminating);
            }
            ids.push(id);
            next = self.get(id)?.next;
        }
        Ok(ids)
    }
    fn less(a: &SortKey, b: &SortKey) -> bool {
        if a.z != b.z {
            return a.z < b.z;
        }
        if a.x != b.x {
            return a.x < b.x;
        }
        if a.y != b.y {
            return a.y < b.y;
        }
        a.index < b.index
    }
    /// The sort comparator must induce a strict weak ordering. NaNs are not
    /// excluded categorically: when every finite member in their equivalence
    /// group compares equivalent too, the source sort is still defined.
    fn sort_domain(rows: &[(VertexId, SortKey)]) -> VertexResult<()> {
        for (_, a) in rows {
            if a.x.is_nan() {
                let mut representative: Option<&SortKey> = None;
                for (_, b) in rows.iter().filter(|(_, b)| b.z == a.z && !b.x.is_nan()) {
                    if let Some(r) = representative {
                        if Self::less(r, b) || Self::less(b, r) {
                            return Err(VertexError::Undefined);
                        }
                    } else {
                        representative = Some(b);
                    }
                }
            } else if a.y.is_nan() {
                let mut representative: Option<&SortKey> = None;
                for (_, b) in rows
                    .iter()
                    .filter(|(_, b)| b.z == a.z && b.x == a.x && !b.y.is_nan())
                {
                    if let Some(r) = representative {
                        if Self::less(r, b) || Self::less(b, r) {
                            return Err(VertexError::Undefined);
                        }
                    } else {
                        representative = Some(b);
                    }
                }
            }
        }
        Ok(())
    }
    pub fn z_sort(&mut self, start: VertexId) -> VertexResult<()> {
        let ids = self.chain(start)?;
        let mut rows = Vec::new();
        rows.try_reserve(ids.len())
            .map_err(|_| VertexError::Allocation)?;
        for id in ids {
            let v = self.get(id)?;
            rows.push((
                id,
                SortKey {
                    index: v.index,
                    x: v.x,
                    y: v.y,
                    z: v.z,
                },
            ));
        }
        Self::sort_domain(&rows)?;
        kicad_rtree::order::sort(&mut rows, |a, b| Self::less(&a.1, &b.1))
            .map_err(VertexError::Ordering)?;
        let mut prev = None;
        for (id, _) in rows {
            self.get_mut(id)?.ear_blocker = None;
            if let Some(p) = prev {
                self.get_mut(p)?.next_z = Some(id);
            }
            self.get_mut(id)?.prev_z = prev;
            prev = Some(id);
        }
        self.get_mut(Self::required(prev)?)?.next_z = None;
        Ok(())
    }
    pub fn area(&self, start: VertexId, end: Option<VertexId>) -> VertexResult<f64> {
        let first = self.get(start)?;
        let (x, y) = (first.x, first.y);
        let mut current = start;
        let mut area = 0.0;
        let mut visited = 0usize;
        loop {
            if visited >= self.vertices.len() {
                return Err(VertexError::NonTerminating);
            }
            visited += 1;
            let v = self.get(current)?;
            let next = Self::required(v.next)?;
            let n = self.get(next)?;
            area = fp::add(area, fp::mul(fp::add(v.x, n.x), fp::sub(n.y, v.y)));
            current = next;
            if current == start || Some(current) == end {
                break;
            }
        }
        if current != start {
            let p = self.get(current)?;
            area = fp::add(area, fp::mul(fp::add(p.x, x), fp::sub(y, p.y)));
        }
        Ok(fp::mul(area, 0.5))
    }
    pub fn update_list(&mut self, start: VertexId) -> VertexResult<()> {
        self.update_list_dispatch(start, |arena, id| arena.update_order(id))
    }
    pub fn update_list_with(
        &mut self,
        start: VertexId,
        host: &mut dyn VertexOrderHost,
    ) -> VertexResult<()> {
        self.update_list_dispatch(start, |arena, id| host.update_order(id, arena.get_mut(id)?))
    }
    fn update_list_dispatch(
        &mut self,
        start: VertexId,
        mut update: impl FnMut(&mut Self, VertexId) -> VertexResult<()>,
    ) -> VertexResult<()> {
        let mut p = Self::required(self.get(start)?.next)?;
        // A defined removal permanently detaches a node, so there are at most n.
        // Between removals at most n+1 advances can occur without revisiting an
        // identical state. This also admits terminating nonreciprocal link graphs.
        let mut budget = self
            .vertices
            .len()
            .checked_add(1)
            .and_then(|n| n.checked_mul(n))
            .ok_or(VertexError::Allocation)?;
        while p != start {
            if budget == 0 {
                return Err(VertexError::NonTerminating);
            }
            budget -= 1;
            let next = Self::required(self.get(p)?.next)?;
            if self.get(p)? == self.get(next)? {
                p = Self::required(self.get(p)?.prev)?;
                self.remove(Self::required(self.get(p)?.next)?)?;
                if Some(p) == self.get(p)?.next {
                    break;
                }
            }
            update(self, p)?;
            p = Self::required(self.get(p)?.next)?;
        }
        update(self, start)?;
        self.z_sort(start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ring(points: &[(f64, f64)]) -> VertexResult<VertexArena> {
        let mut a = VertexArena::new();
        for (i, (x, y)) in points.iter().enumerate() {
            a.allocate(Vertex::new(i as i32, *x, *y, Some(0), None))?;
        }
        let n = a.vertices.len();
        for i in 0..n {
            let v = a.get_mut(VertexId(i))?;
            v.prev = Some(VertexId((i + n - 1) % n));
            v.next = Some(VertexId((i + 1) % n));
        }
        Ok(a)
    }
    #[test]
    fn area_closes_the_partial_walk_and_triangle_edges_are_inclusive() -> VertexResult<()> {
        let a = ring(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)])?;
        assert_eq!(a.area(VertexId(0), None)?, 100.0);
        assert_eq!(a.area(VertexId(0), Some(VertexId(2)))?, 50.0);
        let p = Vertex::new(9, 5.0, 0.0, None, None);
        assert!(p.in_triangle(
            a.get(VertexId(0))?,
            a.get(VertexId(1))?,
            a.get(VertexId(2))?
        ));
        Ok(())
    }
    #[test]
    fn remove_preserves_live_alias_reads_and_keeps_unrelated_fields() -> VertexResult<()> {
        let mut a = ring(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)])?;
        a.get_mut(VertexId(1))?.prev_z = Some(VertexId(1));
        a.get_mut(VertexId(1))?.next_z = Some(VertexId(2));
        a.get_mut(VertexId(1))?.ear_blocker = Some(VertexId(0));
        a.remove(VertexId(1))?;
        assert_eq!(a.get(VertexId(0))?.next, Some(VertexId(2)));
        assert_eq!(a.get(VertexId(2))?.prev, Some(VertexId(0)));
        assert_eq!(a.get(VertexId(2))?.prev_z, Some(VertexId(1)));
        assert_eq!(a.get(VertexId(1))?.ear_blocker, Some(VertexId(0)));
        assert_eq!(a.get(VertexId(1))?.next, None);
        Ok(())
    }
    #[test]
    fn production_parent_failure_follows_duplicate_removal() -> VertexResult<()> {
        let mut a = ring(&[(0.0, 0.0), (1.0, 1.0), (1.0, 1.0), (0.0, 2.0)])?;
        assert_eq!(a.update_list(VertexId(0)), Err(VertexError::Undefined));
        assert_eq!(a.get(VertexId(1))?.next, None);
        assert_eq!(a.get(VertexId(0))?.next, Some(VertexId(2)));
        Ok(())
    }
    struct ReturnOrder;
    impl VertexOrderHost for ReturnOrder {
        fn update_order(&mut self, id: VertexId, v: &mut Vertex) -> VertexResult<()> {
            v.z = id.0 as u32;
            Ok(())
        }
    }
    #[test]
    fn returning_host_reaches_owned_cleanup_and_z_sort() -> VertexResult<()> {
        let mut a = ring(&[(0.0, 0.0), (1.0, 1.0), (1.0, 1.0), (0.0, 2.0)])?;
        a.get_mut(VertexId(2))?.ear_blocker = Some(VertexId(3));
        a.update_list_with(VertexId(0), &mut ReturnOrder)?;
        assert_eq!(a.get(VertexId(0))?.next_z, Some(VertexId(2)));
        assert_eq!(a.get(VertexId(2))?.next_z, Some(VertexId(3)));
        assert_eq!(a.get(VertexId(3))?.next_z, None);
        assert_eq!(a.get(VertexId(2))?.ear_blocker, None);
        Ok(())
    }
    #[test]
    fn nan_sort_domain_keeps_defined_equivalence_and_refuses_broken_transitivity(
    ) -> VertexResult<()> {
        let mut good = ring(&[(f64::NAN, 0.0), (f64::NAN, 2.0), (f64::NAN, 1.0)])?;
        good.z_sort(VertexId(0))?;
        let mut bad = ring(&[(f64::NAN, 0.0), (1.0, 0.0), (2.0, 0.0)])?;
        assert_eq!(bad.z_sort(VertexId(0)), Err(VertexError::Undefined));
        Ok(())
    }
    #[test]
    fn constructor_squares_the_full_signed_range() {
        assert_eq!(
            VertexSet::new(i32::MIN).simplification_level,
            4611686018427387904
        );
        assert!(!VertexSet::new(-3).reflex_index_valid);
    }
}
