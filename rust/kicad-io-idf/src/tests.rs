// SPDX-License-Identifier: GPL-3.0-or-later
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use crate::common::{IdfDrillData, IdfOutline, IdfPoint, IdfSegment, MIN_ANG};
use crate::idf3::{KeyHoletype, KeyOwner, KeyPlating, KeyRefdes, OutlineType};
use crate::outlines::{BoardOutline, BoardOutlineMembers, RouteOutline};
use crate::{IdfError, IDF_OUTLINES_P001_UNIT, IDF_OUTLINES_P002_UNIT};

fn segment(tag: f64) -> Option<Box<IdfSegment>> {
    Some(Box::new(IdfSegment {
        start_point: IdfPoint::with_xy(tag, -tag),
        end_point: IdfPoint::with_xy(tag + 1.0, tag),
        center: IdfPoint::new(),
        angle: 0.0,
        offset_angle: 0.0,
        radius: 0.0,
    }))
}

#[test]
fn point_constructors_copy_bits() {
    let p = IdfPoint::new();
    assert_eq!((p.x.to_bits(), p.y.to_bits()), (0, 0));
    let nan = f64::from_bits(0x7ff0_0000_0000_0001);
    let q = IdfPoint::with_xy(nan, -0.0);
    assert_eq!(q.x.to_bits(), 0x7ff0_0000_0000_0001);
    assert_eq!(q.y.to_bits(), (-0.0f64).to_bits());
}

#[test]
fn outline_container_members() {
    let mut o = IdfOutline::new();
    assert!(o.empty());
    assert_eq!(o.size(), 0);
    assert_eq!(o.dir().to_bits(), 0);
    assert!(matches!(o.front(), Err(IdfError::Undefined { .. })));
    assert!(matches!(o.back(), Err(IdfError::Undefined { .. })));
    assert_eq!(o.begin().count(), 0);
    assert_eq!(o.end().count(), 0);

    let mut o = IdfOutline::from_members(2.5, vec![segment(1.0), segment(2.0), segment(3.0)]);
    assert_eq!(o.size(), 3);
    assert_eq!(o.front().unwrap().as_ref().unwrap().start_point.x, 1.0);
    assert_eq!(o.back().unwrap().as_ref().unwrap().start_point.x, 3.0);
    *o.front().unwrap() = segment(9.0);
    o.back().unwrap().as_mut().unwrap().angle = 45.0;
    let xs: Vec<f64> = o
        .begin()
        .map(|s| s.as_ref().unwrap().start_point.x)
        .collect();
    assert_eq!(xs, [9.0, 2.0, 3.0]);
    assert_eq!(o.end().count(), 0);
    for s in o.begin() {
        s.as_mut().unwrap().radius = 7.0;
    }
    assert!(o.begin().all(|s| s.as_ref().unwrap().radius == 7.0));
    o.clear();
    assert!(o.empty());
    assert_eq!(o.dir().to_bits(), 0);
}

#[test]
fn getters_return_members() {
    let drill = IdfDrillData::from_members(
        1.0,
        2.0,
        3.0,
        KeyPlating::PTH,
        KeyRefdes::BOARD,
        KeyHoletype::VIA,
        b"R1".to_vec(),
        b"VIA".to_vec(),
        KeyOwner(-7),
    );
    assert_eq!(drill.get_drill_owner(), KeyOwner(-7));
    let board: BoardOutline<()> = BoardOutline::from_members(BoardOutlineMembers {
        errormsg: b"bad\0outline\xff".to_vec(),
        outlines: vec![Box::new(IdfOutline::new())],
        owner: KeyOwner::MCAD,
        outline_type: OutlineType::OTLN_BOARD,
        single: false,
        comments: vec![],
        unit: crate::idf3::IdfUnit::UNIT_MM,
        parent: None,
        thickness: 1.6,
    });
    assert_eq!(board.get_error(), b"bad\0outline\xff");
}

#[test]
fn deferrals_name_their_owners() {
    assert_eq!(IdfPoint::new().calc_distance(&IdfPoint::new()), Ok(0.0));
    assert_eq!(
        crate::helpers::get_owner_string(KeyOwner::ECAD),
        Ok(b"ECAD".to_vec())
    );
    assert!(matches!(
        BoardOutline::<()>::new(),
        Err(IdfError::Unported { upstream: "BOARD_OUTLINE::BOARD_OUTLINE", unit })
            if unit == IDF_OUTLINES_P001_UNIT
    ));
    assert!(matches!(
        RouteOutline::<()>::new(None),
        Err(IdfError::Unported { unit, .. }) if unit == IDF_OUTLINES_P001_UNIT
    ));
    let base: BoardOutline<()> = BoardOutline::from_members(BoardOutlineMembers {
        errormsg: vec![],
        outlines: vec![],
        owner: KeyOwner::UNOWNED,
        outline_type: OutlineType::OTLN_ROUTE,
        single: true,
        comments: vec![],
        unit: crate::idf3::IdfUnit::UNIT_MM,
        parent: None,
        thickness: 0.0,
    });
    let mut route = RouteOutline::from_members(base, crate::idf3::IdfLayer::LYR_ALL);
    assert_eq!(
        route.get_layers(),
        Err(IdfError::Unported {
            upstream: "ROUTE_OUTLINE::GetLayers",
            unit: IDF_OUTLINES_P002_UNIT
        })
    );
    let mut o = IdfOutline::new();
    let mut first = segment(0.0);
    assert_eq!(o.push(&mut first), Ok(true));
    assert!(first.is_none());
    let mut rejected = segment(4.0);
    assert_eq!(o.push(&mut rejected), Ok(false));
    assert!(rejected.is_some());
    assert_eq!(o.size(), 1);
}

