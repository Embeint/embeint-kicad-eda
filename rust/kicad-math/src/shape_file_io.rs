// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad libs/kimath/src/geometry/shape_file_io.cpp.
// Copyright (C) 2013 CERN, author Tomasz Wlostowski.
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `SHAPE_FILE_IO` (libs/kimath/src/geometry/shape_file_io.cpp) at pin
//! 4cf939778df04d2b747bb2c4714fc5014a7565c7, owned by
//! `libs.kimath.src.geometry.shape_file_io.application.pure.p001`.
//!
//! The class writes shapes to a C stdio stream. The port keeps every body's branches and
//! statement order and leaves the C library to the caller: [`CStdio`] is the narrow host
//! boundary (`stdout`, `fopen`, `fprintf` of already formatted bytes, `fflush`, `fclose`), so the
//! port itself touches no file system and stays portable. The port does the `fprintf`
//! formatting: `%s` writes the bytes of the `std::string` up to its first NUL (`c_str()`), `%d`
//! the decimal `int`. `fopen` receives the file name up to its first NUL as well, while the
//! emptiness test reads the whole `std::string` (`aFilename.length()`).
//!
//! The reference build defines `NDEBUG`, so the `assert()`s of `Read`, `BeginGroup`, `EndGroup`
//! and `Write` are empty: a write to a stream opened for reading reaches `fprintf`, which fails
//! on that stream (the host's concern), and `Read` returns `nullptr`.
//!
//! Undefined evaluations are [`ShapeError::Undefined`], refused before any effect:
//! the constructor with a mode outside the three enumerators and a non-empty name returns with
//! `m_file` and `m_mode` uninitialised (the destructor then reads `m_file`), and `Write` with a
//! null shape on an open stream dereferences it. `Write` calls the shape's virtual `Format`
//! ([`Shape::format`]); a body another unit has not ported yet is that unit's
//! [`ShapeError::Unported`], returned where the call is made.
//!
//! A C++ destructor runs implicitly; here it is [`ShapeFileIo::destroy`], which needs the host.
//! The header's default arguments (`"<noname>"` names, `IOM_READ`) are bound by C++ callers;
//! Rust callers pass them, [`DEFAULT_NAME`] and [`IoMode::READ`].
use crate::shape::{Shape, ShapeError, ShapeResult};

/// This unit.
pub const UNIT: &str = "libs.kimath.src.geometry.shape_file_io.application.pure.p001";

/// The default `aName` of `BeginGroup` and `Write` (shape_file_io.h).
pub const DEFAULT_NAME: &[u8] = b"<noname>";

/// A `FILE*` the host handed out: an opaque, non-null stream. `nullptr` is `None` where a
/// pointer may be null.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CFile(pub u32);

/// The C stdio functions `SHAPE_FILE_IO` calls, on the caller's C library and file system.
pub trait CStdio {
    /// The current value of `stdout`.
    fn stdout(&self) -> CFile;
    /// `fopen( aPath, aMode )`, `None` on failure. `aPath` holds no NUL; `aMode` is `"rb"`,
    /// `"wb"` or `"ab"`.
    fn fopen(&mut self, path: &[u8], mode: &'static str) -> Option<CFile>;
    /// `fprintf( aFile, ... )` with the already formatted output; its result is unused.
    fn fprintf(&mut self, file: CFile, output: &[u8]);
    /// `fflush( aFile )`; its result is unused.
    fn fflush(&mut self, file: CFile);
    /// `fclose( aFile )`; its result is unused.
    fn fclose(&mut self, file: CFile);
}

/// `SHAPE_FILE_IO::IO_MODE`. The enumeration has no fixed underlying type, so its values are
/// those of the smallest bit-field holding the enumerators, 0 to 3; 3 names no enumerator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IoMode(u8);

impl IoMode {
    /// `IOM_READ`.
    pub const READ: IoMode = IoMode(0);
    /// `IOM_APPEND`.
    pub const APPEND: IoMode = IoMode(1);
    /// `IOM_WRITE`.
    pub const WRITE: IoMode = IoMode(2);

    /// The value `aValue`, `None` outside the enumeration's values (0 to 3), where the
    /// conversion is undefined.
    pub const fn from_value(value: i32) -> Option<IoMode> {
        match value {
            0..=3 => Some(IoMode(value as u8)),
            _ => None,
        }
    }

