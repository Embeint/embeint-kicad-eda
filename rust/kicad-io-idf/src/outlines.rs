// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2013-2017  Cirilo Bernardo
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.

//! The outline classes of `idf_outlines.h`: `BOARD_OUTLINE` and its subclasses
//! `OTHER_OUTLINE`, `ROUTE_OUTLINE`, `PLACE_OUTLINE`, `ROUTE_KO_OUTLINE`, `VIA_KO_OUTLINE`,
//! `PLACE_KO_OUTLINE`, `GROUP_OUTLINE` and `IDF3_COMP_OUTLINE`.
//!
//! The only inline body is `BOARD_OUTLINE::GetError`, ported. Every other member is in
//! `idf_outlines.cpp`: lines 1-2000 are [`IDF_OUTLINES_P001_UNIT`], lines 2001-3655
//! [`IDF_OUTLINES_P002_UNIT`]; each deferral names the unit holding its definition.
//!
//! A subclass holds its base as `base`; a virtual member a subclass overrides is a method of
//! the subclass, and the base's own body stays reachable through `base`. The destructor
//! `~BOARD_OUTLINE` (out of line, `clear()`) has no callable port: Rust's drop glue releases
//! the owned outlines (each [`IdfOutline`]'s drop is its ported `Clear`) and comments.
//!
//! The parent `IDF3_BOARD*` is the type parameter `P` (`idf_parser.h` belongs to
//! `common.io.idf.application.pure.p002`). An `IDF_OUTLINE*` passed to `DelOutline` to be
//! found by identity is a `*const IdfOutline`, compared and never dereferenced.

use std::collections::BTreeMap;

use crate::common::IdfOutline;
use crate::idf3::{CompType, IdfLayer, IdfUnit, IdfVersion, KeyOwner, OutlineType};
use crate::{unported, IdfError, IDF_OUTLINES_P001_UNIT, IDF_OUTLINES_P002_UNIT};

/// `BOARD_OUTLINE`: IDFv3 board outline data and the basis of the other outline classes.
#[derive(Debug)]
// The private members are read and written by the deferred out-of-line bodies.
#[allow(dead_code)]
pub struct BoardOutline<P> {
    errormsg: Vec<u8>,
    #[allow(clippy::vec_box)] // DelOutline compares stable pointer identities.
    outlines: Vec<Box<IdfOutline>>,
    owner: KeyOwner,
    outline_type: OutlineType,
    single: bool,
    comments: Vec<Vec<u8>>,
    unit: IdfUnit,
    parent: Option<P>,
    thickness: f64,
}

/// Every member of a [`BoardOutline`], in declaration order, for its fixture.
#[derive(Debug)]
pub struct BoardOutlineMembers<P> {
    /// `errormsg`.
    pub errormsg: Vec<u8>,
    /// `outlines`.
    pub outlines: Vec<Box<IdfOutline>>,
    /// `owner`.
    pub owner: KeyOwner,
    /// `outlineType`.
    pub outline_type: OutlineType,
    /// `single`.
    pub single: bool,
    /// `comments`.
    pub comments: Vec<Vec<u8>>,
    /// `unit`.
    pub unit: IdfUnit,
    /// `parent` (`nullptr` is `None`).
    pub parent: Option<P>,
    /// `thickness`.
    pub thickness: f64,
}

