// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2013-2017  Cirilo Bernardo
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.

//! The classes of `idf_common.h`: `IDF_ERROR`, `IDF_NOTE`, `IDF_DRILL_DATA`, `IDF_POINT`,
//! `IDF_SEGMENT` and `IDF_OUTLINE`, and the `MIN_ANG` macro.
//!
//! Retains the accepted inline bodies and every definition of `idf_common.cpp`. Stream
//! services are explicit and source exceptions retain their complete public message.

use crate::helpers::{
    compare_token, fetch_idf_line, get_idf_string, parse_owner, IDF_MIN_DIA_MM, IDF_MIN_DIA_THOU,
    IDF_MIN_DIA_TNM, IDF_THOU_TO_MM, IDF_TNM_TO_MM,
};
use crate::idf3::{FileState, IdfUnit, IdfVersion, KeyHoletype, KeyOwner, KeyPlating, KeyRefdes};
use crate::stream::extract_double;
use crate::IdfError;
fn site(line: u32) -> IdfError {
    crate::source_sites::error("common", line, None)
}
fn dynamic(line: u32, text: &[u8]) -> IdfError {
    crate::source_sites::error("common", line, Some(text))
}
use kicad_math::reference_libm::{cos, sin};
use kicad_math::sse2;

/// `MIN_ANG`: differences in angle smaller than this (degrees) are considered equal.
pub const MIN_ANG: f64 = 0.01;

/// The default `aRadius` (mm) of `IDF_POINT::Matches`.
pub const POINT_MATCH_RADIUS: f64 = 1e-5;

/// The default `aRadius` (mm) of `IDF_SEGMENT::MatchesStart` and `MatchesEnd`.
pub const SEGMENT_MATCH_RADIUS: f64 = 1e-3;

/// `struct IDF_ERROR : std::exception`.
///
/// Its constructor, destructor and `what()` are out of line. The destructor's body is empty;
/// Rust's drop glue releases `message`.
#[derive(Debug, PartialEq, Eq)]
pub struct IdfErrorException {
    /// `message`.
    pub message: Vec<u8>,
}

impl IdfErrorException {
    /// Nullable C strings retain the source constructor's two diagnostic branches.
    pub fn nullable(
        file: Option<&[u8]>,
        method: Option<&[u8]>,
        line: i32,
        text: &[u8],
    ) -> Result<Self, IdfError> {
        let mut message = b"* ".to_vec();
        message.extend_from_slice(
            file.map(crate::stream::c_str)
                .unwrap_or(b"[BUG: No Source File]"),
        );
        message.extend_from_slice(format!(":{line}:").as_bytes());
        if let Some(method) = method {
            message.extend_from_slice(crate::stream::c_str(method));
            message.extend_from_slice(b"(): ");
        } else {
            message.extend_from_slice(b"[BUG: No Source Method]:\n* ");
        }
        message.extend_from_slice(text);
        Ok(Self { message })
    }

    /// `IDF_ERROR( const char* aSourceFile, const char* aSourceMethod, int aSourceLine,
    /// const std::string& aMessage ) noexcept`.
    pub fn new(
        source_file: &[u8],
        source_method: &[u8],
        source_line: i32,
        message: &[u8],
    ) -> Result<Self, IdfError> {
        Self::nullable(Some(source_file), Some(source_method), source_line, message)
    }

    /// `virtual const char* what() const noexcept override`.
    pub fn what(&self) -> Result<&[u8], IdfError> {
        Ok(crate::stream::c_str(&self.message))
    }
}

/// `IDF_NOTE`: an entry in the NOTE section of an IDF file.
#[derive(Debug, PartialEq)]
pub struct IdfNote {
    text: Vec<u8>,
    xpos: f64,
    ypos: f64,
    height: f64,
    length: f64,
}

impl IdfNote {
    /// `IDF_NOTE()`.
    pub fn new() -> Result<Self, IdfError> {
        Ok(Self {
            text: Vec::new(),
            xpos: 0.0,
            ypos: 0.0,
            height: 0.0,
            length: 0.0,
        })
    }

    /// An explicit header fixture taking every member (`text`,
    /// `xpos`, `ypos`, `height`, `length`). Not a constructor port.
    pub fn from_members(text: Vec<u8>, xpos: f64, ypos: f64, height: f64, length: f64) -> Self {
        Self {
            text,
            xpos,
            ypos,
            height,
            length,
        }
    }

    /// `void SetText( const std::string& aText )`.
    pub fn set_text(&mut self, text: &[u8]) -> Result<(), IdfError> {
        self.text = text.to_vec();
        Ok(())
    }

    /// `void SetPosition( double aXpos, double aYpos )`.
    pub fn set_position(&mut self, xpos: f64, ypos: f64) -> Result<(), IdfError> {
        self.xpos = xpos;
        self.ypos = ypos;
        Ok(())
    }

