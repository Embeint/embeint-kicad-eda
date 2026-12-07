// SPDX-License-Identifier: GPL-3.0-or-later
//! Exact adapter for the 40 header-owned preview manager bodies. Source-owned transitions
//! are separately deferred; explicit member fixtures never stand in for constructor checks.
use kicad_math::arc_construction::ArcSolution;
use kicad_math::eda_angle::EdaAngle;
use kicad_math::shape_line_chain::ShapeLineChain;
use kicad_math::{Vector2, Vector2I};
use kicad_preview_items::arc_geom_manager::{ArcGeomManager, ArcMembers};
use kicad_preview_items::bezier_geom_manager::{BezierGeomManager, BezierMembers};
use kicad_preview_items::coports::ArcDrawMode;
use kicad_preview_items::ellipse_geom_manager::{EllipseGeomManager, EllipseMembers};
use kicad_preview_items::multistep_geom_manager::{
    MultistepGeomManager, MultistepGeomManagerExt, MultistepState,
};
use kicad_preview_items::polygon_geom_manager::{PolygonClient, PolygonGeomManager};
use kicad_preview_items::two_point_geom_manager::{LeaderMode, TwoPointGeometryManager};
use kicad_preview_items::{PreviewResult, ViewError};
use serde_json::{json, Value};

const INVALID: &str = "invalid preview input";
const UNDEFINED: &str = "undefined preview header operation";
type R<T> = Result<T, ViewError>;

