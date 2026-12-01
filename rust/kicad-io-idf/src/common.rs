// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2013-2017  Cirilo Bernardo
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.

//! The classes of `idf_common.h`: `IDF_ERROR`, `IDF_NOTE`, `IDF_DRILL_DATA`, `IDF_POINT`,
//! `IDF_SEGMENT` and `IDF_OUTLINE`, and the `MIN_ANG` macro.
//!
//! Ported bodies (inline in the header): `IDF_POINT()`, `IDF_POINT( double, double )`,
//! `IDF_DRILL_DATA::GetDrillOwner`, and every inline member of `IDF_OUTLINE`. Every other member
//! is in `idf_common.cpp` ([`IDF_COMMON_UNIT`]) and returns [`IdfError::Unported`].

use crate::idf3::{FileState, IdfUnit, IdfVersion, KeyHoletype, KeyOwner, KeyPlating, KeyRefdes};
use crate::{unported, IdfError, IDF_COMMON_UNIT};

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
    /// `IDF_ERROR( const char* aSourceFile, const char* aSourceMethod, int aSourceLine,
    /// const std::string& aMessage ) noexcept`.
    pub fn new(
        _source_file: &[u8],
        _source_method: &[u8],
        _source_line: i32,
        _message: &[u8],
    ) -> Result<Self, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_ERROR::IDF_ERROR
        unported("IDF_ERROR::IDF_ERROR", IDF_COMMON_UNIT)
    }

    /// `virtual const char* what() const noexcept override`.
    pub fn what(&self) -> Result<&[u8], IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_ERROR::what
        unported("IDF_ERROR::what", IDF_COMMON_UNIT)
    }
}

/// `IDF_NOTE`: an entry in the NOTE section of an IDF file.
#[derive(Debug, PartialEq)]
// The private members are read and written by the deferred out-of-line bodies.
#[allow(dead_code)]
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
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_NOTE::IDF_NOTE
        unported("IDF_NOTE::IDF_NOTE", IDF_COMMON_UNIT)
    }

    /// A fixture standing in for the deferred constructor, taking every member (`text`,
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
    pub fn set_text(&mut self, _text: &[u8]) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_NOTE::SetText
        unported("IDF_NOTE::SetText", IDF_COMMON_UNIT)
    }

    /// `void SetPosition( double aXpos, double aYpos )`.
    pub fn set_position(&mut self, _xpos: f64, _ypos: f64) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_NOTE::SetPosition
        unported("IDF_NOTE::SetPosition", IDF_COMMON_UNIT)
    }

    /// `void SetSize( double aHeight, double aLength )`.
    pub fn set_size(&mut self, _height: f64, _length: f64) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_NOTE::SetSize
        unported("IDF_NOTE::SetSize", IDF_COMMON_UNIT)
    }

    /// `const std::string& GetText()`.
    pub fn get_text(&mut self) -> Result<&[u8], IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_NOTE::GetText
        unported("IDF_NOTE::GetText", IDF_COMMON_UNIT)
    }

    /// `void GetPosition( double& aXpos, double& aYpos )`, returned as `(x, y)`.
    pub fn get_position(&mut self) -> Result<(f64, f64), IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_NOTE::GetPosition
        unported("IDF_NOTE::GetPosition", IDF_COMMON_UNIT)
    }

    /// `void GetSize( double& aHeight, double& aLength )`, returned as `(height, length)`.
    pub fn get_size(&mut self) -> Result<(f64, f64), IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_NOTE::GetSize
        unported("IDF_NOTE::GetSize", IDF_COMMON_UNIT)
    }

    /// `bool readNote( std::istream& aBoardFile, IDF3::FILE_STATE& aBoardState,
    /// IDF3::IDF_UNIT aBoardUnit )` (private; IDF3_BOARD is a friend).
    pub fn read_note<S: ?Sized>(
        &mut self,
        _board_file: &mut S,
        _board_state: &mut FileState,
        _board_unit: IdfUnit,
    ) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_NOTE::readNote
        unported("IDF_NOTE::readNote", IDF_COMMON_UNIT)
    }

    /// `bool writeNote( std::ostream& aBoardFile, IDF3::IDF_UNIT aBoardUnit )` (private).
    pub fn write_note<S: ?Sized>(
        &mut self,
        _board_file: &mut S,
        _board_unit: IdfUnit,
    ) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_NOTE::writeNote
        unported("IDF_NOTE::writeNote", IDF_COMMON_UNIT)
    }
}

