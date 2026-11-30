// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/properties/pg_cell_renderer.h`, `pg_editors.h` and `pg_properties.h`: KiCad's
//! property-grid renderer, editors and property classes.
//!
//! Each class derives from a wxWidgets property-grid class (`wxPGDefaultRenderer`,
//! `wxPGTextCtrlEditor`, `wxPGCheckBoxEditor`, `wxPGEditor`, `wxIntProperty`,
//! `wxUIntProperty`, `wxFloatProperty`, `wxEnumProperty`, `wxStringProperty`,
//! `wxBoolProperty`). That base is wx library state and behaviour; here it is a host value
//! `B`, constructed by the host with the arguments the KiCad constructor passes (recorded on
//! each constructor). The Rust structs hold KiCad's own members and port the inline bodies:
//! `PGPROPERTY_DISTANCE::CoordType`, `PGPROPERTY_SIZE` / `PGPROPERTY_COORD`'s
//! `StringToValue` / `ValueToString` forwarders, `PGPROPERTY_ANGLE`'s constructor,
//! `SetScale`, `GetScale` and `ValidateValue`, `PGPROPERTY_COLORENUM`'s constructor,
//! `SetColorFunc` and `GetColor`, `PGPROPERTY_STRING`'s constructor,
//! `PGPROPERTY_COLOR4D`'s `SetBackgroundColor` / `GetBackgroundColor`, the editors'
//! `GetName`, `PG_COLOR_EDITOR`'s constructor and the defaulted or empty destructors (dropping
//! the value).
//!
//! Every member defined in `common/properties/pg_cell_renderer.cpp`, `pg_editors.cpp` and
//! `pg_properties.cpp` (unit [`COMMON_PROPERTIES_P001_UNIT`]) defers, the editors' static
//! `EDITOR_NAME` strings included (they are initialised there).
//!
//! None of these classes can be built by the shared oracle: each class's vtable is emitted
//! only with its first out-of-line virtual function, in those `.cpp` files, which need
//! `EDA_DRAW_FRAME` and the unit binders. The bodies here are checked by unit tests only.

use alloc::boxed::Box;

use kicad_gal::color4d::Color4D;

use crate::property::{CoordType, PropertyError, PropertyResult};
use crate::{unported, PropertiesResult, WxString, COMMON_PROPERTIES_P001_UNIT};

fn deferred<T>(upstream: &'static str) -> PropertiesResult<T> {
    unported(upstream, COMMON_PROPERTIES_P001_UNIT)
}

/// `PG_PROP_READONLY` on wx 3.2 (`wxPG_PROP_READONLY`).
pub const PG_PROP_READONLY: u32 = 0x8000;

/// `wxPG_PROP_CUSTOMIMAGE` on wx 3.2, which `PGPROPERTY_COLORENUM`'s constructor sets.
pub const PG_PROP_CUSTOMIMAGE: u32 = 0x0008;

/// A host `EDA_DRAW_FRAME*` (null is `None`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FrameId(pub u64);

/// `wxPGProperty* PGPropertyFactory( const PROPERTY_BASE* aProperty, EDA_DRAW_FRAME* aFrame )`.
/// Deferred.
pub fn pg_property_factory<P>(_property: &P, _frame: Option<FrameId>) -> PropertiesResult<()> {
    // UNPORTED(common.properties.application.ui.p001): PGPropertyFactory
    deferred("PGPropertyFactory(const PROPERTY_BASE*, EDA_DRAW_FRAME*)")
}

// ---------------------------------------------------------------------------------------------
// pg_cell_renderer.h

/// `PG_CELL_RENDERER` over its `wxPGDefaultRenderer` base `B`.
pub struct PgCellRenderer<B> {
    pub base: B,
}