impl<P> BoardOutline<P> {
    /// `BOARD_OUTLINE()`.
    pub fn new() -> Result<Self, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::BOARD_OUTLINE
        unported("BOARD_OUTLINE::BOARD_OUTLINE", IDF_OUTLINES_P001_UNIT)
    }

    /// A fixture standing in for the deferred constructor, taking every member. Not a
    /// constructor port.
    pub fn from_members(members: BoardOutlineMembers<P>) -> Self {
        let BoardOutlineMembers {
            errormsg,
            outlines,
            owner,
            outline_type,
            single,
            comments,
            unit,
            parent,
            thickness,
        } = members;
        Self {
            errormsg,
            outlines,
            owner,
            outline_type,
            single,
            comments,
            unit,
            parent,
            thickness,
        }
    }

    /// `virtual bool SetUnit( IDF3::IDF_UNIT aUnit )`.
    pub fn set_unit(&mut self, _unit: IdfUnit) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::SetUnit
        unported("BOARD_OUTLINE::SetUnit", IDF_OUTLINES_P001_UNIT)
    }

    /// `virtual IDF3::IDF_UNIT GetUnit( void )`.
    pub fn get_unit(&mut self) -> Result<IdfUnit, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::GetUnit
        unported("BOARD_OUTLINE::GetUnit", IDF_OUTLINES_P001_UNIT)
    }

    /// `virtual bool SetThickness( double aThickness )`.
    pub fn set_thickness(&mut self, _thickness: f64) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::SetThickness
        unported("BOARD_OUTLINE::SetThickness", IDF_OUTLINES_P001_UNIT)
    }

    /// `virtual double GetThickness( void )`.
    pub fn get_thickness(&mut self) -> Result<f64, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::GetThickness
        unported("BOARD_OUTLINE::GetThickness", IDF_OUTLINES_P001_UNIT)
    }

    /// `virtual bool Clear( void )`.
    pub fn clear_checked(&mut self) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::Clear
        unported("BOARD_OUTLINE::Clear", IDF_OUTLINES_P001_UNIT)
    }

    /// `IDF3::OUTLINE_TYPE GetOutlineType( void )`.
    pub fn get_outline_type(&mut self) -> Result<OutlineType, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::GetOutlineType
        unported("BOARD_OUTLINE::GetOutlineType", IDF_OUTLINES_P001_UNIT)
    }

    /// `IDF3_BOARD* GetParent( void )`.
    pub fn get_parent(&mut self) -> Result<Option<&P>, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::GetParent
        unported("BOARD_OUTLINE::GetParent", IDF_OUTLINES_P001_UNIT)
    }

    /// `bool AddOutline( IDF_OUTLINE* aOutline )`.
    #[allow(clippy::boxed_local)] // The future body transfers the owning C++ pointer.
    pub fn add_outline(&mut self, _outline: Box<IdfOutline>) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::AddOutline
        unported("BOARD_OUTLINE::AddOutline", IDF_OUTLINES_P001_UNIT)
    }

    /// `bool DelOutline( IDF_OUTLINE* aOutline )`: the outline is found by identity.
    pub fn del_outline(&mut self, _outline: *const IdfOutline) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::DelOutline
        unported("BOARD_OUTLINE::DelOutline", IDF_OUTLINES_P001_UNIT)
    }

    /// `bool DelOutline( size_t aIndex )`.
    pub fn del_outline_at(&mut self, _index: usize) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::DelOutline
        unported("BOARD_OUTLINE::DelOutline", IDF_OUTLINES_P001_UNIT)
    }

    /// `const std::list<IDF_OUTLINE*>* GetOutlines( void )`.
    pub fn get_outlines(&mut self) -> Result<&Vec<Box<IdfOutline>>, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::GetOutlines
        unported("BOARD_OUTLINE::GetOutlines", IDF_OUTLINES_P001_UNIT)
    }

    /// `size_t OutlinesSize( void )`.
    pub fn outlines_size(&mut self) -> Result<usize, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::OutlinesSize
        unported("BOARD_OUTLINE::OutlinesSize", IDF_OUTLINES_P001_UNIT)
    }

    /// `IDF_OUTLINE* GetOutline( size_t aIndex )` (`nullptr` is `None`).
    pub fn get_outline(&mut self, _index: usize) -> Result<Option<&mut IdfOutline>, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::GetOutline
        unported("BOARD_OUTLINE::GetOutline", IDF_OUTLINES_P001_UNIT)
    }

    /// `IDF3::KEY_OWNER GetOwner( void )`.
    pub fn get_owner(&mut self) -> Result<KeyOwner, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::GetOwner
        unported("BOARD_OUTLINE::GetOwner", IDF_OUTLINES_P001_UNIT)
    }

    /// `bool SetOwner( IDF3::KEY_OWNER aOwner )`.
    pub fn set_owner(&mut self, _owner: KeyOwner) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::SetOwner
        unported("BOARD_OUTLINE::SetOwner", IDF_OUTLINES_P001_UNIT)
    }

    /// `bool IsSingle( void )`.
    pub fn is_single(&mut self) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::IsSingle
        unported("BOARD_OUTLINE::IsSingle", IDF_OUTLINES_P001_UNIT)
    }

    /// `void ClearOutlines( void )`.
    pub fn clear_outlines_public(&mut self) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::ClearOutlines
        unported("BOARD_OUTLINE::ClearOutlines", IDF_OUTLINES_P001_UNIT)
    }

    /// `void AddComment( const std::string& aComment )`.
    pub fn add_comment(&mut self, _comment: &[u8]) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::AddComment
        unported("BOARD_OUTLINE::AddComment", IDF_OUTLINES_P001_UNIT)
    }

    /// `size_t CommentsSize( void )`.
    pub fn comments_size(&mut self) -> Result<usize, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::CommentsSize
        unported("BOARD_OUTLINE::CommentsSize", IDF_OUTLINES_P001_UNIT)
    }

    /// `std::list< std::string >* GetComments( void )`.
    pub fn get_comments(&mut self) -> Result<&mut Vec<Vec<u8>>, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::GetComments
        unported("BOARD_OUTLINE::GetComments", IDF_OUTLINES_P001_UNIT)
    }

    /// `const std::string* GetComment( size_t aIndex )` (`nullptr` is `None`).
    pub fn get_comment(&mut self, _index: usize) -> Result<Option<&[u8]>, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::GetComment
        unported("BOARD_OUTLINE::GetComment", IDF_OUTLINES_P001_UNIT)
    }

    /// `bool DeleteComment( size_t aIndex )`.
    pub fn delete_comment(&mut self, _index: usize) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::DeleteComment
        unported("BOARD_OUTLINE::DeleteComment", IDF_OUTLINES_P001_UNIT)
    }

    /// `void ClearComments( void )`.
    pub fn clear_comments(&mut self) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::ClearComments
        unported("BOARD_OUTLINE::ClearComments", IDF_OUTLINES_P001_UNIT)
    }

    /// `const std::string& GetError( void ) { return errormsg; }` (inline, ported).
    pub fn get_error(&self) -> &[u8] {
        &self.errormsg
    }

    /// `void readOutlines( std::istream& aBoardFile, IDF3::IDF_VERSION aIdfVersion )`
    /// (protected).
    pub fn read_outlines<S: ?Sized>(
        &mut self,
        _board_file: &mut S,
        _idf_version: IdfVersion,
    ) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::readOutlines
        unported("BOARD_OUTLINE::readOutlines", IDF_OUTLINES_P001_UNIT)
    }

    /// `bool writeComments( std::ostream& aBoardFile )` (protected).
    pub fn write_comments<S: ?Sized>(&mut self, _board_file: &mut S) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::writeComments
        unported("BOARD_OUTLINE::writeComments", IDF_OUTLINES_P001_UNIT)
    }

    /// `bool writeOwner( std::ostream& aBoardFile )` (protected).
    pub fn write_owner<S: ?Sized>(&mut self, _board_file: &mut S) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::writeOwner
        unported("BOARD_OUTLINE::writeOwner", IDF_OUTLINES_P001_UNIT)
    }

    /// `void writeOutline( std::ostream& aBoardFile, IDF_OUTLINE* aOutline, size_t aIndex )`
    /// (protected).
    pub fn write_outline<S: ?Sized>(
        &mut self,
        _board_file: &mut S,
        _outline: &mut IdfOutline,
        _index: usize,
    ) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::writeOutline
        unported("BOARD_OUTLINE::writeOutline", IDF_OUTLINES_P001_UNIT)
    }

    /// `void writeOutlines( std::ostream& aBoardFile )` (protected).
    pub fn write_outlines<S: ?Sized>(&mut self, _board_file: &mut S) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::writeOutlines
        unported("BOARD_OUTLINE::writeOutlines", IDF_OUTLINES_P001_UNIT)
    }

    /// `void clearOutlines( void )` (protected).
    pub fn clear_outlines(&mut self) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::clearOutlines
        unported("BOARD_OUTLINE::clearOutlines", IDF_OUTLINES_P001_UNIT)
    }

    /// `void setParent( IDF3_BOARD* aParent )` (protected).
    pub fn set_parent(&mut self, _parent: Option<P>) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::setParent
        unported("BOARD_OUTLINE::setParent", IDF_OUTLINES_P001_UNIT)
    }

    /// `bool addOutline( IDF_OUTLINE* aOutline )` (protected, no ownership check).
    #[allow(clippy::boxed_local)] // The future body transfers the owning C++ pointer.
    pub fn add_outline_unchecked(&mut self, _outline: Box<IdfOutline>) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::addOutline
        unported("BOARD_OUTLINE::addOutline", IDF_OUTLINES_P001_UNIT)
    }

    /// `virtual bool setThickness( double aThickness )` (protected, no ownership check).
    pub fn set_thickness_unchecked(&mut self, _thickness: f64) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::setThickness
        unported("BOARD_OUTLINE::setThickness", IDF_OUTLINES_P001_UNIT)
    }

    /// `virtual void clear( void )` (protected, no ownership check).
    pub fn clear(&mut self) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::clear
        unported("BOARD_OUTLINE::clear", IDF_OUTLINES_P001_UNIT)
    }

    /// `virtual void readData( std::istream& aBoardFile, const std::string& aHeader,
    /// IDF3::IDF_VERSION aIdfVersion )` (protected).
    pub fn read_data<S: ?Sized>(
        &mut self,
        _board_file: &mut S,
        _header: &[u8],
        _idf_version: IdfVersion,
    ) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::readData
        unported("BOARD_OUTLINE::readData", IDF_OUTLINES_P001_UNIT)
    }

    /// `virtual void writeData( std::ostream& aBoardFile )` (protected).
    pub fn write_data<S: ?Sized>(&mut self, _board_file: &mut S) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): BOARD_OUTLINE::writeData
        unported("BOARD_OUTLINE::writeData", IDF_OUTLINES_P001_UNIT)
    }
}