/// `IDF_DRILL_DATA`: a drilled hole.
#[derive(Debug, PartialEq)]
// The private members are read and written by the deferred out-of-line bodies.
#[allow(dead_code)]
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

impl IdfDrillData {
    /// `IDF_DRILL_DATA()`.
    pub fn new() -> Result<Self, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_DRILL_DATA::IDF_DRILL_DATA
        unported("IDF_DRILL_DATA::IDF_DRILL_DATA", IDF_COMMON_UNIT)
    }

    /// `IDF_DRILL_DATA( double aDrillDia, double aPosX, double aPosY, IDF3::KEY_PLATING
    /// aPlating, const std::string& aRefDes, const std::string& aHoleType, IDF3::KEY_OWNER
    /// aOwner )`.
    pub fn with_values(
        _drill_dia: f64,
        _pos_x: f64,
        _pos_y: f64,
        _plating: KeyPlating,
        _ref_des: &[u8],
        _hole_type: &[u8],
        _owner: KeyOwner,
    ) -> Result<Self, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_DRILL_DATA::IDF_DRILL_DATA
        unported("IDF_DRILL_DATA::IDF_DRILL_DATA", IDF_COMMON_UNIT)
    }

    /// A fixture standing in for the deferred constructors, taking every member in declaration
    /// order (`dia`, `x`, `y`, `plating`, `kref`, `khole`, `refdes`, `holetype`, `owner`). Not a
    /// constructor port.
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
    pub fn matches(&self, _drill_dia: f64, _pos_x: f64, _pos_y: f64) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_DRILL_DATA::Matches
        unported("IDF_DRILL_DATA::Matches", IDF_COMMON_UNIT)
    }

    /// `double GetDrillDia() const`.
    pub fn get_drill_dia(&self) -> Result<f64, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_DRILL_DATA::GetDrillDia
        unported("IDF_DRILL_DATA::GetDrillDia", IDF_COMMON_UNIT)
    }

    /// `double GetDrillXPos() const`.
    pub fn get_drill_x_pos(&self) -> Result<f64, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_DRILL_DATA::GetDrillXPos
        unported("IDF_DRILL_DATA::GetDrillXPos", IDF_COMMON_UNIT)
    }

    /// `double GetDrillYPos() const`.
    pub fn get_drill_y_pos(&self) -> Result<f64, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_DRILL_DATA::GetDrillYPos
        unported("IDF_DRILL_DATA::GetDrillYPos", IDF_COMMON_UNIT)
    }

    /// `IDF3::KEY_PLATING GetDrillPlating()`.
    pub fn get_drill_plating(&mut self) -> Result<KeyPlating, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_DRILL_DATA::GetDrillPlating
        unported("IDF_DRILL_DATA::GetDrillPlating", IDF_COMMON_UNIT)
    }

    /// `const std::string& GetDrillRefDes()`.
    pub fn get_drill_ref_des(&mut self) -> Result<&[u8], IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_DRILL_DATA::GetDrillRefDes
        unported("IDF_DRILL_DATA::GetDrillRefDes", IDF_COMMON_UNIT)
    }

    /// `const std::string& GetDrillHoleType()`.
    pub fn get_drill_hole_type(&mut self) -> Result<&[u8], IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_DRILL_DATA::GetDrillHoleType
        unported("IDF_DRILL_DATA::GetDrillHoleType", IDF_COMMON_UNIT)
    }

    /// `IDF3::KEY_OWNER GetDrillOwner() const { return owner; }` (inline, ported).
    pub fn get_drill_owner(&self) -> KeyOwner {
        self.owner
    }

    /// `bool read( std::istream& aBoardFile, IDF3::IDF_UNIT aBoardUnit, IDF3::FILE_STATE
    /// aBoardState, IDF3::IDF_VERSION aIdfVersion )` (private; IDF3_BOARD and IDF3_COMPONENT
    /// are friends).
    pub fn read<S: ?Sized>(
        &mut self,
        _board_file: &mut S,
        _board_unit: IdfUnit,
        _board_state: FileState,
        _idf_version: IdfVersion,
    ) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_DRILL_DATA::read
        unported("IDF_DRILL_DATA::read", IDF_COMMON_UNIT)
    }

    /// `void write( std::ostream& aBoardFile, IDF3::IDF_UNIT aBoardUnit )` (private).
    pub fn write<S: ?Sized>(
        &mut self,
        _board_file: &mut S,
        _board_unit: IdfUnit,
    ) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_DRILL_DATA::write
        unported("IDF_DRILL_DATA::write", IDF_COMMON_UNIT)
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
    pub fn matches(&self, _point: &IdfPoint, _radius: f64) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_POINT::Matches
        unported("IDF_POINT::Matches", IDF_COMMON_UNIT)
    }

    /// `double CalcDistance( const IDF_POINT& aPoint ) const`.
    pub fn calc_distance(&self, _point: &IdfPoint) -> Result<f64, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_POINT::CalcDistance
        unported("IDF_POINT::CalcDistance", IDF_COMMON_UNIT)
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
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_SEGMENT::IDF_SEGMENT
        unported("IDF_SEGMENT::IDF_SEGMENT", IDF_COMMON_UNIT)
    }

    /// `IDF_SEGMENT( const IDF_POINT& aStartPoint, const IDF_POINT& aEndPoint )`.
    pub fn line(_start_point: &IdfPoint, _end_point: &IdfPoint) -> Result<Self, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_SEGMENT::IDF_SEGMENT
        unported("IDF_SEGMENT::IDF_SEGMENT", IDF_COMMON_UNIT)
    }

    /// `IDF_SEGMENT( const IDF_POINT& aStartPoint, const IDF_POINT& aEndPoint, double aAngle,
    /// bool aFromKicad )`.
    pub fn arc(
        _start_point: &IdfPoint,
        _end_point: &IdfPoint,
        _angle: f64,
        _from_kicad: bool,
    ) -> Result<Self, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_SEGMENT::IDF_SEGMENT
        unported("IDF_SEGMENT::IDF_SEGMENT", IDF_COMMON_UNIT)
    }

    /// `bool MatchesStart( const IDF_POINT& aPoint, double aRadius = 1e-3 )`; the default is
    /// [`SEGMENT_MATCH_RADIUS`].
    pub fn matches_start(&mut self, _point: &IdfPoint, _radius: f64) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_SEGMENT::MatchesStart
        unported("IDF_SEGMENT::MatchesStart", IDF_COMMON_UNIT)
    }

    /// `bool MatchesEnd( const IDF_POINT& aPoint, double aRadius = 1e-3 )`; the default is
    /// [`SEGMENT_MATCH_RADIUS`].
    pub fn matches_end(&mut self, _point: &IdfPoint, _radius: f64) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_SEGMENT::MatchesEnd
        unported("IDF_SEGMENT::MatchesEnd", IDF_COMMON_UNIT)
    }

    /// `bool IsCircle()`.
    pub fn is_circle(&mut self) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_SEGMENT::IsCircle
        unported("IDF_SEGMENT::IsCircle", IDF_COMMON_UNIT)
    }

    /// `double GetMinX()`.
    pub fn get_min_x(&mut self) -> Result<f64, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_SEGMENT::GetMinX
        unported("IDF_SEGMENT::GetMinX", IDF_COMMON_UNIT)
    }

    /// `void SwapEnds()`.
    pub fn swap_ends(&mut self) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_SEGMENT::SwapEnds
        unported("IDF_SEGMENT::SwapEnds", IDF_COMMON_UNIT)
    }

    /// `void CalcCenterAndRadius()` (private).
    pub fn calc_center_and_radius(&mut self) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_SEGMENT::CalcCenterAndRadius
        unported("IDF_SEGMENT::CalcCenterAndRadius", IDF_COMMON_UNIT)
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
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_OUTLINE::IsCCW
        unported("IDF_OUTLINE::IsCCW", IDF_COMMON_UNIT)
    }

    /// `bool IsCircle()`.
    pub fn is_circle(&mut self) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_OUTLINE::IsCircle
        unported("IDF_OUTLINE::IsCircle", IDF_COMMON_UNIT)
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
    #[allow(clippy::boxed_local)] // The future body transfers the owning C++ pointer.
    pub fn push(&mut self, _item: Box<IdfSegment>) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.thin.replacement.p001): IDF_OUTLINE::push
        unported("IDF_OUTLINE::push", IDF_COMMON_UNIT)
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
