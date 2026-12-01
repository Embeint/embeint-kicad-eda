// SPDX-License-Identifier: GPL-3.0-or-later
//! The shape_file_io.cpp bodies against a host that records every stdio call.
use crate::box2::Box2I;
use crate::shape::{Shape, ShapeError, SHAPE_SOURCE_UNIT};
use crate::shape_arc::ShapeArc;
use crate::shape_file_io::{CFile, CStdio, IoMode, ShapeFileIo, DEFAULT_NAME};
use crate::shape_line_chain::{ShapeLineChain, SHAPES_ARE_PT};
use crate::vector::Vector2;

const STDOUT: CFile = CFile(1);
const OPENED: CFile = CFile(7);

#[derive(Debug, PartialEq, Eq)]
enum Call {
    Open(Vec<u8>, &'static str),
    Print(CFile, Vec<u8>),
    Flush(CFile),
    Close(CFile),
}

/// Records the calls; `fopen` succeeds unless `fail` is set.
#[derive(Default)]
struct Recorder {
    calls: Vec<Call>,
    fail: bool,
}

impl CStdio for Recorder {
    fn stdout(&self) -> CFile {
        STDOUT
    }
    fn fopen(&mut self, path: &[u8], mode: &'static str) -> Option<CFile> {
        self.calls.push(Call::Open(path.to_vec(), mode));
        (!self.fail).then_some(OPENED)
    }
    fn fprintf(&mut self, file: CFile, output: &[u8]) {
        self.calls.push(Call::Print(file, output.to_vec()));
    }
    fn fflush(&mut self, file: CFile) {
        self.calls.push(Call::Flush(file));
    }
    fn fclose(&mut self, file: CFile) {
        self.calls.push(Call::Close(file));
    }
}

fn print(file: CFile, text: &str) -> Call {
    Call::Print(file, text.as_bytes().to_vec())
}

fn chain(points: &[(i32, i32)], closed: bool) -> ShapeLineChain {
    ShapeLineChain::from_members(
        points.iter().map(|&(x, y)| Vector2::new(x, y)).collect(),
        vec![SHAPES_ARE_PT; points.len()],
        Vec::new(),
        closed,
        0,
        Box2I::default(),
    )
}

#[test]
fn modes_open_their_c_library_modes() -> Result<(), ShapeError> {
    for (mode, text) in [
        (IoMode::READ, "rb"),
        (IoMode::APPEND, "ab"),
        (IoMode::WRITE, "wb"),
    ] {
        let mut host = Recorder::default();
        let io = ShapeFileIo::open(&mut host, b"dir/a.txt\0ignored", mode)?;
        assert_eq!(io.file(), Some(OPENED));
        assert_eq!(io.mode(), mode);
        assert!(!io.group_active());
        io.destroy(&mut host);
        assert_eq!(
            host.calls,
            [Call::Open(b"dir/a.txt".to_vec(), text), Call::Close(OPENED)]
        );
    }
    Ok(())
}

#[test]
fn an_empty_name_opens_nothing_and_an_unnamed_mode_with_a_name_is_undefined(
) -> Result<(), ShapeError> {
    let unnamed = IoMode::from_value(3).ok_or(ShapeError::Undefined)?;
    let mut host = Recorder::default();
    let mut io = ShapeFileIo::open(&mut host, b"", unnamed)?;
    assert_eq!((io.file(), io.mode()), (None, unnamed));
    io.begin_group(&mut host, b"g");
    io.end_group(&mut host);
    io.write(&mut host, None, DEFAULT_NAME)?;
    io.destroy(&mut host);
    assert!(host.calls.is_empty());
    assert_eq!(
        ShapeFileIo::open(&mut host, b"\0", unnamed),
        Err(ShapeError::Undefined)
    );
    assert!(host.calls.is_empty());
    assert_eq!(IoMode::from_value(4), None);
    assert_eq!(IoMode::from_value(-1), None);
    Ok(())
}

#[test]
fn a_name_starting_with_nul_opens_the_empty_path() -> Result<(), ShapeError> {
    let mut host = Recorder {
        fail: true,
        ..Recorder::default()
    };
    let mut io = ShapeFileIo::open(&mut host, b"\0a", IoMode::WRITE)?;
    assert_eq!(io.file(), None);
    io.begin_group(&mut host, b"g");
    io.destroy(&mut host);
    assert_eq!(host.calls, [Call::Open(Vec::new(), "wb")]);
    Ok(())
}

#[test]
fn groups_and_writes_on_stdout() -> Result<(), ShapeError> {
    let mut host = Recorder::default();
    let mut io = ShapeFileIo::new(&host);
    assert_eq!((io.file(), io.mode()), (Some(STDOUT), IoMode::WRITE));
    let c = chain(&[(1, -2), (i32::MIN, i32::MAX)], true);
    io.write(&mut host, Some(&c), DEFAULT_NAME)?;
    io.end_group(&mut host);
    io.begin_group(&mut host, b"a\0b");
    io.write(&mut host, Some(&chain(&[], false)), b"n m")?;
    assert!(io.read().is_none());
    io.destroy(&mut host);
    assert_eq!(
        host.calls,
        [
            print(STDOUT, "group default\n"),
            print(
                STDOUT,
                "shape 2 <noname> SHAPE_LINE_CHAIN( { VECTOR2I( 1, -2), VECTOR2I( -2147483648, 2147483647)}, true );\n"
            ),
            Call::Flush(STDOUT),
            print(STDOUT, "group a\n"),
            print(STDOUT, "shape 2 n m SHAPE_LINE_CHAIN( { }, false );\n"),
            Call::Flush(STDOUT),
            print(STDOUT, "endgroup\n"),
        ]
    );
    Ok(())
}

#[test]
fn read_mode_writes_but_never_ends_a_group() -> Result<(), ShapeError> {
    let mut host = Recorder::default();
    let mut io = ShapeFileIo::open(&mut host, b"r", IoMode::READ)?;
    io.begin_group(&mut host, b"g");
    assert!(io.group_active());
    io.destroy(&mut host);
    assert_eq!(
        host.calls,
        [
            Call::Open(b"r".to_vec(), "rb"),
            print(OPENED, "group g\n"),
            Call::Close(OPENED)
        ]
    );
    Ok(())
}

#[test]
fn a_null_shape_is_undefined_only_on_an_open_stream() -> Result<(), ShapeError> {
    let mut host = Recorder::default();
    let mut io = ShapeFileIo::new(&host);
    assert_eq!(
        io.write(&mut host, None, DEFAULT_NAME),
        Err(ShapeError::Undefined)
    );
    assert!(host.calls.is_empty());
    io.destroy(&mut host);
    Ok(())
}

#[test]
fn a_deferred_format_stops_after_the_default_group() -> Result<(), ShapeError> {
    let mut host = Recorder::default();
    let mut io = ShapeFileIo::new(&host);
    let arc = ShapeArc::new();
    assert_eq!(
        io.write(&mut host, Some(&arc as &dyn Shape), DEFAULT_NAME),
        Err(ShapeError::Unported {
            upstream: "SHAPE::Format",
            unit: SHAPE_SOURCE_UNIT
        })
    );
    assert_eq!(host.calls, [print(STDOUT, "group default\n")]);
    Ok(())
}