impl<B> PgCellRenderer<B> {
    /// `PG_CELL_RENDERER()`. Deferred.
    pub fn new() -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p001): PG_CELL_RENDERER::PG_CELL_RENDERER
        deferred("PG_CELL_RENDERER::PG_CELL_RENDERER()")
    }

    /// `Render( aDC, aRect, aGrid, aProperty, aColumn, aItem, aFlags ) const`. Deferred.
    pub fn render(&self) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p001): PG_CELL_RENDERER::Render
        deferred("PG_CELL_RENDERER::Render(wxDC&, const wxRect&, const wxPropertyGrid*, wxPGProperty*, int, int, int) const")
    }
}

// ---------------------------------------------------------------------------------------------
// pg_editors.h

/// `PG_UNIT_EDITOR` over its `wxPGTextCtrlEditor` base `B`.
pub struct PgUnitEditor<B> {
    pub base: B,
    /// `m_frame`.
    pub frame: Option<FrameId>,
    /// `m_editorName`.
    editor_name: WxString,
}

impl<B> PgUnitEditor<B> {
    /// `static const wxString EDITOR_NAME`. Deferred (initialised in `pg_editors.cpp`).
    pub fn editor_name_static() -> PropertiesResult<WxString> {
        // UNPORTED(common.properties.application.ui.p001): PG_UNIT_EDITOR::EDITOR_NAME
        deferred("PG_UNIT_EDITOR::EDITOR_NAME")
    }

    /// `PG_UNIT_EDITOR( EDA_DRAW_FRAME* aFrame )`. Deferred.
    pub fn new(_frame: Option<FrameId>) -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p001): PG_UNIT_EDITOR::PG_UNIT_EDITOR
        deferred("PG_UNIT_EDITOR::PG_UNIT_EDITOR(EDA_DRAW_FRAME*)")
    }

    /// `virtual ~PG_UNIT_EDITOR()`. Deferred.
    pub fn destroy(self) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p001): PG_UNIT_EDITOR::~PG_UNIT_EDITOR
        deferred("PG_UNIT_EDITOR::~PG_UNIT_EDITOR()")
    }

    /// `wxString GetName() const`: `m_editorName`.
    pub fn get_name(&self) -> PropertiesResult<WxString> {
        copy(&self.editor_name, "PG_UNIT_EDITOR::GetName")
    }

    /// `UpdateFrame( EDA_DRAW_FRAME* aFrame )`. Deferred.
    pub fn update_frame(&mut self, _frame: Option<FrameId>) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p001): PG_UNIT_EDITOR::UpdateFrame
        deferred("PG_UNIT_EDITOR::UpdateFrame(EDA_DRAW_FRAME*)")
    }

    /// `static wxString BuildEditorName( EDA_DRAW_FRAME* aFrame )`. Deferred.
    pub fn build_editor_name(_frame: Option<FrameId>) -> PropertiesResult<WxString> {
        // UNPORTED(common.properties.application.ui.p001): PG_UNIT_EDITOR::BuildEditorName
        deferred("PG_UNIT_EDITOR::BuildEditorName(EDA_DRAW_FRAME*)")
    }

    /// `CreateControls`, `GetValueFromControl`, `UpdateControl` and `OnEvent`. Deferred.
    pub fn control(&self, member: Control) -> PropertiesResult<()> {
        deferred(match member {
            // UNPORTED(common.properties.application.ui.p001): PG_UNIT_EDITOR::CreateControls
            Control::CreateControls => "PG_UNIT_EDITOR::CreateControls(wxPropertyGrid*, wxPGProperty*, const wxPoint&, const wxSize&) const",
            // UNPORTED(common.properties.application.ui.p001): PG_UNIT_EDITOR::GetValueFromControl
            Control::GetValueFromControl => "PG_UNIT_EDITOR::GetValueFromControl(wxVariant&, wxPGProperty*, wxWindow*) const",
            // UNPORTED(common.properties.application.ui.p001): PG_UNIT_EDITOR::UpdateControl
            Control::UpdateControl => "PG_UNIT_EDITOR::UpdateControl(wxPGProperty*, wxWindow*) const",
            // UNPORTED(common.properties.application.ui.p001): PG_UNIT_EDITOR::OnEvent
            Control::OnEvent => "PG_UNIT_EDITOR::OnEvent(wxPropertyGrid*, wxPGProperty*, wxWindow*, wxEvent&) const",
        })
    }
}