fn invalid<T>() -> R<T> {
    Err(ViewError::ResourceLimit { operation: INVALID })
}
fn keys(v: &Value, names: &[&str]) -> R<()> {
    if !v
        .as_object()
        .is_some_and(|m| m.len() == names.len() && names.iter().all(|n| m.contains_key(*n)))
    {
        return invalid();
    }
    Ok(())
}
fn int(v: &Value) -> R<i32> {
    v.as_i64()
        .and_then(|n| i32::try_from(n).ok())
        .ok_or(ViewError::ResourceLimit { operation: INVALID })
}
fn boolean(v: &Value) -> R<bool> {
    v.as_bool()
        .ok_or(ViewError::ResourceLimit { operation: INVALID })
}
fn array(v: &Value) -> R<&Vec<Value>> {
    v.as_array()
        .filter(|a| a.len() <= 4096)
        .ok_or(ViewError::ResourceLimit { operation: INVALID })
}
fn point(v: &Value) -> R<Vector2I> {
    let a = array(v)?;
    if a.len() != 2 {
        return invalid();
    }
    Ok(Vector2::new(int(&a[0])?, int(&a[1])?))
}
fn bits(v: &Value) -> R<f64> {
    let s = v
        .as_str()
        .filter(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or(ViewError::ResourceLimit { operation: INVALID })?;
    u64::from_str_radix(s, 16)
        .map(f64::from_bits)
        .map_err(|_| ViewError::ResourceLimit { operation: INVALID })
}
fn encode(v: f64) -> String {
    format!("{:016x}", v.to_bits())
}
fn p(v: Vector2I) -> Value {
    json!([v.x, v.y])
}
fn base(step: i32) -> MultistepState {
    MultistepState::from_members(false, Vector2I::default(), step)
}
fn observe<M: MultistepGeomManager>(m: &M) -> R<Value> {
    Ok(
        json!({"step":m.get_step(),"complete":m.is_complete()?,"reset":m.is_reset(),
        "changed":m.has_geometry_changed(),"last":p(m.get_last_point()),"max":m.get_max_step()?}),
    )
}

fn two_point(v: &Value) -> R<Value> {
    keys(v, &["op", "steps", "mirror"])?;
    let mirror = boolean(&v["mirror"])?;
    let mut manager = TwoPointGeometryManager::new();
    let mut states = Vec::new();
    let steps = array(&v["steps"])?;
    states
        .try_reserve_exact(steps.len() + 1)
        .map_err(|_| ViewError::ResourceLimit {
            operation: "states allocation",
        })?;
    states.push(two_state(&manager, mirror)?);
    for step in steps {
        match step["op"].as_str() {
            Some("origin") => {
                keys(step, &["op", "value"])?;
                manager.set_origin(point(&step["value"])?);
            }
            Some("end") => {
                keys(step, &["op", "value"])?;
                manager.set_end(point(&step["value"])?)?;
            }
            Some("snap") => {
                keys(step, &["op", "value"])?;
                manager.set_angle_snap(LeaderMode(int(&step["value"])?));
            }
            Some("reset") => {
                keys(step, &["op"])?;
                manager.reset();
            }
            _ => return invalid(),
        }
        states.push(two_state(&manager, mirror)?);
    }
    Ok(json!({"states":states}))
}

fn two_state(m: &TwoPointGeometryManager, mirror: bool) -> R<Value> {
    let bbox = if mirror {
        use kicad_preview_items::mirror_axis_item::MirrorAxisItem;
        use kicad_preview_items::simple_overlay_item::SimpleOverlayItem;
        use kicad_view::view_item::{ViewItem, ViewItemBase};
        let overlay = SimpleOverlayItem::from_members(
            ViewItemBase::new(false, false),
            kicad_gal::Color4D::default(),
            kicad_gal::Color4D::default(),
            1.0,
        );
        // Genuine caller body, over the accepted explicit overlay member fixture. The native
        // caller uses its real constructor. This qualifies ViewBBox and the manager seam only.
        let b = MirrorAxisItem::with_overlay(overlay, m).view_bbox()?;
        json!({"origin":p(b.origin()),"size":[b.size().x,b.size().y]})
    } else {
        Value::Null
    };
    Ok(
        json!({"origin":p(m.get_origin()),"end":p(m.get_end()),"snap":m.get_angle_snap().0,
        "reset":m.is_reset(),"empty":m.is_empty(),"mirror_bbox":bbox}),
    )
}

fn arc(v: &Value) -> R<Value> {
    keys(v, &["op", "fixture", "snap", "index", "action"])?;
    let mut m = ArcGeomManager::new();
    if !v["fixture"].is_null() {
        let f = &v["fixture"];
        keys(
            f,
            &["step", "mode", "seed", "points", "direction", "solution"],
        )?;
        let pts = array(&f["points"])?;
        let dir = array(&f["direction"])?;
        if pts.len() != 3 || dir.len() != 2 {
            return invalid();
        }
        let s = &f["solution"];
        keys(s, &["valid", "start", "mid", "end", "center", "radius"])?;
        let center = array(&s["center"])?;
        if center.len() != 2 {
            return invalid();
        }
        m = ArcGeomManager::from_members(ArcMembers {
            base: base(int(&f["step"])?),
            mode: ArcDrawMode(int(&f["mode"])?),
            has_seed: boolean(&f["seed"])?,
            points: [point(&pts[0])?, point(&pts[1])?, point(&pts[2])?],
            direction: Vector2::new(bits(&dir[0])?, bits(&dir[1])?),
            solution: ArcSolution {
                valid: boolean(&s["valid"])?,
                start: point(&s["start"])?,
                mid: point(&s["mid"])?,
                end: point(&s["end"])?,
                center: Vector2::new(bits(&center[0])?, bits(&center[1])?),
                radius: bits(&s["radius"])?,
            },
            ..ArcMembers::default()
        });
    }
    m.set_angle_snap(boolean(&v["snap"])?);
    if !v["fixture"].is_null() && v["action"] != "none" {
        return invalid();
    }
    action(&mut m, &v["action"])?;
    let point = *m.get_point(int(&v["index"])?)?;
    let s = m.get_solution();
    let direction = m.get_tangent_direction();
    Ok(
        json!({"base":observe(&m)?,"mode":m.get_mode().0,"seed":m.has_tangent_seed(),
        "preview":m.has_preview(),"exact":m.uses_exact_endpoints(),"point_index":m.get_point_index()?,
        "point":p(point),"direction":[encode(direction.x),encode(direction.y)],
        "direction_click":m.uses_direction_click(),"regresses":m.reject_regresses()?,"step":m.get_arc_step()?,
        "snap":m.members().angle_snap,"clockwise":m.members().clockwise,
        "solution":{"valid":s.valid,"start":p(s.start),"mid":p(s.mid),"end":p(s.end),
            "center":[encode(s.center.x),encode(s.center.y)],"radius":encode(s.radius)}}),
    )
}

fn action<M: MultistepGeomManager>(m: &mut M, v: &Value) -> R<()> {
    match v.as_str() {
        Some("none") => Ok(()),
        Some("accept") => m.add_point(Vector2::new(11, 17), true),
        Some("reset") => m.reset(),
        Some("remove") => m.remove_last_point(),
        _ => invalid(),
    }
}

fn bezier(v: &Value) -> R<Value> {
    keys(v, &["op", "fixture", "action"])?;
    let mut m = BezierGeomManager::new();
    if !v["fixture"].is_null() {
        keys(&v["fixture"], &["step"])?;
        if v["action"] != "none" {
            return invalid();
        }
        m = BezierGeomManager::from_members(BezierMembers {
            base: base(int(&v["fixture"]["step"])?),
            ..BezierMembers::default()
        });
    }
    if matches!(
        v["action"].as_str(),
        Some("source_full" | "source_reject" | "source_remove")
    ) {
        m.add_point(Vector2::new(1, 2), true)?;
        m.add_point(Vector2::new(3, 4), true)?;
        if v["action"] == "source_reject" {
            m.add_point(Vector2::new(1, 2), true)?;
        } else {
            m.add_point(Vector2::new(5, 6), true)?;
            m.add_point(Vector2::new(7, 8), true)?;
            if v["action"] == "source_remove" {
                m.remove_last_point()?;
            }
        }
    } else {
        action(&mut m, &v["action"])?;
    }
    let members = m.members();
    Ok(json!({"base":observe(&m)?,"step":m.get_bezier_step()?,
        "points":[p(members.start),p(members.control_c1),p(members.end),p(members.control_c2)]}))
}

fn ellipse(v: &Value) -> R<Value> {
    keys(v, &["op", "fixture", "action"])?;
    let mut m = EllipseGeomManager::new();
    if !v["fixture"].is_null() {
        let f = &v["fixture"];
        keys(f, &["step", "c1", "c2", "start", "end"])?;
        if v["action"] != "none" {
            return invalid();
        }
        m = EllipseGeomManager::from_members(EllipseMembers {
            base: base(int(&f["step"])?),
            bbox_c1: point(&f["c1"])?,
            bbox_c2: point(&f["c2"])?,
            start_angle: EdaAngle::degrees(bits(&f["start"])?),
            end_angle: EdaAngle::degrees(bits(&f["end"])?),
            ..EllipseMembers::default()
        });
    }
    action(&mut m, &v["action"])?;
    Ok(
        json!({"base":observe(&m)?,"step":m.get_ellipse_step()?,"c1":p(m.get_bbox_corner1()),
        "c2":p(m.get_bbox_corner2()),"start":encode(m.get_start_angle().as_degrees()),
        "end":encode(m.get_end_angle().as_degrees()),"radii":[encode(m.members().major_radius),encode(m.members().minor_radius)]}),
    )
}

struct Client<'a>(&'a std::cell::Cell<i32>);
impl Drop for Client<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}
impl PolygonClient for Client<'_> {
    fn on_first_point(&mut self, _: &mut PolygonGeomManager<'_>) -> PreviewResult<bool> {
        Ok(true)
    }
    fn on_geometry_change(&mut self, _: &PolygonGeomManager<'_>) -> PreviewResult<()> {
        Ok(())
    }
    fn on_complete(&mut self, _: &PolygonGeomManager<'_>) -> PreviewResult<()> {
        Ok(())
    }
}
fn chain(v: &Value) -> R<ShapeLineChain> {
    let mut chain = ShapeLineChain::new();
    for pt in array(v)? {
        chain
            .append(point(pt)?, true)
            .map_err(|_| ViewError::ResourceLimit {
                operation: "chain allocation",
            })?;
    }
    Ok(chain)
}
fn polygon(v: &Value) -> R<Value> {
    keys(
        v,
        &[
            "op", "mode", "allowed", "locked", "leader", "loop", "enable",
        ],
    )?;
    let destroyed = std::cell::Cell::new(0);
    let mut client = Client(&destroyed);
    let mut m = PolygonGeomManager::from_members(
        &mut client,
        LeaderMode(int(&v["mode"])?),
        boolean(&v["allowed"])?,
        chain(&v["locked"])?,
        chain(&v["leader"])?,
        chain(&v["loop"])?,
    );
    let before = m.intersections_allowed();
    m.allow_intersections(boolean(&v["enable"])?);
    let points = |c: &ShapeLineChain| c.cpoints().iter().map(|v| p(*v)).collect::<Vec<_>>();
    let mut result = json!({"before":before,"allowed":m.intersections_allowed(),"mode":m.get_leader_mode().0,
        "locked":points(m.get_locked_in_points()),"leader":points(m.get_leader_line_points()),
        "loop":points(m.get_loop_line_points())});
    drop(m);
    drop(client);
    result["client_destroy"] = json!(destroyed.get());
    Ok(result)
}

pub(super) fn run(v: &Value) -> Result<Value, super::Error> {
    let result = match v["op"].as_str() {
        Some("two_point") => two_point(v),
        Some("arc") => arc(v),
        Some("bezier") => bezier(v),
        Some("ellipse") => ellipse(v),
        Some("polygon") => polygon(v),
        _ => invalid(),
    };
    result.map_err(|e| match e {
        ViewError::Unported { upstream, unit } => super::Error::Unported { upstream, unit },
        ViewError::Undefined { .. } | ViewError::Box(_) => super::Error::Invalid(UNDEFINED.into()),
        _ => super::Error::Invalid(INVALID.into()),
    })
}