    /// `void SetSize( double aHeight, double aLength )`.
    pub fn set_size(&mut self, height: f64, length: f64) -> Result<(), IdfError> {
        self.height = height;
        self.length = length;
        Ok(())
    }

    /// `const std::string& GetText()`.
    pub fn get_text(&mut self) -> Result<&[u8], IdfError> {
        Ok(&self.text)
    }

    /// `void GetPosition( double& aXpos, double& aYpos )`, returned as `(x, y)`.
    pub fn get_position(&mut self) -> Result<(f64, f64), IdfError> {
        Ok((self.xpos, self.ypos))
    }

    /// `void GetSize( double& aHeight, double& aLength )`, returned as `(height, length)`.
    pub fn get_size(&mut self) -> Result<(f64, f64), IdfError> {
        Ok((self.height, self.length))
    }

    /// `bool readNote( std::istream& aBoardFile, IDF3::FILE_STATE& aBoardState,
    /// IDF3::IDF_UNIT aBoardUnit )` (private; IDF3_BOARD is a friend).
    pub fn read_note<S: crate::stream::Input + ?Sized>(
        &mut self,
        stream: &mut S,
        state: &mut FileState,
        unit: IdfUnit,
    ) -> Result<bool, IdfError> {
        let mut line = Vec::new();
        let mut comment = false;
        let mut pos = 0;
        while !fetch_idf_line(stream, &mut line, &mut comment, &mut pos)? && stream.good() {}
        let mut read = || -> Result<bool, IdfError> {
            if (!stream.good() && !stream.eof()) || line.is_empty() {
                return Err(site(101));
            }
            if comment {
                return Err(site(107));
            }
            let mut idx = 0;
            let mut quoted = false;
            let mut token = Vec::new();
            get_idf_string(&line, &mut token, &mut quoted, &mut idx)?;
            if quoted {
                return Err(site(118));
            }
            if compare_token(b".END_NOTES", &token)? {
                return Ok(false);
            }
            if !extract_double(&token, &mut self.xpos) {
                return Err(site(135));
            }
            for (target, missing, quotes, numeric) in [
                (&mut self.ypos, 144, 153, 167),
                (&mut self.height, 176, 185, 199),
                (&mut self.length, 208, 217, 231),
            ] {
                if !get_idf_string(&line, &mut token, &mut quoted, &mut idx)? {
                    return Err(site(missing));
                }
                if quoted {
                    return Err(site(quotes));
                }
                if !extract_double(&token, target) {
                    return Err(site(numeric));
                }
            }
            if !get_idf_string(&line, &mut token, &mut quoted, &mut idx)? {
                return Err(site(240));
            }
            self.text = token;
            if unit == IdfUnit::UNIT_THOU {
                self.xpos *= IDF_THOU_TO_MM;
                self.ypos *= IDF_THOU_TO_MM;
                self.height *= IDF_THOU_TO_MM;
                self.length *= IDF_THOU_TO_MM;
            }
            Ok(true)
        };
        let result = read();
        if matches!(result, Err(IdfError::Source { .. })) {
            *state = FileState::FILE_INVALID;
        }
        result
    }

    /// `bool writeNote( std::ostream& aBoardFile, IDF3::IDF_UNIT aBoardUnit )` (private).
    pub fn write_note<S: crate::stream::Output + ?Sized>(
        &mut self,
        stream: &mut S,
        unit: IdfUnit,
    ) -> Result<bool, IdfError> {
        let thou = unit == IdfUnit::UNIT_THOU;
        stream.fixed(if thou { 1 } else { 5 });
        for value in [self.xpos, self.ypos, self.height, self.length] {
            stream.number(if thou {
                sse2::div(value, IDF_THOU_TO_MM)
            } else {
                value
            })?;
            stream.bytes(b" ")?;
        }
        stream.bytes(b"\"")?;
        stream.bytes(&self.text)?;
        stream.bytes(b"\"\n")?;
        Ok(!stream.bad())
    }
}

/// `IDF_DRILL_DATA`: a drilled hole.
#[derive(Debug, PartialEq)]
pub struct IdfDrillData {
    dia: f64,
    x: f64,
    y: f64,
    plating: KeyPlating,
    kref: KeyRefdes,
    khole: KeyHoletype,
    refdes: Vec<u8>,
    holetype: Vec<u8>,
    owner: KeyOwner,
}

/// Non-mutating observation of a drilled-hole object's private source members.
#[derive(Debug)]
pub struct IdfDrillMembers<'a> {
    pub dia: f64,
    pub x: f64,
    pub y: f64,
    pub plating: KeyPlating,
    pub kref: KeyRefdes,
    pub khole: KeyHoletype,
    pub refdes: &'a [u8],
    pub holetype: &'a [u8],
    pub owner: KeyOwner,
}

