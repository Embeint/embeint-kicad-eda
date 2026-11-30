// SPDX-License-Identifier: GPL-3.0-or-later
//! The public corpus is accepted by the Rust shim (no refusal; only the `group` and `overlay`
//! cases defer, to the owner of their constructors), and its
//! R-tree programs reach every mutation branch of the accepted DYNAMIC_RTREE port that a
//! VIEW_RTREE can reach.
use kicad_view_shim::{dispatch, rtree_branches};
use serde_json::Value;

const CASES: &str =
    include_str!("../../../port/cases/include.view.application.thin.replacement.p001.jsonl");

#[test]
fn every_public_case_succeeds_and_every_branch_is_reached() {
    let mut total = kicad_rtree::Branches::default();
    let mut cases = 0;
    for line in CASES.lines() {
        let reply: Value = dispatch(line);
        let case = reply["case"].as_str().unwrap_or_default();
        if case.starts_with("group-") || case.starts_with("overlay-") {
            // Their constructors are defined in common/view/*.cpp: every such case defers there.
            assert_eq!(reply["error"]["kind"], "unported", "{case}");
            assert_eq!(
                reply["error"]["unit"], "common.view.application.ui.p002",
                "{case}"
            );
        } else {
            assert!(reply.get("result").is_some(), "{case}");
        }
        if let Some(b) = rtree_branches(line) {
            total.leaf_splits += b.leaf_splits;
            total.internal_splits += b.internal_splits;
            total.forced_reinserts += b.forced_reinserts;
            total.nonroot_reinserts += b.nonroot_reinserts;
            total.root_splits += b.root_splits;
            total.root_condensations += b.root_condensations;
            total.leaf_orphans += b.leaf_orphans;
            total.internal_orphans += b.internal_orphans;
            total.empty_child_frees += b.empty_child_frees;
            total.fallback_removals += b.fallback_removals;
        }
        cases += 1;
    }
    eprintln!("{cases} cases; R-tree branches reached: {total:?}");
    for (name, count) in [
        ("leaf_splits", total.leaf_splits),
        ("internal_splits", total.internal_splits),
        ("forced_reinserts", total.forced_reinserts),
        ("nonroot_reinserts", total.nonroot_reinserts),
        ("root_splits", total.root_splits),
        ("root_condensations", total.root_condensations),
        ("leaf_orphans", total.leaf_orphans),
        ("internal_orphans", total.internal_orphans),
        ("empty_child_frees", total.empty_child_frees),
        ("fallback_removals", total.fallback_removals),
    ] {
        assert!(count > 0, "{name} never reached");
    }
}