    /// The numeric value.
    pub const fn value(self) -> i32 {
        self.0 as i32
    }
}

/// `std::string::c_str()` read as a C string: the bytes before the first NUL.
fn c_str(s: &[u8]) -> &[u8] {
    match s.iter().position(|&b| b == 0) {
        Some(end) => &s[..end],
        None => s,
    }
}

/// `SHAPE_FILE_IO`: saves shapes to a C stdio stream.
#[derive(Debug, PartialEq, Eq)]
pub struct ShapeFileIo {
    /// `m_file`; `None` is `nullptr`.
    file: Option<CFile>,
    /// `m_groupActive`.
    group_active: bool,
    /// `m_mode`.
    mode: IoMode,
}

impl ShapeFileIo {
    /// `SHAPE_FILE_IO()`: writes to the current `stdout`.
    pub fn new(host: &dyn CStdio) -> Self {
        Self {
            group_active: false,
            mode: IoMode::WRITE,
            file: Some(host.stdout()),
        }
    }

    /// `SHAPE_FILE_IO( const std::string& aFilename, SHAPE_FILE_IO::IO_MODE aMode )`.
    ///
    /// A non-empty `aFilename` is opened `"rb"`, `"ab"` or `"wb"` for `IOM_READ`, `IOM_APPEND`
    /// and `IOM_WRITE`; a failed `fopen` leaves `m_file` null. An empty name sets `m_file` to
    /// `nullptr` without opening anything. Any other mode with a non-empty name returns before
    /// `m_file` and `m_mode` are set, which is undefined once the object is used or destroyed.
    pub fn open(host: &mut dyn CStdio, filename: &[u8], mode: IoMode) -> ShapeResult<Self> {
        let group_active = false;

        let file = if !filename.is_empty() {
            let open_mode = match mode {
                IoMode::READ => "rb",
                IoMode::WRITE => "wb",
                IoMode::APPEND => "ab",
                _ => return Err(ShapeError::Undefined),
            };
            host.fopen(c_str(filename), open_mode)
        } else {
            None
        };

        // fixme: exceptions
        Ok(Self {
            file,
            group_active,
            mode,
        })
    }

    /// `~SHAPE_FILE_IO()`: an open group is ended unless the stream was opened for reading,
    /// and the stream is closed unless it is the current `stdout`.
    pub fn destroy(self, host: &mut dyn CStdio) {
        let Some(file) = self.file else {
            return;
        };

        if self.group_active && self.mode != IoMode::READ {
            host.fprintf(file, b"endgroup\n");
        }

        if file != host.stdout() {
            host.fclose(file);
        }
    }

    /// `Read()`: the reading body is commented out upstream; `assert( false )` is empty and the
    /// result is `nullptr`.
    pub fn read(&mut self) -> Option<Box<dyn Shape>> {
        None
    }

    /// `BeginGroup( const std::string& aName )`.
    pub fn begin_group(&mut self, host: &mut dyn CStdio, name: &[u8]) {
        let Some(file) = self.file else {
            return;
        };

        let mut output = b"group ".to_vec();
        output.extend_from_slice(c_str(name));
        output.push(b'\n');
        host.fprintf(file, &output);
        self.group_active = true;
    }

    /// `EndGroup()`.
    pub fn end_group(&mut self, host: &mut dyn CStdio) {
        let Some(file) = self.file.filter(|_| self.group_active) else {
            return;
        };

        host.fprintf(file, b"endgroup\n");
        self.group_active = false;
    }

    /// `Write( const SHAPE* aShape, const std::string& aName )`; `None` is a null `aShape`.
    pub fn write(
        &mut self,
        host: &mut dyn CStdio,
        shape: Option<&dyn Shape>,
        name: &[u8],
    ) -> ShapeResult<()> {
        let Some(file) = self.file else {
            return Ok(());
        };

        // aShape->Format() dereferences the pointer: undefined for nullptr. Refused before the
        // body's first effect.
        let shape = shape.ok_or(ShapeError::Undefined)?;

        if !self.group_active {
            host.fprintf(file, b"group default\n");
        }

        let sh = shape.format(true)?;

        let mut output = b"shape ".to_vec();
        // aShape->Type() is the SHAPE_TYPE value, promoted to int for %d.
        output.extend_from_slice((shape.shape_type() as i32).to_string().as_bytes());
        output.push(b' ');
        output.extend_from_slice(c_str(name));
        output.push(b' ');
        output.extend_from_slice(c_str(sh.as_bytes()));
        output.push(b'\n');
        host.fprintf(file, &output);
        host.fflush(file);
        Ok(())
    }

    /// Header-owned reference overload; its only action is delegation to the pointer body.
    pub fn write_reference(
        &mut self,
        host: &mut dyn CStdio,
        shape: &dyn Shape,
        name: &[u8],
    ) -> ShapeResult<()> {
        self.write(host, Some(shape), name)
    }

    /// `m_file`, for harnesses that report the object's state.
    pub const fn file(&self) -> Option<CFile> {
        self.file
    }

    /// `m_groupActive`, for harnesses that report the object's state.
    pub const fn group_active(&self) -> bool {
        self.group_active
    }

    /// `m_mode`, for harnesses that report the object's state.
    pub const fn mode(&self) -> IoMode {
        self.mode
    }
}