impl IdfDrillData {
    /// Read-only declaration-order members without the lazy getter mutations.
    pub fn members(&self) -> IdfDrillMembers<'_> {
        IdfDrillMembers {
            dia: self.dia,
            x: self.x,
            y: self.y,
            plating: self.plating,
            kref: self.kref,
            khole: self.khole,
            refdes: &self.refdes,
            holetype: &self.holetype,
            owner: self.owner,
        }
    }

    /// `IDF_DRILL_DATA()`.
    pub fn new() -> Result<Self, IdfError> {
        Ok(Self {
            dia: 0.0,
            x: 0.0,
            y: 0.0,
            plating: KeyPlating::NPTH,
            kref: KeyRefdes::NOREFDES,
            khole: KeyHoletype::MTG,
            refdes: Vec::new(),
            holetype: Vec::new(),
            owner: KeyOwner::UNOWNED,
        })
    }

    /// `IDF_DRILL_DATA( double aDrillDia, double aPosX, double aPosY, IDF3::KEY_PLATING
    /// aPlating, const std::string& aRefDes, const std::string& aHoleType, IDF3::KEY_OWNER
    /// aOwner )`.
    pub fn with_values(
        drill_dia: f64,
        pos_x: f64,
        pos_y: f64,
        plating: KeyPlating,
        ref_des: &[u8],
        hole_type: &[u8],
        owner: KeyOwner,
    ) -> Result<Self, IdfError> {
        let mut result = Self::new()?;
        result.dia = if drill_dia < 0.3 { 0.3 } else { drill_dia };
        result.x = pos_x;
        result.y = pos_y;
        result.plating = plating;
        result.kref = match ref_des {
            b"BOARD" => KeyRefdes::BOARD,
            b"" | b"NOREFDES" => KeyRefdes::NOREFDES,
            b"PANEL" => KeyRefdes::PANEL,
            _ => {
                result.refdes = ref_des.to_vec();
                KeyRefdes::REFDES
            }
        };
        result.khole = match hole_type {
            b"PIN" => KeyHoletype::PIN,
            b"VIA" => KeyHoletype::VIA,
            b"" | b"MTG" => KeyHoletype::MTG,
            b"TOOL" => KeyHoletype::TOOL,
            _ => {
                result.holetype = hole_type.to_vec();
                KeyHoletype::OTHER
            }
        };
        result.owner = owner;
        Ok(result)
    }

    /// An explicit header fixture taking every member in declaration
    /// order (`dia`, `x`, `y`, `plating`, `kref`, `khole`, `refdes`, `holetype`, `owner`). Independent of constructor parity.
    #[allow(clippy::too_many_arguments)]
    pub fn from_members(
        dia: f64,
        x: f64,
        y: f64,
        plating: KeyPlating,
        kref: KeyRefdes,
        khole: KeyHoletype,
        refdes: Vec<u8>,
        holetype: Vec<u8>,
        owner: KeyOwner,
    ) -> Self {
        Self {
            dia,
            x,
            y,
            plating,
            kref,
            khole,
            refdes,
            holetype,
            owner,
        }
    }

    /// `bool Matches( double aDrillDia, double aPosX, double aPosY ) const`.
    pub fn matches(&self, drill_dia: f64, pos_x: f64, pos_y: f64) -> Result<bool, IdfError> {
        let ddia = drill_dia - self.dia;
        Ok(ddia > -0.00001
            && ddia < 0.00001
            && IdfPoint::with_xy(self.x, self.y)
                .matches(&IdfPoint::with_xy(pos_x, pos_y), 0.00001)?)
    }

    /// `double GetDrillDia() const`.
    pub fn get_drill_dia(&self) -> Result<f64, IdfError> {
        Ok(self.dia)
    }

    /// `double GetDrillXPos() const`.
    pub fn get_drill_x_pos(&self) -> Result<f64, IdfError> {
        Ok(self.x)
    }

    /// `double GetDrillYPos() const`.
    pub fn get_drill_y_pos(&self) -> Result<f64, IdfError> {
        Ok(self.y)
    }

    /// `IDF3::KEY_PLATING GetDrillPlating()`.
    pub fn get_drill_plating(&mut self) -> Result<KeyPlating, IdfError> {
        Ok(self.plating)
    }

    /// `const std::string& GetDrillRefDes()`.
    pub fn get_drill_ref_des(&mut self) -> Result<&[u8], IdfError> {
        match self.kref {
            KeyRefdes::BOARD => self.refdes = b"BOARD".to_vec(),
            KeyRefdes::PANEL => self.refdes = b"PANEL".to_vec(),
            KeyRefdes::REFDES => {}
            _ => self.refdes = b"NOREFDES".to_vec(),
        }
        Ok(&self.refdes)
    }

    /// `const std::string& GetDrillHoleType()`.
    pub fn get_drill_hole_type(&mut self) -> Result<&[u8], IdfError> {
        match self.khole {
            KeyHoletype::PIN => self.holetype = b"PIN".to_vec(),
            KeyHoletype::VIA => self.holetype = b"VIA".to_vec(),
            KeyHoletype::TOOL => self.holetype = b"TOOL".to_vec(),
            KeyHoletype::OTHER => {}
            _ => self.holetype = b"MTG".to_vec(),
        }
        Ok(&self.holetype)
    }

    /// `IDF3::KEY_OWNER GetDrillOwner() const { return owner; }` (inline, ported).
    pub fn get_drill_owner(&self) -> KeyOwner {
        self.owner
    }

    /// `bool read( std::istream& aBoardFile, IDF3::IDF_UNIT aBoardUnit, IDF3::FILE_STATE
    /// aBoardState, IDF3::IDF_VERSION aIdfVersion )` (private; IDF3_BOARD and IDF3_COMPONENT
    /// are friends).
    pub fn read<S: crate::stream::Input + ?Sized>(
        &mut self,
        stream: &mut S,
        unit: IdfUnit,
        _state: FileState,
        version: IdfVersion,
    ) -> Result<bool, IdfError> {
        let mut line = Vec::new();
        let mut comment = false;
        let mut pos = 0;
        while !fetch_idf_line(stream, &mut line, &mut comment, &mut pos)? && stream.good() {}
        if (!stream.good() && !stream.eof()) || line.is_empty() {
            return Err(site(421));
        }
        if comment {
            return Err(site(427));
        }
        let mut idx = 0;
        let mut quoted = false;
        let mut token = Vec::new();
        get_idf_string(&line, &mut token, &mut quoted, &mut idx)?;
        if quoted {
            return Err(site(438));
        }
        if compare_token(b".END_DRILLED_HOLES", &token)? {
            return Ok(false);
        }
        if !extract_double(&token, &mut self.dia) {
            return Err(site(453));
        }
        if (unit == IdfUnit::UNIT_MM && self.dia < IDF_MIN_DIA_MM)
            || (unit == IdfUnit::UNIT_THOU && self.dia < IDF_MIN_DIA_THOU)
            || (unit == IdfUnit::UNIT_TNM && self.dia < f64::from(IDF_MIN_DIA_TNM))
        {
            return Err(dynamic(
                466,
                &[
                    b"invalid IDF file\n* Invalid drill diameter (too small): '".as_slice(),
                    &token,
                    b"'",
                ]
                .concat(),
            ));
        }
        for (target, missing, quotes, numeric) in
            [(&mut self.x, 471, 478, 491), (&mut self.y, 499, 506, 519)]
        {
            if !get_idf_string(&line, &mut token, &mut quoted, &mut idx)? {
                return Err(site(missing));
            }
            if quoted {
                return Err(site(quotes));
            }
            if !extract_double(&token, target) {
                return Err(site(numeric));
            }
        }
        let v3 = version.0 > IdfVersion::IDF_V2.0;
        if v3 {
            if !get_idf_string(&line, &mut token, &mut quoted, &mut idx)? {
                return Err(site(529));
            }
            if compare_token(b"PTH", &token)? {
                self.plating = KeyPlating::PTH;
            } else if compare_token(b"NPTH", &token)? {
                self.plating = KeyPlating::NPTH;
            } else {
                return Err(dynamic(548,&[b"invalid IDFv3 file\n* Violation of specification: invalid PLATING type ('".as_slice(),&token,b"')"].concat()));
            }
        } else {
            self.plating = KeyPlating::PTH;
        }
        if !get_idf_string(&line, &mut token, &mut quoted, &mut idx)? {
            return Err(site(if v3 { 560 } else { 566 }));
        }
        let tok1 = token.clone();
        if !get_idf_string(&line, &mut token, &mut quoted, &mut idx)? {
            return Err(site(if v3 { 579 } else { 586 }));
        }
        let tok2 = token.clone();
        if v3 {
            token = tok1.clone();
        }
        if compare_token(b"BOARD", &token)? {
            self.kref = KeyRefdes::BOARD;
        } else if compare_token(b"NOREFDES", &token)? {
            self.kref = KeyRefdes::NOREFDES;
        } else if compare_token(b"PANEL", &token)? {
            self.kref = KeyRefdes::PANEL;
        } else {
            self.kref = KeyRefdes::REFDES;
            self.refdes = token.clone();
        }
        token = if v3 { tok2 } else { tok1 };
        if compare_token(b"PIN", &token)? {
            self.khole = KeyHoletype::PIN;
        } else if compare_token(b"VIA", &token)? {
            self.khole = KeyHoletype::VIA;
        } else if compare_token(b"MTG", &token)? {
            self.khole = KeyHoletype::MTG;
        } else if compare_token(b"TOOL", &token)? {
            self.khole = KeyHoletype::TOOL;
        } else {
            self.khole = KeyHoletype::OTHER;
            self.holetype = token.clone();
        }
        if v3 {
            if !get_idf_string(&line, &mut token, &mut quoted, &mut idx)? {
                return Err(site(646));
            }
            if !parse_owner(&token, &mut self.owner)? {
                return Err(dynamic(658,&[b"invalid IDFv3 file\n* Violation of specification: invalid OWNER for drilled hole ('".as_slice(),&token,b"')"].concat()));
            }
        } else {
            self.owner = KeyOwner::UNOWNED;
        }
        if unit == IdfUnit::UNIT_THOU {
            self.dia *= IDF_THOU_TO_MM;
            self.x *= IDF_THOU_TO_MM;
            self.y *= IDF_THOU_TO_MM;
        } else if version == IdfVersion::IDF_V2 && unit == IdfUnit::UNIT_TNM {
            self.dia *= IDF_TNM_TO_MM;
            self.x *= IDF_TNM_TO_MM;
            self.y *= IDF_TNM_TO_MM;
        } else if unit != IdfUnit::UNIT_MM {
            return Err(dynamic(
                683,
                format!("\n* BUG: invalid UNIT type: {}", unit.0).as_bytes(),
            ));
        }
        Ok(true)
    }

    /// `void write( std::ostream& aBoardFile, IDF3::IDF_UNIT aBoardUnit )` (private).
    pub fn write<S: crate::stream::Output + ?Sized>(
        &mut self,
        stream: &mut S,
        unit: IdfUnit,
    ) -> Result<(), IdfError> {
        let hole = match self.khole {
            KeyHoletype::PIN => b"PIN".to_vec(),
            KeyHoletype::VIA => b"VIA".to_vec(),
            KeyHoletype::TOOL => b"TOOL".to_vec(),
            KeyHoletype::OTHER => [b"\"", self.holetype.as_slice(), b"\""].concat(),
            _ => b"MTG".to_vec(),
        };
        let reference = match self.kref {
            KeyRefdes::BOARD => b"BOARD".to_vec(),
            KeyRefdes::PANEL => b"PANEL".to_vec(),
            KeyRefdes::REFDES => [b"\"", self.refdes.as_slice(), b"\""].concat(),
            _ => b"NOREFDES".to_vec(),
        };
        let plating = if self.plating == KeyPlating::PTH {
            b"PTH".as_slice()
        } else {
            b"NPTH"
        };
        let owner = match self.owner {
            KeyOwner::MCAD => b"MCAD".as_slice(),
            KeyOwner::ECAD => b"ECAD",
            _ => b"UNOWNED",
        };
        let mm = unit == IdfUnit::UNIT_MM;
        stream.fixed(if mm { 3 } else { 1 });
        stream.number(if mm {
            self.dia
        } else {
            sse2::div(self.dia, IDF_THOU_TO_MM)
        })?;
        stream.bytes(b" ")?;
        stream.fixed(if mm { 5 } else { 1 });
        for value in [self.x, self.y] {
            stream.number(if mm {
                value
            } else {
                sse2::div(value, IDF_THOU_TO_MM)
            })?;
            stream.bytes(b" ")?;
        }
        for text in [
            plating,
            crate::stream::c_str(&reference),
            crate::stream::c_str(&hole),
        ] {
            stream.bytes(text)?;
            stream.bytes(b" ")?;
        }
        stream.bytes(owner)?;
        stream.bytes(b"\n")?;
        Ok(())
    }
}