/// `OTHER_OUTLINE`: miscellaneous extrusions on the board.
#[derive(Debug)]
// The private members are read and written by the deferred out-of-line bodies.
#[allow(dead_code)]
pub struct OtherOutline<P> {
    /// The `BOARD_OUTLINE` base.
    pub base: BoardOutline<P>,
    unique_id: Vec<u8>,
    side: IdfLayer,
}

impl<P> OtherOutline<P> {
    /// `OTHER_OUTLINE( IDF3_BOARD* aParent )`.
    pub fn new(_parent: Option<P>) -> Result<Self, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): OTHER_OUTLINE::OTHER_OUTLINE
        unported("OTHER_OUTLINE::OTHER_OUTLINE", IDF_OUTLINES_P001_UNIT)
    }

    /// A fixture standing in for the deferred constructor (`uniqueID`, `side`). Not a
    /// constructor port.
    pub fn from_members(base: BoardOutline<P>, unique_id: Vec<u8>, side: IdfLayer) -> Self {
        Self {
            base,
            unique_id,
            side,
        }
    }

    /// `virtual bool SetOutlineIdentifier( const std::string& aUniqueID )`.
    pub fn set_outline_identifier(&mut self, _unique_id: &[u8]) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): OTHER_OUTLINE::SetOutlineIdentifier
        unported(
            "OTHER_OUTLINE::SetOutlineIdentifier",
            IDF_OUTLINES_P001_UNIT,
        )
    }

    /// `virtual const std::string& GetOutlineIdentifier( void )`.
    pub fn get_outline_identifier(&mut self) -> Result<&[u8], IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): OTHER_OUTLINE::GetOutlineIdentifier
        unported(
            "OTHER_OUTLINE::GetOutlineIdentifier",
            IDF_OUTLINES_P001_UNIT,
        )
    }

    /// `virtual bool SetSide( IDF3::IDF_LAYER aSide )`.
    pub fn set_side(&mut self, _side: IdfLayer) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): OTHER_OUTLINE::SetSide
        unported("OTHER_OUTLINE::SetSide", IDF_OUTLINES_P001_UNIT)
    }

    /// `virtual IDF3::IDF_LAYER GetSide( void )`.
    pub fn get_side(&mut self) -> Result<IdfLayer, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): OTHER_OUTLINE::GetSide
        unported("OTHER_OUTLINE::GetSide", IDF_OUTLINES_P001_UNIT)
    }

    /// `virtual bool Clear( void ) override`.
    pub fn clear_checked(&mut self) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): OTHER_OUTLINE::Clear
        unported("OTHER_OUTLINE::Clear", IDF_OUTLINES_P001_UNIT)
    }

    /// `virtual void readData( std::istream& aBoardFile, const std::string& aHeader,
    /// IDF3::IDF_VERSION aIdfVersion ) override` (private).
    pub fn read_data<S: ?Sized>(
        &mut self,
        _board_file: &mut S,
        _header: &[u8],
        _idf_version: IdfVersion,
    ) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): OTHER_OUTLINE::readData
        unported("OTHER_OUTLINE::readData", IDF_OUTLINES_P001_UNIT)
    }

    /// `virtual void writeData( std::ostream& aBoardFile ) override` (private).
    pub fn write_data<S: ?Sized>(&mut self, _board_file: &mut S) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): OTHER_OUTLINE::writeData
        unported("OTHER_OUTLINE::writeData", IDF_OUTLINES_P001_UNIT)
    }
}