/// The control members every editor overrides, each defined in `pg_editors.cpp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    CreateControls,
    GetValueFromControl,
    UpdateControl,
    OnEvent,
}

fn copy(text: &WxString, upstream: &'static str) -> PropertiesResult<WxString> {
    text.try_clone()
        .map_err(|_| crate::PropertiesError::Alloc { upstream })
}

/// `PG_CHECKBOX_EDITOR` over its `wxPGCheckBoxEditor` base `B`.
pub struct PgCheckboxEditor<B> {
    pub base: B,
}

impl<B> PgCheckboxEditor<B> {
    /// `PG_CHECKBOX_EDITOR()`. Deferred.
    pub fn new() -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p001): PG_CHECKBOX_EDITOR::PG_CHECKBOX_EDITOR
        deferred("PG_CHECKBOX_EDITOR::PG_CHECKBOX_EDITOR()")
    }

    /// `wxString GetName() const`: `EDITOR_NAME`, initialised in `pg_editors.cpp`. Deferred.
    pub fn get_name(&self) -> PropertiesResult<WxString> {
        // UNPORTED(common.properties.application.ui.p001): PG_CHECKBOX_EDITOR::EDITOR_NAME
        deferred("PG_CHECKBOX_EDITOR::EDITOR_NAME")
    }

    /// `CreateControls`. Deferred.
    pub fn create_controls(&self) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p001): PG_CHECKBOX_EDITOR::CreateControls
        deferred("PG_CHECKBOX_EDITOR::CreateControls(wxPropertyGrid*, wxPGProperty*, const wxPoint&, const wxSize&) const")
    }
}

/// `PG_COLOR_EDITOR` over its `wxPGEditor` base `B`.
pub struct PgColorEditor<B> {
    pub base: B,
}

impl<B> PgColorEditor<B> {
    /// `PG_COLOR_EDITOR() {}`: only the base, which the host constructs (`wxPGEditor()`).
    pub fn new(base: B) -> Self {
        Self { base }
    }

    /// `wxString GetName() const`: `EDITOR_NAME`, initialised in `pg_editors.cpp`. Deferred.
    pub fn get_name(&self) -> PropertiesResult<WxString> {
        // UNPORTED(common.properties.application.ui.p001): PG_COLOR_EDITOR::EDITOR_NAME
        deferred("PG_COLOR_EDITOR::EDITOR_NAME")
    }

    /// `CreateControls`, `UpdateControl` and `OnEvent` (`GetValueFromControl` is the base's).
    /// Deferred.
    pub fn control(&self, member: Control) -> PropertiesResult<()> {
        deferred(match member {
            // UNPORTED(common.properties.application.ui.p001): PG_COLOR_EDITOR::CreateControls
            Control::CreateControls | Control::GetValueFromControl => "PG_COLOR_EDITOR::CreateControls(wxPropertyGrid*, wxPGProperty*, const wxPoint&, const wxSize&) const",
            // UNPORTED(common.properties.application.ui.p001): PG_COLOR_EDITOR::UpdateControl
            Control::UpdateControl => "PG_COLOR_EDITOR::UpdateControl(wxPGProperty*, wxWindow*) const",
            // UNPORTED(common.properties.application.ui.p001): PG_COLOR_EDITOR::OnEvent
            Control::OnEvent => "PG_COLOR_EDITOR::OnEvent(wxPropertyGrid*, wxPGProperty*, wxWindow*, wxEvent&) const",
        })
    }

    /// The private `colorFromVariant( const wxVariant& ) const`. Deferred.
    pub fn color_from_variant(&self) -> PropertiesResult<Color4D> {
        // UNPORTED(common.properties.application.ui.p001): PG_COLOR_EDITOR::colorFromVariant
        deferred("PG_COLOR_EDITOR::colorFromVariant(const wxVariant&) const")
    }

