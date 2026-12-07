// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! Every definition/continuation in common/diff_merge/identity_reconciler.cpp.
use alloc::vec::Vec;
use kicad_core::kiid::KiidPath;
use kicad_map_helpers::wx_string::WxString;
use kicad_math::{box2::Box2I, vector::VectorDomainError, Vector2I};

pub const UNIT: &str = "common.diff_merge.application.thin.replacement.p001";

#[derive(Debug, Default)]
pub struct ItemDescriptor {
    pub id: KiidPath,
    pub ty: WxString,
    pub position: Vector2I,
    pub bbox: Box2I,
    pub key_props: Vec<(WxString, Vec<u8>)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    pub similarity_threshold: f64,
    pub enable_similarity: bool,
    pub detect_duplicates: bool,
    pub position_tolerance: u32,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            similarity_threshold: 0.85,
            enable_similarity: true,
            detect_duplicates: true,
            position_tolerance: 0,
        }
    }
}

#[derive(Debug)]
pub enum Error {
    Alloc,
    Geometry(VectorDomainError),
    Invariant,
}
impl From<VectorDomainError> for Error {
    fn from(e: VectorDomainError) -> Self {
        Self::Geometry(e)
    }
}

/// Owned ordered result values, independent of the input descriptors and configuration.
#[derive(Debug, Default)]
pub struct Reconciliation {
    a_to_b: Vec<(KiidPath, KiidPath)>,
    b_to_a: Vec<(KiidPath, KiidPath)>,
    a_only: Vec<KiidPath>,
    b_only: Vec<KiidPath>,
    duplicates_a: Vec<KiidPath>,
    duplicates_b: Vec<KiidPath>,
    similarity_matches: usize,
}
impl Reconciliation {
    pub fn a_to_b(&self) -> &[(KiidPath, KiidPath)] {
        &self.a_to_b
    }
    pub fn b_to_a(&self) -> &[(KiidPath, KiidPath)] {
        &self.b_to_a
    }
    pub fn a_only(&self) -> &[KiidPath] {
        &self.a_only
    }
    pub fn b_only(&self) -> &[KiidPath] {
        &self.b_only
    }
    pub fn duplicates_a(&self) -> &[KiidPath] {
        &self.duplicates_a
    }
    pub fn duplicates_b(&self) -> &[KiidPath] {
        &self.duplicates_b
    }
    pub fn similarity_matches(&self) -> usize {
        self.similarity_matches
    }
}

fn push<T>(v: &mut Vec<T>, value: T) -> Result<(), Error> {
    v.try_reserve(1).map_err(|_| Error::Alloc)?;
    v.push(value);
    Ok(())
}
fn clone_path(id: &KiidPath) -> Result<KiidPath, Error> {
    id.try_clone().map_err(|_| Error::Alloc)
}
fn contains_key(map: &[(KiidPath, KiidPath)], key: &KiidPath) -> bool {
    map.binary_search_by(|(k, _)| k.cmp(key)).is_ok()
}
fn map_insert(
    map: &mut Vec<(KiidPath, KiidPath)>,
    key: &KiidPath,
    value: &KiidPath,
) -> Result<(), Error> {
    let copied = clone_path(value)?;
    match map.binary_search_by(|(k, _)| k.cmp(key)) {
        Ok(i) => map.get_mut(i).ok_or(Error::Invariant)?.1 = copied,
        Err(i) => {
            let key = clone_path(key)?;
            map.try_reserve(1).map_err(|_| Error::Alloc)?;
            map.insert(i, (key, copied));
        }
    }
    Ok(())
}
fn add_index(set: &mut Vec<usize>, value: usize) -> Result<(), Error> {
    if let Err(i) = set.binary_search(&value) {
        set.try_reserve(1).map_err(|_| Error::Alloc)?;
        set.insert(i, value);
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct Entry<'a> {
    item: &'a ItemDescriptor,
    index: usize,
}
type Index<'a> = (Vec<Entry<'a>>, Vec<&'a KiidPath>);
fn index(items: &[ItemDescriptor], detect: bool) -> Result<Index<'_>, Error> {
    let mut entries: Vec<Entry<'_>> = Vec::new();
    let mut duplicates = Vec::new();
    for (i, item) in items.iter().enumerate() {
        match entries.binary_search_by(|e| e.item.id.cmp(&item.id)) {
            Ok(_) => {
                if detect && !duplicates.contains(&&item.id) {
                    push(&mut duplicates, &item.id)?;
                }
            }
            Err(at) => {
                entries.try_reserve(1).map_err(|_| Error::Alloc)?;
                entries.insert(at, Entry { item, index: i });
            }
        }
    }
    entries.retain(|e| !duplicates.contains(&&e.item.id));
    Ok((entries, duplicates))
}