/// `IDF_POINT`: a point as used by the IDF classes (mm).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IdfPoint {
    /// `x`: the X coordinate.
    pub x: f64,
    /// `y`: the Y coordinate.
    pub y: f64,
}

impl IdfPoint {
    /// `IDF_POINT()`: `x = 0.0; y = 0.0;` (inline, ported).
    pub fn new() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    /// `IDF_POINT( double aX, double aY )`: `x = aX; y = aY;` (inline, ported). The assignments
    /// copy each double's bits, NaN payloads included.
    pub fn with_xy(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// `bool Matches( const IDF_POINT& aPoint, double aRadius = 1e-5 ) const`; the default is
    /// [`POINT_MATCH_RADIUS`].
    pub fn matches(&self, point: &IdfPoint, radius: f64) -> Result<bool, IdfError> {
        let dx = self.x - point.x;
        let dy = self.y - point.y;
        let d2 = dx * dx + dy * dy;
        Ok(d2 <= radius * radius)
    }

    /// `double CalcDistance( const IDF_POINT& aPoint ) const`.
    pub fn calc_distance(&self, point: &IdfPoint) -> Result<f64, IdfError> {
        let dx = sse2::sub(point.x, self.x);
        let dy = sse2::sub(point.y, self.y);
        Ok(crate::stream::sqrt(sse2::add(
            sse2::mul(dx, dx),
            sse2::mul(dy, dy),
        )))
    }
}

impl Default for IdfPoint {
    /// `IDF_POINT()`.
    fn default() -> Self {
        Self::new()
    }
}

/// `IDF_SEGMENT`: an arc, line segment or circle of an IDFv3 outline.
///
/// Every member is public in C++, so a value may be built from its fields; the constructors
/// themselves are out of line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IdfSegment {
    /// `startPoint`: the starting point (mm).
    pub start_point: IdfPoint,
    /// `endPoint`: the end point (mm).
    pub end_point: IdfPoint,
    /// `center`: the centre of an arc or circle; internally calculated.
    pub center: IdfPoint,
    /// `angle`: the included angle (degrees) as per IDFv3.
    pub angle: f64,
    /// `offsetAngle`: the angle between the centre and the start of an arc; internally
    /// calculated.
    pub offset_angle: f64,
    /// `radius`: the radius of an arc or circle; internally calculated.
    pub radius: f64,
}