    /// The private `colorFromProperty( wxPGProperty* ) const`. Deferred.
    pub fn color_from_property(&self) -> PropertiesResult<Color4D> {
        // UNPORTED(common.properties.application.ui.p001): PG_COLOR_EDITOR::colorFromProperty
        deferred("PG_COLOR_EDITOR::colorFromProperty(wxPGProperty*) const")
    }
}

/// `PG_RATIO_EDITOR` over its `wxPGTextCtrlEditor` base `B` (implicit constructor).
pub struct PgRatioEditor<B> {
    pub base: B,
}

impl<B> PgRatioEditor<B> {
    /// The implicit default constructor: only the base.
    pub fn new(base: B) -> Self {
        Self { base }
    }

    /// `wxString GetName() const`: `EDITOR_NAME`, initialised in `pg_editors.cpp`. Deferred.
    pub fn get_name(&self) -> PropertiesResult<WxString> {
        // UNPORTED(common.properties.application.ui.p001): PG_RATIO_EDITOR::EDITOR_NAME
        deferred("PG_RATIO_EDITOR::EDITOR_NAME")
    }

    /// `GetValueFromControl` and `UpdateControl`. Deferred.
    pub fn control(&self, member: Control) -> PropertiesResult<()> {
        deferred(match member {
            // UNPORTED(common.properties.application.ui.p001): PG_RATIO_EDITOR::UpdateControl
            Control::UpdateControl => {
                "PG_RATIO_EDITOR::UpdateControl(wxPGProperty*, wxWindow*) const"
            }
            // UNPORTED(common.properties.application.ui.p001): PG_RATIO_EDITOR::GetValueFromControl
            _ => "PG_RATIO_EDITOR::GetValueFromControl(wxVariant&, wxPGProperty*, wxWindow*) const",
        })
    }
}

/// `PG_FPID_EDITOR` and `PG_URL_EDITOR` over their `wxPGTextCtrlEditor` base `B`: a frame and
/// an editor name (the footprint editor also holds a netlist callback, a host value `N`).
pub struct PgNamedEditor<B, N> {
    pub base: B,
    /// `m_frame`.
    pub frame: Option<FrameId>,
    /// `m_editorName`.
    editor_name: WxString,
    /// `m_netlistCallback` (`PG_FPID_EDITOR` only).
    pub netlist_callback: Option<N>,
    /// The class's name, for its deferrals.
    class: NamedEditor,
}

/// Which named editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamedEditor {
    /// `PG_FPID_EDITOR`.
    Fpid,
    /// `PG_URL_EDITOR`.
    Url,
}

impl<B, N> PgNamedEditor<B, N> {
    /// `PG_FPID_EDITOR( aFrame, aNetlistCallback )` / `PG_URL_EDITOR( aFrame )`. Deferred.
    pub fn new(class: NamedEditor, _frame: Option<FrameId>) -> PropertiesResult<Self> {
        deferred(match class {
            // UNPORTED(common.properties.application.ui.p001): PG_FPID_EDITOR::PG_FPID_EDITOR
            NamedEditor::Fpid => "PG_FPID_EDITOR::PG_FPID_EDITOR(EDA_DRAW_FRAME*, const std::function<std::string()>&)",
            // UNPORTED(common.properties.application.ui.p001): PG_URL_EDITOR::PG_URL_EDITOR
            NamedEditor::Url => "PG_URL_EDITOR::PG_URL_EDITOR(EDA_DRAW_FRAME*)",
        })
    }

    /// `wxString GetName() const`: `m_editorName`.
    pub fn get_name(&self) -> PropertiesResult<WxString> {
        copy(&self.editor_name, "PG_FPID_EDITOR::GetName")
    }