/// `ROUTE_OUTLINE`: routing areas on the board.
#[derive(Debug)]
// The private members are read and written by the deferred out-of-line bodies.
#[allow(dead_code)]
pub struct RouteOutline<P> {
    /// The `BOARD_OUTLINE` base.
    pub base: BoardOutline<P>,
    layers: IdfLayer,
}

impl<P> RouteOutline<P> {
    /// `ROUTE_OUTLINE( IDF3_BOARD* aParent )`.
    pub fn new(_parent: Option<P>) -> Result<Self, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): ROUTE_OUTLINE::ROUTE_OUTLINE
        unported("ROUTE_OUTLINE::ROUTE_OUTLINE", IDF_OUTLINES_P001_UNIT)
    }

    /// A fixture standing in for the deferred constructor (`layers`). Not a constructor port.
    pub fn from_members(base: BoardOutline<P>, layers: IdfLayer) -> Self {
        Self { base, layers }
    }

    /// `virtual bool SetLayers( IDF3::IDF_LAYER aLayer )`.
    pub fn set_layers(&mut self, _layer: IdfLayer) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p001): ROUTE_OUTLINE::SetLayers
        unported("ROUTE_OUTLINE::SetLayers", IDF_OUTLINES_P001_UNIT)
    }

    /// `virtual IDF3::IDF_LAYER GetLayers( void )`.
    pub fn get_layers(&mut self) -> Result<IdfLayer, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): ROUTE_OUTLINE::GetLayers
        unported("ROUTE_OUTLINE::GetLayers", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual bool Clear( void ) override`.
    pub fn clear_checked(&mut self) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): ROUTE_OUTLINE::Clear
        unported("ROUTE_OUTLINE::Clear", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual void readData( std::istream& aBoardFile, const std::string& aHeader,
    /// IDF3::IDF_VERSION aIdfVersion ) override` (private).
    pub fn read_data<S: ?Sized>(
        &mut self,
        _board_file: &mut S,
        _header: &[u8],
        _idf_version: IdfVersion,
    ) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): ROUTE_OUTLINE::readData
        unported("ROUTE_OUTLINE::readData", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual void writeData( std::ostream& aBoardFile ) override` (private).
    pub fn write_data<S: ?Sized>(&mut self, _board_file: &mut S) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): ROUTE_OUTLINE::writeData
        unported("ROUTE_OUTLINE::writeData", IDF_OUTLINES_P002_UNIT)
    }
}

/// `PLACE_OUTLINE`: an area on the board for placing components.
#[derive(Debug)]
// The private members are read and written by the deferred out-of-line bodies.
#[allow(dead_code)]
pub struct PlaceOutline<P> {
    /// The `BOARD_OUTLINE` base.
    pub base: BoardOutline<P>,
    side: IdfLayer,
}

impl<P> PlaceOutline<P> {
    /// `PLACE_OUTLINE( IDF3_BOARD* aParent )`.
    pub fn new(_parent: Option<P>) -> Result<Self, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): PLACE_OUTLINE::PLACE_OUTLINE
        unported("PLACE_OUTLINE::PLACE_OUTLINE", IDF_OUTLINES_P002_UNIT)
    }

    /// A fixture standing in for the deferred constructor (`side`). Not a constructor port.
    pub fn from_members(base: BoardOutline<P>, side: IdfLayer) -> Self {
        Self { base, side }
    }

    /// `virtual bool SetSide( IDF3::IDF_LAYER aSide )`.
    pub fn set_side(&mut self, _side: IdfLayer) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): PLACE_OUTLINE::SetSide
        unported("PLACE_OUTLINE::SetSide", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual IDF3::IDF_LAYER GetSide( void )`.
    pub fn get_side(&mut self) -> Result<IdfLayer, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): PLACE_OUTLINE::GetSide
        unported("PLACE_OUTLINE::GetSide", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual bool SetMaxHeight( double aHeight )`.
    pub fn set_max_height(&mut self, _height: f64) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): PLACE_OUTLINE::SetMaxHeight
        unported("PLACE_OUTLINE::SetMaxHeight", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual double GetMaxHeight( void )`.
    pub fn get_max_height(&mut self) -> Result<f64, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): PLACE_OUTLINE::GetMaxHeight
        unported("PLACE_OUTLINE::GetMaxHeight", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual bool Clear( void ) override`.
    pub fn clear_checked(&mut self) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): PLACE_OUTLINE::Clear
        unported("PLACE_OUTLINE::Clear", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual void readData( std::istream& aBoardFile, const std::string& aHeader,
    /// IDF3::IDF_VERSION aIdfVersion ) override` (private).
    pub fn read_data<S: ?Sized>(
        &mut self,
        _board_file: &mut S,
        _header: &[u8],
        _idf_version: IdfVersion,
    ) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): PLACE_OUTLINE::readData
        unported("PLACE_OUTLINE::readData", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual void writeData( std::ostream& aBoardFile ) override` (private).
    pub fn write_data<S: ?Sized>(&mut self, _board_file: &mut S) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): PLACE_OUTLINE::writeData
        unported("PLACE_OUTLINE::writeData", IDF_OUTLINES_P002_UNIT)
    }
}

/// `ROUTE_KO_OUTLINE`: regions and layers where no electrical routing is permitted.
#[derive(Debug)]
pub struct RouteKoOutline<P> {
    /// The `ROUTE_OUTLINE` base.
    pub base: RouteOutline<P>,
}

impl<P> RouteKoOutline<P> {
    /// `ROUTE_KO_OUTLINE( IDF3_BOARD* aParent )`.
    pub fn new(_parent: Option<P>) -> Result<Self, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): ROUTE_KO_OUTLINE::ROUTE_KO_OUTLINE
        unported("ROUTE_KO_OUTLINE::ROUTE_KO_OUTLINE", IDF_OUTLINES_P002_UNIT)
    }

    /// A fixture standing in for the deferred constructor. Not a constructor port.
    pub fn from_members(base: RouteOutline<P>) -> Self {
        Self { base }
    }
}

/// `VIA_KO_OUTLINE`: a region in which vias are prohibited.
#[derive(Debug)]
pub struct ViaKoOutline<P> {
    /// The `OTHER_OUTLINE` base.
    pub base: OtherOutline<P>,
}

impl<P> ViaKoOutline<P> {
    /// `VIA_KO_OUTLINE( IDF3_BOARD* aParent )`.
    pub fn new(_parent: Option<P>) -> Result<Self, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): VIA_KO_OUTLINE::VIA_KO_OUTLINE
        unported("VIA_KO_OUTLINE::VIA_KO_OUTLINE", IDF_OUTLINES_P002_UNIT)
    }

    /// A fixture standing in for the deferred constructor. Not a constructor port.
    pub fn from_members(base: OtherOutline<P>) -> Self {
        Self { base }
    }
}

/// `PLACE_KO_OUTLINE`: regions and layers in which no component may be placed or a maximum
/// component height applies.
#[derive(Debug)]
pub struct PlaceKoOutline<P> {
    /// The `PLACE_OUTLINE` base.
    pub base: PlaceOutline<P>,
}

impl<P> PlaceKoOutline<P> {
    /// `PLACE_KO_OUTLINE( IDF3_BOARD* aParent )`.
    pub fn new(_parent: Option<P>) -> Result<Self, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): PLACE_KO_OUTLINE::PLACE_KO_OUTLINE
        unported("PLACE_KO_OUTLINE::PLACE_KO_OUTLINE", IDF_OUTLINES_P002_UNIT)
    }

    /// A fixture standing in for the deferred constructor. Not a constructor port.
    pub fn from_members(base: PlaceOutline<P>) -> Self {
        Self { base }
    }
}

/// `GROUP_OUTLINE`: regions and layers in which user-specified features or components may be
/// placed.
#[derive(Debug)]
// The private members are read and written by the deferred out-of-line bodies.
#[allow(dead_code)]
pub struct GroupOutline<P> {
    /// The `BOARD_OUTLINE` base.
    pub base: BoardOutline<P>,
    side: IdfLayer,
    group_name: Vec<u8>,
}

impl<P> GroupOutline<P> {
    /// `GROUP_OUTLINE( IDF3_BOARD* aParent )`.
    pub fn new(_parent: Option<P>) -> Result<Self, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): GROUP_OUTLINE::GROUP_OUTLINE
        unported("GROUP_OUTLINE::GROUP_OUTLINE", IDF_OUTLINES_P002_UNIT)
    }

    /// A fixture standing in for the deferred constructor (`side`, `groupName`). Not a
    /// constructor port.
    pub fn from_members(base: BoardOutline<P>, side: IdfLayer, group_name: Vec<u8>) -> Self {
        Self {
            base,
            side,
            group_name,
        }
    }

    /// `virtual bool SetSide( IDF3::IDF_LAYER aSide )`.
    pub fn set_side(&mut self, _side: IdfLayer) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): GROUP_OUTLINE::SetSide
        unported("GROUP_OUTLINE::SetSide", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual IDF3::IDF_LAYER GetSide( void )`.
    pub fn get_side(&mut self) -> Result<IdfLayer, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): GROUP_OUTLINE::GetSide
        unported("GROUP_OUTLINE::GetSide", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual bool SetGroupName( std::string aGroupName )`.
    pub fn set_group_name(&mut self, _group_name: Vec<u8>) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): GROUP_OUTLINE::SetGroupName
        unported("GROUP_OUTLINE::SetGroupName", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual const std::string& GetGroupName( void )`.
    pub fn get_group_name(&mut self) -> Result<&[u8], IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): GROUP_OUTLINE::GetGroupName
        unported("GROUP_OUTLINE::GetGroupName", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual bool Clear( void ) override`.
    pub fn clear_checked(&mut self) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): GROUP_OUTLINE::Clear
        unported("GROUP_OUTLINE::Clear", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual void readData( std::istream& aBoardFile, const std::string& aHeader,
    /// IDF3::IDF_VERSION aIdfVersion ) override` (private).
    pub fn read_data<S: ?Sized>(
        &mut self,
        _board_file: &mut S,
        _header: &[u8],
        _idf_version: IdfVersion,
    ) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): GROUP_OUTLINE::readData
        unported("GROUP_OUTLINE::readData", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual void writeData( std::ostream& aBoardFile ) override` (private).
    pub fn write_data<S: ?Sized>(&mut self, _board_file: &mut S) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): GROUP_OUTLINE::writeData
        unported("GROUP_OUTLINE::writeData", IDF_OUTLINES_P002_UNIT)
    }
}

/// `IDF3_COMP_OUTLINE`: a component's outline as stored in an IDF library file.
///
/// `std::map< std::string, std::string > props` is a `BTreeMap` of byte strings: both order
/// keys by unsigned byte comparison (`char_traits<char>::lt`).
#[derive(Debug)]
// The private members are read and written by the deferred out-of-line bodies.
#[allow(dead_code)]
pub struct Idf3CompOutline<P> {
    /// The `BOARD_OUTLINE` base.
    pub base: BoardOutline<P>,
    uid: Vec<u8>,
    geometry: Vec<u8>,
    part: Vec<u8>,
    comp_type: CompType,
    ref_num: i32,
    props: BTreeMap<Vec<u8>, Vec<u8>>,
}

/// The members `IDF3_COMP_OUTLINE` adds to its base, in declaration order, for its fixture.
#[derive(Debug)]
pub struct Idf3CompOutlineMembers {
    /// `uid`.
    pub uid: Vec<u8>,
    /// `geometry`.
    pub geometry: Vec<u8>,
    /// `part`.
    pub part: Vec<u8>,
    /// `compType`.
    pub comp_type: CompType,
    /// `refNum`.
    pub ref_num: i32,
    /// `props`.
    pub props: BTreeMap<Vec<u8>, Vec<u8>>,
}

impl<P> Idf3CompOutline<P> {
    /// `IDF3_COMP_OUTLINE( IDF3_BOARD* aParent )`.
    pub fn new(_parent: Option<P>) -> Result<Self, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::IDF3_COMP_OUTLINE
        unported(
            "IDF3_COMP_OUTLINE::IDF3_COMP_OUTLINE",
            IDF_OUTLINES_P002_UNIT,
        )
    }

    /// A fixture standing in for the deferred constructor. Not a constructor port.
    pub fn from_members(base: BoardOutline<P>, members: Idf3CompOutlineMembers) -> Self {
        let Idf3CompOutlineMembers {
            uid,
            geometry,
            part,
            comp_type,
            ref_num,
            props,
        } = members;
        Self {
            base,
            uid,
            geometry,
            part,
            comp_type,
            ref_num,
            props,
        }
    }

    /// `virtual bool Clear( void ) override`.
    pub fn clear_checked(&mut self) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::Clear
        unported("IDF3_COMP_OUTLINE::Clear", IDF_OUTLINES_P002_UNIT)
    }

    /// `bool SetComponentClass( IDF3::COMP_TYPE aCompClass )`.
    pub fn set_component_class(&mut self, _comp_class: CompType) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::SetComponentClass
        unported(
            "IDF3_COMP_OUTLINE::SetComponentClass",
            IDF_OUTLINES_P002_UNIT,
        )
    }

    /// `IDF3::COMP_TYPE GetComponentClass( void )`.
    pub fn get_component_class(&mut self) -> Result<CompType, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::GetComponentClass
        unported(
            "IDF3_COMP_OUTLINE::GetComponentClass",
            IDF_OUTLINES_P002_UNIT,
        )
    }

    /// `void SetGeomName( const std::string& aGeomName )`.
    pub fn set_geom_name(&mut self, _geom_name: &[u8]) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::SetGeomName
        unported("IDF3_COMP_OUTLINE::SetGeomName", IDF_OUTLINES_P002_UNIT)
    }

    /// `const std::string& GetGeomName( void )`.
    pub fn get_geom_name(&mut self) -> Result<&[u8], IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::GetGeomName
        unported("IDF3_COMP_OUTLINE::GetGeomName", IDF_OUTLINES_P002_UNIT)
    }

    /// `void SetPartName( const std::string& aPartName )`.
    pub fn set_part_name(&mut self, _part_name: &[u8]) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::SetPartName
        unported("IDF3_COMP_OUTLINE::SetPartName", IDF_OUTLINES_P002_UNIT)
    }

    /// `const std::string& GetPartName( void )`.
    pub fn get_part_name(&mut self) -> Result<&[u8], IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::GetPartName
        unported("IDF3_COMP_OUTLINE::GetPartName", IDF_OUTLINES_P002_UNIT)
    }

    /// `const std::string& GetUID( void )`.
    pub fn get_uid(&mut self) -> Result<&[u8], IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::GetUID
        unported("IDF3_COMP_OUTLINE::GetUID", IDF_OUTLINES_P002_UNIT)
    }

    /// `bool CreateDefaultOutline( const std::string &aGeom, const std::string &aPart )`.
    pub fn create_default_outline(&mut self, _geom: &[u8], _part: &[u8]) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::CreateDefaultOutline
        unported(
            "IDF3_COMP_OUTLINE::CreateDefaultOutline",
            IDF_OUTLINES_P002_UNIT,
        )
    }

    /// `void readProperties( std::istream& aLibFile )` (private).
    pub fn read_properties<S: ?Sized>(&mut self, _lib_file: &mut S) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::readProperties
        unported("IDF3_COMP_OUTLINE::readProperties", IDF_OUTLINES_P002_UNIT)
    }

    /// `bool writeProperties( std::ostream& aLibFile )` (private).
    pub fn write_properties<S: ?Sized>(&mut self, _lib_file: &mut S) -> Result<bool, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::writeProperties
        unported("IDF3_COMP_OUTLINE::writeProperties", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual void readData( std::istream& aLibFile, const std::string& aHeader,
    /// IDF3::IDF_VERSION aIdfVersion ) override` (private).
    pub fn read_data<S: ?Sized>(
        &mut self,
        _lib_file: &mut S,
        _header: &[u8],
        _idf_version: IdfVersion,
    ) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::readData
        unported("IDF3_COMP_OUTLINE::readData", IDF_OUTLINES_P002_UNIT)
    }

    /// `virtual void writeData( std::ostream& aLibFile ) override` (private).
    pub fn write_data<S: ?Sized>(&mut self, _lib_file: &mut S) -> Result<(), IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::writeData
        unported("IDF3_COMP_OUTLINE::writeData", IDF_OUTLINES_P002_UNIT)
    }

    /// `int incrementRef( void )` (private).
    pub fn increment_ref(&mut self) -> Result<i32, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::incrementRef
        unported("IDF3_COMP_OUTLINE::incrementRef", IDF_OUTLINES_P002_UNIT)
    }

    /// `int decrementRef( void )` (private).
    pub fn decrement_ref(&mut self) -> Result<i32, IdfError> {
        // UNPORTED(common.io.idf.application.ui.p002): IDF3_COMP_OUTLINE::decrementRef
        unported("IDF3_COMP_OUTLINE::decrementRef", IDF_OUTLINES_P002_UNIT)
    }
}