#[test]
fn enumerations_and_constants() {
    let all = crate::idf3::enumerations();
    assert_eq!(all.len(), 12);
    assert_eq!(all[8].0, "OUTLINE_TYPE");
    assert_eq!(all[8].1.last(), Some(&("OTLN_INVALID", 9)));
    assert_eq!(KeyOwner(2).name(), Some("ECAD"));
    assert_eq!(KeyOwner(3).name(), None);
    assert_eq!(MIN_ANG.to_bits(), 0.01f64.to_bits());
}

#[test]
fn read_note_preserves_partial_numeric_assignment_and_marks_invalid() {
    use crate::{
        common::IdfNote,
        idf3::{FileState, IdfUnit},
        stream::MemoryInput,
    };
    let mut note = IdfNote::new().unwrap();
    note.set_position(7.0, 8.0).unwrap();
    let mut state = FileState::FILE_OUTLINE;
    let result = note.read_note(
        &mut MemoryInput::new(b"1 malformed 3 4 text\n".to_vec()),
        &mut state,
        IdfUnit::UNIT_MM,
    );
    assert!(matches!(result, Err(IdfError::Source { .. })));
    assert_eq!(state, FileState::FILE_INVALID);
    assert_eq!(note.get_position(), Ok((1.0, 0.0)));
    assert_eq!(note.get_size(), Ok((0.0, 0.0)));
}

#[test]
fn token_failure_keeps_output_and_advances_only_the_reached_index() {
    let mut token = b"prior".to_vec();
    let mut quoted = false;
    let mut index = 0;
    assert_eq!(
        crate::helpers::get_idf_string(b"\"unterminated", &mut token, &mut quoted, &mut index),
        Ok(false)
    );
    assert_eq!(token, b"prior");
    assert!(quoted);
    assert_eq!(index, 13);
    index = -1;
    assert_eq!(
        crate::helpers::get_idf_string(b"valid", &mut token, &mut quoted, &mut index),
        Ok(false)
    );
    assert_eq!(index, -1);
    assert!(quoted);
}

#[test]
fn output_eof_alone_does_not_become_fail_and_c_string_drill_fields_truncate() {
    use crate::{
        common::IdfNote,
        idf3::IdfUnit,
        stream::{MemoryOutput, Output},
    };
    let mut output = MemoryOutput {
        state: 2,
        ..MemoryOutput::default()
    };
    assert_eq!(
        IdfNote::new()
            .unwrap()
            .write_note(&mut output, IdfUnit::UNIT_MM),
        Ok(true)
    );
    assert_eq!(output.state(), 2);
    assert!(output.bytes.is_empty());
    let mut drill = IdfDrillData::with_values(
        1.,
        2.,
        3.,
        KeyPlating::PTH,
        b"R\0tail",
        b"custom\0tail",
        KeyOwner::MCAD,
    )
    .unwrap();
    let mut output = MemoryOutput::default();
    drill.write(&mut output, IdfUnit::UNIT_MM).unwrap();
    assert_eq!(
        output.bytes,
        b"1.000 2.00000 3.00000 PTH \"R \"custom MCAD\n"
    );
}

#[test]
fn winding_retains_the_target_sse2_nan_destination() {
    let mut outline = IdfOutline::new();
    let a = IdfPoint::with_xy(0.0, f64::from_bits(0x7ff8_0000_0000_0001));
    let b = IdfPoint::with_xy(1.0, f64::from_bits(0xfff8_0000_0000_0002));
    let mut slot = Some(Box::new(IdfSegment::line(&a, &b).unwrap()));
    assert_eq!(outline.push(&mut slot), Ok(true));
    assert_eq!(outline.dir().to_bits(), 0x7ff8_0000_0000_0001);
}

#[test]
fn point_distance_preserves_the_quieted_target_payload() {
    let a = IdfPoint::with_xy(f64::from_bits(0x7ff8_0000_0000_0001), 1e200);
    let b = IdfPoint::with_xy(-1e250, 1.0);
    assert_eq!(
        a.calc_distance(&b).unwrap().to_bits(),
        0x7ff8_0000_0000_0001
    );
}