    /// `UpdateFrame( aFrame )`. Deferred.
    pub fn update_frame(&mut self, _frame: Option<FrameId>) -> PropertiesResult<()> {
        deferred(match self.class {
            // UNPORTED(common.properties.application.ui.p001): PG_FPID_EDITOR::UpdateFrame
            NamedEditor::Fpid => "PG_FPID_EDITOR::UpdateFrame(EDA_DRAW_FRAME*)",
            // UNPORTED(common.properties.application.ui.p001): PG_URL_EDITOR::UpdateFrame
            NamedEditor::Url => "PG_URL_EDITOR::UpdateFrame(EDA_DRAW_FRAME*)",
        })
    }

    /// `PG_FPID_EDITOR::UpdateCallback( aNetlistCallback )`. Deferred.
    pub fn update_callback(&mut self, _callback: N) -> PropertiesResult<()> {
        // UNPORTED(common.properties.application.ui.p001): PG_FPID_EDITOR::UpdateCallback
        deferred("PG_FPID_EDITOR::UpdateCallback(const std::function<std::string()>&)")
    }

    /// `static wxString BuildEditorName( EDA_DRAW_FRAME* aFrame )`. Deferred.
    pub fn build_editor_name(
        class: NamedEditor,
        _frame: Option<FrameId>,
    ) -> PropertiesResult<WxString> {
        deferred(match class {
            // UNPORTED(common.properties.application.ui.p001): PG_FPID_EDITOR::BuildEditorName
            NamedEditor::Fpid => "PG_FPID_EDITOR::BuildEditorName(EDA_DRAW_FRAME*)",
            // UNPORTED(common.properties.application.ui.p001): PG_URL_EDITOR::BuildEditorName
            NamedEditor::Url => "PG_URL_EDITOR::BuildEditorName(EDA_DRAW_FRAME*)",
        })
    }

    /// `static const wxString EDITOR_NAME`. Deferred (initialised in `pg_editors.cpp`).
    pub fn editor_name_static(class: NamedEditor) -> PropertiesResult<WxString> {
        deferred(match class {
            // UNPORTED(common.properties.application.ui.p001): PG_FPID_EDITOR::EDITOR_NAME
            NamedEditor::Fpid => "PG_FPID_EDITOR::EDITOR_NAME",
            // UNPORTED(common.properties.application.ui.p001): PG_URL_EDITOR::EDITOR_NAME
            NamedEditor::Url => "PG_URL_EDITOR::EDITOR_NAME",
        })
    }

    /// `CreateControls` and `OnEvent`. Deferred.
    pub fn control(&self, member: Control) -> PropertiesResult<()> {
        let on_event = matches!(member, Control::OnEvent);
        deferred(match (self.class, on_event) {
            // UNPORTED(common.properties.application.ui.p001): PG_FPID_EDITOR::OnEvent
            (NamedEditor::Fpid, true) => "PG_FPID_EDITOR::OnEvent(wxPropertyGrid*, wxPGProperty*, wxWindow*, wxEvent&) const",
            // UNPORTED(common.properties.application.ui.p001): PG_FPID_EDITOR::CreateControls
            (NamedEditor::Fpid, false) => "PG_FPID_EDITOR::CreateControls(wxPropertyGrid*, wxPGProperty*, const wxPoint&, const wxSize&) const",
            // UNPORTED(common.properties.application.ui.p001): PG_URL_EDITOR::OnEvent
            (NamedEditor::Url, true) => "PG_URL_EDITOR::OnEvent(wxPropertyGrid*, wxPGProperty*, wxWindow*, wxEvent&) const",
            // UNPORTED(common.properties.application.ui.p001): PG_URL_EDITOR::CreateControls
            (NamedEditor::Url, false) => "PG_URL_EDITOR::CreateControls(wxPropertyGrid*, wxPGProperty*, const wxPoint&, const wxSize&) const",
        })
    }
}

// ---------------------------------------------------------------------------------------------
// pg_properties.h

/// `PGPROPERTY_DISTANCE`: the coordinate type and frame of the distance properties.
pub struct PgPropertyDistance {
    /// `m_parentFrame`.
    pub parent_frame: Option<FrameId>,
    /// `m_coordType`.
    coord_type: CoordType,
}