impl IdfSegment {
    /// `IDF_SEGMENT()`.
    pub fn new() -> Result<Self, IdfError> {
        Ok(Self {
            start_point: IdfPoint::new(),
            end_point: IdfPoint::new(),
            center: IdfPoint::new(),
            angle: 0.0,
            offset_angle: 0.0,
            radius: 0.0,
        })
    }

    /// `IDF_SEGMENT( const IDF_POINT& aStartPoint, const IDF_POINT& aEndPoint )`.
    pub fn line(start_point: &IdfPoint, end_point: &IdfPoint) -> Result<Self, IdfError> {
        let mut s = Self::new()?;
        s.start_point = *start_point;
        s.end_point = *end_point;
        Ok(s)
    }

    /// `IDF_SEGMENT( const IDF_POINT& aStartPoint, const IDF_POINT& aEndPoint, double aAngle,
    /// bool aFromKicad )`.
    pub fn arc(
        start_point: &IdfPoint,
        end_point: &IdfPoint,
        angle: f64,
        from_kicad: bool,
    ) -> Result<Self, IdfError> {
        let mut s = Self::new()?;
        let diff = angle.abs() - 360.0;
        if (diff < MIN_ANG && diff > -MIN_ANG)
            || (angle < MIN_ANG && angle > -MIN_ANG)
            || !from_kicad
        {
            s.start_point = *start_point;
            s.end_point = *end_point;
            if diff < MIN_ANG && diff > -MIN_ANG {
                s.angle = 360.0;
                s.center = *start_point;
                s.offset_angle = 0.0;
                s.radius = start_point.calc_distance(end_point)?;
            } else if angle > MIN_ANG || angle < -MIN_ANG {
                s.angle = angle;
                s.calc_center_and_radius()?;
            }
            return Ok(s);
        }
        s.angle = angle;
        s.center = *start_point;
        s.offset_angle = crate::idf3::calc_angle_deg(start_point, end_point)?;
        s.radius = start_point.calc_distance(end_point)?;
        s.start_point = *end_point;
        let ang = sse2::mul(
            sse2::div(sse2::add(angle, s.offset_angle), 180.0),
            core::f64::consts::PI,
        );
        s.end_point.x = sse2::add(sse2::mul(cos(ang), s.radius), s.center.x);
        s.end_point.y = sse2::add(sse2::mul(s.radius, sin(ang)), s.center.y);
        Ok(s)
    }