fn positions_equal(a: Vector2I, b: Vector2I, tolerance: u32) -> bool {
    if tolerance == 0 {
        return a == b;
    }
    (i64::from(a.x) - i64::from(b.x)).abs() <= i64::from(tolerance)
        && (i64::from(a.y) - i64::from(b.y)).abs() <= i64::from(tolerance)
}
fn bboxes_equal(a: &Box2I, b: &Box2I, tolerance: u32) -> Result<bool, Error> {
    if tolerance == 0 {
        return Ok(a.equals(b)?);
    }
    Ok(positions_equal(a.origin(), b.origin(), tolerance)
        && positions_equal(a.end()?, b.end()?, tolerance))
}
fn key_prop_overlap(a: &[(WxString, Vec<u8>)], b: &[(WxString, Vec<u8>)]) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    // Count each A pair, including repeats, against the first equal B pair.
    // Do not deduplicate or "fix" the source's advertised symmetry.
    let matches = a
        .iter()
        .filter(|pair| b.iter().any(|other| other == *pair))
        .count();
    matches as f64 / a.len().max(b.len()) as f64
}

#[derive(Debug, Default)]
pub struct IdentityReconciler {
    config: Config,
}

impl IdentityReconciler {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_config(config: Config) -> Self {
        Self { config }
    }
    pub fn get_config(&self) -> &Config {
        &self.config
    }
    pub fn set_config(&mut self, config: Config) {
        self.config = config;
    }
    pub fn score_similarity(&self, a: &ItemDescriptor, b: &ItemDescriptor) -> Result<f64, Error> {
        if a.ty != b.ty {
            return Ok(0.0);
        }
        let mut score = 0.0;
        if positions_equal(a.position, b.position, self.config.position_tolerance) {
            score += 0.40;
        }
        if bboxes_equal(&a.bbox, &b.bbox, self.config.position_tolerance)? {
            score += 0.20;
        }
        score += key_prop_overlap(&a.key_props, &b.key_props) * 0.40;
        Ok(score)
    }
    pub fn reconcile(
        &self,
        a: &[ItemDescriptor],
        b: &[ItemDescriptor],
    ) -> Result<Reconciliation, Error> {
        let mut result = Reconciliation::default();
        let (a_index, a_duplicates) = index(a, self.config.detect_duplicates)?;
        let (b_index, b_duplicates) = index(b, self.config.detect_duplicates)?;
        for id in a_duplicates {
            push(&mut result.duplicates_a, clone_path(id)?)?;
        }
        for id in b_duplicates {
            push(&mut result.duplicates_b, clone_path(id)?)?;
        }
        let mut matched_b = Vec::new();
        for ea in &a_index {
            if let Ok(at) = b_index.binary_search_by(|eb| eb.item.id.cmp(&ea.item.id)) {
                let eb = b_index.get(at).ok_or(Error::Invariant)?;
                map_insert(&mut result.a_to_b, &ea.item.id, &ea.item.id)?;
                map_insert(&mut result.b_to_a, &ea.item.id, &ea.item.id)?;
                add_index(&mut matched_b, eb.index)?;
            }
        }
        if self.config.enable_similarity {
            struct Bucket<'a> {
                ty: &'a WxString,
                entries: Vec<Entry<'a>>,
            }
            struct Candidate<'a> {
                score: f64,
                a: Entry<'a>,
                b: Entry<'a>,
            }
            let mut buckets: Vec<Bucket<'_>> = Vec::new();
            for eb in &b_index {
                if matched_b.binary_search(&eb.index).is_ok() {
                    continue;
                }
                match buckets.binary_search_by(|bucket| bucket.ty.cmp(&eb.item.ty)) {
                    Ok(at) => push(
                        &mut buckets.get_mut(at).ok_or(Error::Invariant)?.entries,
                        *eb,
                    )?,
                    Err(at) => {
                        let mut entries = Vec::new();
                        push(&mut entries, *eb)?;
                        buckets.try_reserve(1).map_err(|_| Error::Alloc)?;
                        buckets.insert(
                            at,
                            Bucket {
                                ty: &eb.item.ty,
                                entries,
                            },
                        );
                    }
                }
            }
            let mut candidates = Vec::new();
            for ea in &a_index {
                if contains_key(&result.a_to_b, &ea.item.id) {
                    continue;
                }
                let Ok(at) = buckets.binary_search_by(|bucket| bucket.ty.cmp(&ea.item.ty)) else {
                    continue;
                };
                for eb in &buckets.get(at).ok_or(Error::Invariant)?.entries {
                    let score = self.score_similarity(ea.item, eb.item)?;
                    if score >= self.config.similarity_threshold {
                        push(
                            &mut candidates,
                            Candidate {
                                score,
                                a: *ea,
                                b: *eb,
                            },
                        )?;
                    }
                }
            }
            // Scores are finite nonnegative counts/weights. Source ties use input
            // indices, even though the discovery pass traverses KIID_PATH order.
            candidates.sort_unstable_by(|l, r| {
                r.score
                    .total_cmp(&l.score)
                    .then_with(|| l.a.index.cmp(&r.a.index))
                    .then_with(|| l.b.index.cmp(&r.b.index))
            });
            let mut used_a = Vec::new();
            let mut used_b = Vec::new();
            for c in candidates {
                if used_a.binary_search(&c.a.index).is_ok()
                    || used_b.binary_search(&c.b.index).is_ok()
                {
                    continue;
                }
                map_insert(&mut result.a_to_b, &c.a.item.id, &c.b.item.id)?;
                map_insert(&mut result.b_to_a, &c.b.item.id, &c.a.item.id)?;
                add_index(&mut used_a, c.a.index)?;
                add_index(&mut used_b, c.b.index)?;
                add_index(&mut matched_b, c.b.index)?;
                result.similarity_matches += 1;
            }
        }
        for ea in &a_index {
            if !contains_key(&result.a_to_b, &ea.item.id) {
                push(&mut result.a_only, clone_path(&ea.item.id)?)?;
            }
        }
        for eb in &b_index {
            if !contains_key(&result.b_to_a, &eb.item.id) {
                push(&mut result.b_only, clone_path(&eb.item.id)?)?;
            }
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kicad_core::kiid::Kiid;
    use kicad_math::Vector2L;

    fn item(id: u8) -> Result<ItemDescriptor, Error> {
        Ok(ItemDescriptor {
            id: KiidPath::from_kiids(&[Kiid::from_bytes([id; 16])]).map_err(|_| Error::Alloc)?,
            ..ItemDescriptor::default()
        })
    }
    #[test]
    fn ties_use_input_indices_and_output_uses_key_order() -> Result<(), Error> {
        let a = [item(9)?, item(1)?];
        let b = [item(8)?, item(2)?];
        let reconciler = IdentityReconciler::with_config(Config {
            similarity_threshold: 0.6,
            ..Config::default()
        });
        let r = reconciler.reconcile(&a, &b)?;
        assert_eq!(r.similarity_matches(), 2);
        assert_eq!(
            r.a_to_b()
                .first()
                .map(|(a, b)| (a.as_slice(), b.as_slice())),
            Some((
                a.get(1).ok_or(Error::Invariant)?.id.as_slice(),
                b.get(1).ok_or(Error::Invariant)?.id.as_slice()
            ))
        );
        Ok(())
    }
    #[test]
    fn duplicate_report_follows_second_occurrence_order() -> Result<(), Error> {
        let a = [item(4)?, item(2)?, item(4)?, item(2)?, item(4)?];
        let r = IdentityReconciler::new().reconcile(&a, &[])?;
        assert_eq!(r.duplicates_a().first(), a.first().map(|v| &v.id));
        assert_eq!(r.duplicates_a().len(), 2);
        assert!(r.a_only().is_empty());
        let r = IdentityReconciler::with_config(Config {
            detect_duplicates: false,
            ..Config::default()
        })
        .reconcile(&a, &[])?;
        assert!(r.duplicates_a().is_empty());
        assert_eq!(r.a_only().len(), 2);
        Ok(())
    }
    #[test]
    fn direct_matches_skip_geometry_and_results_own_ids() -> Result<(), Error> {
        let mut a = [item(1)?];
        let b = [item(1)?];
        a.first_mut()
            .ok_or(Error::Invariant)?
            .bbox
            .set_size(Vector2L::new(i64::MIN, 0));
        let r = IdentityReconciler::new().reconcile(&a, &b)?;
        a.first_mut()
            .ok_or(Error::Invariant)?
            .id
            .try_push(Kiid::from_bytes([2; 16]))
            .map_err(|_| Error::Alloc)?;
        assert_eq!(r.a_to_b().first().map(|(a, _)| a.as_slice().len()), Some(1));
        Ok(())
    }
    #[test]
    fn box_end_arithmetic_only_runs_after_origin_match() -> Result<(), Error> {
        let mut a = item(1)?;
        let mut b = item(2)?;
        a.bbox.set_origin(Vector2I::new(i32::MAX, 0));
        a.bbox.set_size(Vector2L::new(i64::MAX, 0));
        let r = IdentityReconciler::with_config(Config {
            position_tolerance: 1,
            ..Config::default()
        });
        assert_eq!(r.score_similarity(&a, &b)?, 0.4);
        b.bbox.set_origin(Vector2I::new(i32::MAX, 0));
        assert!(matches!(
            r.score_similarity(&a, &b),
            Err(Error::Geometry(_))
        ));
        Ok(())
    }
    #[test]
    fn repeated_a_properties_keep_source_asymmetry() -> Result<(), Error> {
        let mut a = item(1)?;
        let mut b = item(2)?;
        push(&mut a.key_props, (WxString::default(), Vec::new()))?;
        push(&mut a.key_props, (WxString::default(), Vec::new()))?;
        push(&mut b.key_props, (WxString::default(), Vec::new()))?;
        let r = IdentityReconciler::new();
        assert_eq!(r.score_similarity(&a, &b)?, 1.0);
        assert_eq!(r.score_similarity(&b, &a)?, 0.8);
        Ok(())
    }
}