impl PgPropertyDistance {
    /// `PGPROPERTY_DISTANCE( aParentFrame, aCoordType )`. Deferred.
    pub fn new(_frame: Option<FrameId>, _coord_type: CoordType) -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_DISTANCE::PGPROPERTY_DISTANCE
        deferred("PGPROPERTY_DISTANCE::PGPROPERTY_DISTANCE(EDA_DRAW_FRAME*, ORIGIN_TRANSFORMS::COORD_TYPES_T)")
    }

    /// `ORIGIN_TRANSFORMS::COORD_TYPES_T CoordType() const`.
    pub fn coord_type(&self) -> CoordType {
        self.coord_type
    }

    /// The protected `StringToDistance( aVariant, aText, aArgFlags = 0 ) const`. Deferred.
    pub fn string_to_distance(&self, _text: &WxString, _flags: i32) -> PropertiesResult<bool> {
        // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_DISTANCE::StringToDistance
        deferred("PGPROPERTY_DISTANCE::StringToDistance(wxVariant&, const wxString&, int) const")
    }

    /// The protected `DistanceToString( aVariant, aArgFlags = 0 ) const`. Deferred.
    pub fn distance_to_string(&self, _flags: i32) -> PropertiesResult<WxString> {
        // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_DISTANCE::DistanceToString
        deferred("PGPROPERTY_DISTANCE::DistanceToString(wxVariant&, int) const")
    }
}

/// `PGPROPERTY_SIZE` (over `wxUIntProperty`) and `PGPROPERTY_COORD` (over `wxIntProperty`):
/// a wx base `B` and the `PGPROPERTY_DISTANCE` subobject.
pub struct PgPropertyLength<B> {
    pub base: B,
    pub distance: PgPropertyDistance,
}

impl<B> PgPropertyLength<B> {
    /// `PGPROPERTY_SIZE( aParentFrame )` / `PGPROPERTY_COORD( aParentFrame, aCoordType )`.
    /// Deferred.
    pub fn new(coord: Option<CoordType>, _frame: Option<FrameId>) -> PropertiesResult<Self> {
        match coord {
            // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_SIZE::PGPROPERTY_SIZE
            None => deferred("PGPROPERTY_SIZE::PGPROPERTY_SIZE(EDA_DRAW_FRAME*)"),
            // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_COORD::PGPROPERTY_COORD
            Some(_) => deferred(
                "PGPROPERTY_COORD::PGPROPERTY_COORD(EDA_DRAW_FRAME*, ORIGIN_TRANSFORMS::COORD_TYPES_T)",
            ),
        }
    }

    /// `StringToValue( aVariant, aText, aArgFlags = 0 ) const`:
    /// `return StringToDistance( aVariant, aText, aArgFlags );`.
    pub fn string_to_value(&self, text: &WxString, flags: i32) -> PropertiesResult<bool> {
        self.distance.string_to_distance(text, flags)
    }

    /// `ValueToString( aVariant, aArgFlags = 0 ) const`:
    /// `return DistanceToString( aVariant, aArgFlags );`.
    pub fn value_to_string(&self, flags: i32) -> PropertiesResult<WxString> {
        self.distance.distance_to_string(flags)
    }
}

/// `PGPROPERTY_ANGLE` over its `wxFloatProperty` base `B`.
pub struct PgPropertyAngle<B> {
    pub base: B,
    /// `m_scale`.
    scale: f64,
}

impl<B> PgPropertyAngle<B> {
    /// The base's constructor arguments: `wxFloatProperty( wxPG_LABEL, wxPG_LABEL, 0 )`.
    pub const BASE_VALUE: f64 = 0.0;

    /// `PGPROPERTY_ANGLE()`: the base (built by the host), `m_scale( 1.0 )`.
    pub fn new(base: B) -> Self {
        Self { base, scale: 1.0 }
    }