    /// `bool MatchesStart( const IDF_POINT& aPoint, double aRadius = 1e-3 )`; the default is
    /// [`SEGMENT_MATCH_RADIUS`].
    pub fn matches_start(&mut self, point: &IdfPoint, radius: f64) -> Result<bool, IdfError> {
        self.start_point.matches(point, radius)
    }

    /// `bool MatchesEnd( const IDF_POINT& aPoint, double aRadius = 1e-3 )`; the default is
    /// [`SEGMENT_MATCH_RADIUS`].
    pub fn matches_end(&mut self, point: &IdfPoint, radius: f64) -> Result<bool, IdfError> {
        self.end_point.matches(point, radius)
    }

    /// `bool IsCircle()`.
    pub fn is_circle(&mut self) -> Result<bool, IdfError> {
        let diff = self.angle.abs() - 360.0;
        Ok(diff < MIN_ANG && diff > -MIN_ANG)
    }

    /// `double GetMinX()`.
    pub fn get_min_x(&mut self) -> Result<f64, IdfError> {
        let min = if self.end_point.x < self.start_point.x {
            self.end_point.x
        } else {
            self.start_point.x
        };
        if self.angle == 0.0 {
            return Ok(min);
        }
        if self.is_circle()? {
            return Ok(sse2::sub(self.center.x, self.radius));
        }
        if self.angle > 0.0 {
            return Ok(if self.offset_angle + self.angle >= 180.0 {
                sse2::sub(self.center.x, self.radius)
            } else {
                min
            });
        }
        Ok(if self.offset_angle + self.angle <= -180.0 {
            sse2::sub(self.center.x, self.radius)
        } else {
            min
        })
    }