    /// `void SetScale( double aScale )`.
    pub fn set_scale(&mut self, scale: f64) {
        self.scale = scale;
    }

    /// `double GetScale() const`.
    pub fn get_scale(&self) -> f64 {
        self.scale
    }

    /// `bool ValidateValue( wxVariant&, wxPGValidationInfo& ) const`: true (no validation).
    pub fn validate_value(&self) -> bool {
        true
    }

    /// `StringToValue`, `ValueToString` and `DoGetValidator`. Deferred.
    pub fn deferred_member(&self, member: PgMember) -> PropertiesResult<()> {
        deferred(match member {
            // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_ANGLE::StringToValue
            PgMember::StringToValue => {
                "PGPROPERTY_ANGLE::StringToValue(wxVariant&, const wxString&, int) const"
            }
            // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_ANGLE::ValueToString
            PgMember::ValueToString => "PGPROPERTY_ANGLE::ValueToString(wxVariant&, int) const",
            // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_ANGLE::DoGetValidator
            PgMember::DoGetValidator => "PGPROPERTY_ANGLE::DoGetValidator() const",
        })
    }
}

/// The string conversion and validator members of the property classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PgMember {
    StringToValue,
    ValueToString,
    DoGetValidator,
}

/// `PGPROPERTY_COLORENUM` over its `wxEnumProperty` base `B`, with the host's `wxColour` `C`.
pub struct PgPropertyColorEnum<B, C> {
    pub base: B,
    /// `m_colorFunc`; `None` is an empty `std::function`, which `SetColorFunc` accepts.
    color_func: Option<Box<dyn Fn(i32) -> C>>,
}

impl<B, C: 'static> PgPropertyColorEnum<B, C> {
    /// `PGPROPERTY_COLORENUM( wxPGChoices* aChoices )`: the base
    /// `wxEnumProperty( wxPG_LABEL, wxPG_LABEL, *aChoices, 0 )` (built by the host, which then
    /// applies `SetFlag( wxPG_PROP_CUSTOMIMAGE )`, [`PG_PROP_CUSTOMIMAGE`]), and
    /// `m_colorFunc( []( int aDummy ) { return wxNullColour; } )`.
    pub fn new(base: B, null_colour: fn() -> C) -> Self {
        Self {
            base,
            color_func: Some(Box::new(move |_| null_colour())),
        }
    }

    /// `void SetColorFunc( std::function<wxColour( int aValue )> aFunc )`; `None` is an empty
    /// (default-constructed) function.
    pub fn set_color_func(&mut self, func: Option<Box<dyn Fn(i32) -> C>>) {
        self.color_func = func;
    }

    /// `wxColour GetColor( int aValue )`: `m_colorFunc( aValue )`, which throws
    /// `std::bad_function_call` when the function is empty.
    pub fn get_color(&self, value: i32) -> PropertyResult<C> {
        match &self.color_func {
            Some(func) => Ok(func(value)),
            None => Err(PropertyError::BadFunctionCall),
        }
    }

    /// `OnMeasureImage( aItem = -1 ) const` and `OnCustomPaint`. Deferred.
    pub fn paint(&self, measure: bool) -> PropertiesResult<()> {
        if measure {
            // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_COLORENUM::OnMeasureImage
            deferred("PGPROPERTY_COLORENUM::OnMeasureImage(int) const")
        } else {
            // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_COLORENUM::OnCustomPaint
            deferred("PGPROPERTY_COLORENUM::OnCustomPaint(wxDC&, const wxRect&, wxPGPaintData&)")
        }
    }
}

/// `PGPROPERTY_STRING` over its `wxStringProperty` base `B`.
pub struct PgPropertyString<B> {
    pub base: B,
}

impl<B> PgPropertyString<B> {
    /// `PGPROPERTY_STRING()`: only the base, `wxStringProperty( wxPG_LABEL, wxPG_LABEL,
    /// wxEmptyString )`, built by the host.
    pub fn new(base: B) -> Self {
        Self { base }
    }

    /// `ValueToString` and `StringToValue`. Deferred.
    pub fn deferred_member(&self, member: PgMember) -> PropertiesResult<()> {
        deferred(match member {
            // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_STRING::StringToValue
            PgMember::StringToValue | PgMember::DoGetValidator => {
                "PGPROPERTY_STRING::StringToValue(wxVariant&, const wxString&, int) const"
            }
            // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_STRING::ValueToString
            PgMember::ValueToString => "PGPROPERTY_STRING::ValueToString(wxVariant&, int) const",
        })
    }
}

/// `PGPROPERTY_COLOR4D` over its `wxStringProperty` base `B`.
pub struct PgPropertyColor4D<B> {
    pub base: B,
    /// `m_backgroundColor`.
    background_color: Color4D,
}

impl<B> PgPropertyColor4D<B> {
    /// `PGPROPERTY_COLOR4D( aLabel, aName, aValue, aBackground )`. Deferred.
    pub fn new() -> PropertiesResult<Self> {
        // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_COLOR4D::PGPROPERTY_COLOR4D
        deferred("PGPROPERTY_COLOR4D::PGPROPERTY_COLOR4D(const wxString&, const wxString&, KIGFX::COLOR4D, KIGFX::COLOR4D)")
    }

    /// `void SetBackgroundColor( const KIGFX::COLOR4D& aColor )`.
    pub fn set_background_color(&mut self, color: &Color4D) {
        self.background_color = color.clone();
    }

    /// `const KIGFX::COLOR4D& GetBackgroundColor() const`.
    pub fn get_background_color(&self) -> &Color4D {
        &self.background_color
    }
}

/// The property classes whose every member is defined in `pg_properties.cpp`:
/// `PGPROPERTY_AREA`, `PGPROPERTY_RATIO`, `PGPROPERTY_BOOL`, `PGPROPERTY_TIME` and
/// `PGPROPERTY_NET` (their destructors are defaulted). Their constructors defer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutOfLineProperty {
    Area,
    Ratio,
    Bool,
    Time,
    Net,
}

impl OutOfLineProperty {
    /// The constructor. Deferred.
    pub fn construct(self) -> PropertiesResult<()> {
        deferred(match self {
            // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_AREA::PGPROPERTY_AREA
            Self::Area => "PGPROPERTY_AREA::PGPROPERTY_AREA(EDA_DRAW_FRAME*)",
            // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_RATIO::PGPROPERTY_RATIO
            Self::Ratio => "PGPROPERTY_RATIO::PGPROPERTY_RATIO()",
            // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_BOOL::PGPROPERTY_BOOL
            Self::Bool => {
                "PGPROPERTY_BOOL::PGPROPERTY_BOOL(const wxString&, const wxString&, bool)"
            }
            // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_TIME::PGPROPERTY_TIME
            Self::Time => "PGPROPERTY_TIME::PGPROPERTY_TIME(EDA_DRAW_FRAME*)",
            // UNPORTED(common.properties.application.ui.p001): PGPROPERTY_NET::PGPROPERTY_NET
            Self::Net => "PGPROPERTY_NET::PGPROPERTY_NET(const wxPGChoices&)",
        })
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    //! Values whose deferred constructors the tests stand in for.
    use super::*;

    pub fn distance(coord_type: CoordType) -> PgPropertyDistance {
        PgPropertyDistance {
            parent_frame: None,
            coord_type,
        }
    }

    pub fn named_editor(class: NamedEditor, name: WxString) -> PgNamedEditor<(), ()> {
        PgNamedEditor {
            base: (),
            frame: None,
            editor_name: name,
            netlist_callback: None,
            class,
        }
    }

    pub fn unit_editor(name: WxString) -> PgUnitEditor<()> {
        PgUnitEditor {
            base: (),
            frame: None,
            editor_name: name,
        }
    }

    pub fn color4d(background: Color4D) -> PgPropertyColor4D<()> {
        PgPropertyColor4D {
            base: (),
            background_color: background,
        }
    }
}