    /// `void SwapEnds()`.
    pub fn swap_ends(&mut self) -> Result<(), IdfError> {
        if self.is_circle()? {
            self.angle = -self.angle;
            return Ok(());
        }
        core::mem::swap(&mut self.start_point, &mut self.end_point);
        if self.angle < MIN_ANG && self.angle > -MIN_ANG {
            return Ok(());
        }
        self.angle = -self.angle;
        self.offset_angle = crate::idf3::calc_angle_deg(&self.center, &self.start_point)?;
        Ok(())
    }

    /// `void CalcCenterAndRadius()` (private).
    pub fn calc_center_and_radius(&mut self) -> Result<(), IdfError> {
        let mut off_ang = crate::idf3::calc_angle_rad(&self.start_point, &self.end_point)?;
        let d = self.start_point.calc_distance(&self.end_point)? / 2.0;
        let xm = (self.start_point.x + self.end_point.x) * 0.5;
        let ym = (self.start_point.y + self.end_point.y) * 0.5;
        self.radius = d / sin(self.angle * core::f64::consts::PI / 360.0);
        if self.radius < 0.0 {
            self.radius = -self.radius;
        }
        let mut dh2 = self.radius * self.radius - d * d;
        if dh2 < 0.0 {
            dh2 = 0.0;
        }
        let h = crate::stream::sqrt(dh2);
        if self.angle > 0.0 {
            off_ang += core::f64::consts::FRAC_PI_2;
        } else {
            off_ang -= core::f64::consts::FRAC_PI_2;
        }
        if self.angle < -180.0 {
            off_ang += core::f64::consts::PI;
        } else if self.angle > 180.0 {
            off_ang -= core::f64::consts::PI;
        }
        self.center.x = h * cos(off_ang) + xm;
        self.center.y = h * sin(off_ang) + ym;
        self.offset_angle = crate::idf3::calc_angle_deg(&self.center, &self.start_point)?;
        Ok(())
    }
}

/// `IDF_OUTLINE`: a sequence of segments and the winding accumulator.
///
/// `std::list<IDF_SEGMENT*> outline` owns its segments (the destructor and `Clear` delete
/// them); it is a `Vec<Option<Box<IdfSegment>>>` here. The implicit C++ copy constructor would copy
/// the owning pointers and delete each twice, so no `Clone` is provided.
#[derive(Debug)]
pub struct IdfOutline {
    dir: f64,
    outline: Vec<Option<Box<IdfSegment>>>,
}

impl IdfOutline {
    /// Transfers the segment only on success; a refused C++ push leaves ownership with its caller.
    pub fn push_slot(&mut self, slot: &mut Option<Box<IdfSegment>>) -> Result<bool, IdfError> {
        let item = slot.as_deref_mut().ok_or(IdfError::Undefined {
            operation: "null outline segment",
        })?;
        if let Some(back) = self.outline.last_mut() {
            if item.is_circle()? {
                return Ok(false);
            }
            let back = back.as_deref_mut().ok_or(IdfError::Undefined {
                operation: "null outline segment",
            })?;
            if back.is_circle()? || !item.matches_start(&back.end_point, SEGMENT_MATCH_RADIUS)? {
                return Ok(false);
            }
        }
        let s = *item;
        self.outline.push(slot.take());
        let ang = s.angle;
        let mut oang = s.offset_angle;
        let radius = s.radius;
        // Instruction operand order matters for NaN payloads. These explicit primitives
        // follow the GCC13 source object: line y sum starts with start.y; the new term
        // precedes the old accumulator. Arc midpoint products precede their centers.
        if ang < -MIN_ANG || ang > MIN_ANG {
            oang = sse2::div(
                sse2::mul(sse2::add(sse2::mul(ang, 0.5), oang), core::f64::consts::PI),
                180.0,
            );
            let midx = sse2::add(sse2::mul(cos(oang), radius), s.center.x);
            let midy = sse2::add(sse2::mul(radius, sin(oang)), s.center.y);
            let first = sse2::mul(
                sse2::sub(s.end_point.x, midx),
                sse2::add(s.end_point.y, midy),
            );
            let second = sse2::mul(
                sse2::sub(midx, s.start_point.x),
                sse2::add(midy, s.start_point.y),
            );
            self.dir = sse2::add(sse2::add(first, self.dir), second);
        } else {
            let term = sse2::mul(
                sse2::sub(s.end_point.x, s.start_point.x),
                sse2::add(s.start_point.y, s.end_point.y),
            );
            self.dir = sse2::add(term, self.dir);
        }
        Ok(true)
    }

    /// `IDF_OUTLINE() { dir = 0.0; }` (inline, ported); the list starts empty.
    pub fn new() -> Self {
        Self {
            dir: 0.0,
            outline: Vec::new(),
        }
    }

    /// A fixture setting the private members `dir` and `outline` of a constructed outline,
    /// as the oracle adapter does through member access. Not a C++ member and not a port of
    /// `push`, which also checks continuity and accumulates `dir`.
    pub fn from_members(dir: f64, outline: Vec<Option<Box<IdfSegment>>>) -> Self {
        Self { dir, outline }
    }

    /// The private winding accumulator `dir`, read as the oracle adapter reads it. Not a C++
    /// member.
    pub fn dir(&self) -> f64 {
        self.dir
    }

    /// `bool IsCCW()`.
    pub fn is_ccw(&mut self) -> Result<bool, IdfError> {
        let n = self.outline.len();
        if n == 0 {
            return Ok(false);
        }
        let front = self
            .outline
            .first()
            .and_then(Option::as_deref)
            .ok_or(IdfError::Undefined {
                operation: "null outline segment",
            })?;
        if n == 1 {
            let mut s = *front;
            return s.is_circle();
        }
        let back = self
            .outline
            .last()
            .and_then(Option::as_deref)
            .ok_or(IdfError::Undefined {
                operation: "null outline segment",
            })?;
        if n == 2 {
            let a1 = front.angle;
            let a2 = back.angle;
            if (a1 < -MIN_ANG || a1 > MIN_ANG) && (a2 < -MIN_ANG || a2 > MIN_ANG) {
                return Ok(if (a1 * front.radius).abs() >= (a2 * back.radius).abs() {
                    a1 >= 0.0 || a1.is_nan()
                } else {
                    a2 >= 0.0 || a2.is_nan()
                });
            }
            if a1 < -MIN_ANG {
                return Ok(false);
            }
            if a1 > MIN_ANG {
                return Ok(true);
            }
            if a2 < -MIN_ANG {
                return Ok(false);
            }
            if a2 > MIN_ANG {
                return Ok(true);
            }
            return Ok(false);
        }
        let winding = self.dir
            + (front.start_point.x - back.end_point.x) * (front.start_point.y + back.end_point.y);
        Ok(winding.partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater))
    }

    /// `bool IsCircle()`.
    pub fn is_circle(&mut self) -> Result<bool, IdfError> {
        self.front()?
            .as_deref_mut()
            .ok_or(IdfError::Undefined {
                operation: "null outline segment",
            })?
            .is_circle()
    }

    /// `void Clear()` (inline, ported): `dir = 0.0`, then delete the front segment and pop it
    /// until the list is empty.
    pub fn clear(&mut self) {
        self.dir = 0.0;

        // while( !outline.empty() ) { delete outline.front(); outline.pop_front(); }: the drain
        // yields the segments front to back and each is dropped before the next.
        for segment in self.outline.drain(..) {
            drop(segment);
        }
    }

    /// `size_t size()` (inline, ported).
    pub fn size(&self) -> usize {
        self.outline.len()
    }

    /// `bool empty()` (inline, ported).
    pub fn empty(&self) -> bool {
        self.outline.is_empty()
    }

    /// `IDF_SEGMENT*& front()` (inline, ported): the first element, which the caller may
    /// replace. `std::list::front` of an empty list is undefined.
    pub fn front(&mut self) -> Result<&mut Option<Box<IdfSegment>>, IdfError> {
        self.outline.first_mut().ok_or(IdfError::Undefined {
            operation: "IDF_OUTLINE::front of an empty outline",
        })
    }

    /// `IDF_SEGMENT*& back()` (inline, ported): the last element, which the caller may
    /// replace. `std::list::back` of an empty list is undefined.
    pub fn back(&mut self) -> Result<&mut Option<Box<IdfSegment>>, IdfError> {
        self.outline.last_mut().ok_or(IdfError::Undefined {
            operation: "IDF_OUTLINE::back of an empty outline",
        })
    }

    /// `std::list<IDF_SEGMENT*>::iterator begin()` (inline, ported): the elements from
    /// `begin()` up to `end()`, in order, each of which the caller may replace or modify.
    pub fn begin(&mut self) -> core::slice::IterMut<'_, Option<Box<IdfSegment>>> {
        self.outline.iter_mut()
    }

    /// `std::list<IDF_SEGMENT*>::iterator end()` (inline, ported): the past-the-end position,
    /// an empty range at the tail.
    pub fn end(&mut self) -> core::slice::IterMut<'_, Option<Box<IdfSegment>>> {
        let len = self.outline.len();
        self.outline.get_mut(len..).unwrap_or_default().iter_mut()
    }

    /// `bool push( IDF_SEGMENT* item )`.
    pub fn push(&mut self, item: &mut Option<Box<IdfSegment>>) -> Result<bool, IdfError> {
        self.push_slot(item)
    }
}

impl Default for IdfOutline {
    /// `IDF_OUTLINE()`.
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for IdfOutline {
    /// `~IDF_OUTLINE() { Clear(); }` (inline, ported).
    fn drop(&mut self) {
        self.clear();
    }
}
