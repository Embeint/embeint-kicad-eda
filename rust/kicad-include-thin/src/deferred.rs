// SPDX-License-Identifier: GPL-3.0-or-later
//! Opaque placeholders for C++ types that appear only in the signatures of deferred members and
//! that no accepted unit ports yet, and the minimum enumeration co-ports these headers need.
//!
//! Each placeholder has a private field and no constructor, so no value of it exists and the
//! methods taking one cannot be called until the owning unit ports the type and replaces the
//! placeholder (an intentional signature change). They carry no behaviour and fake no result:
//! they only let the traits and structs here declare their complete C++ interface now.

use core::marker::PhantomData;

macro_rules! placeholder {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug)]
        pub struct $name {
            _unported: PhantomData<()>,
        }
    };
}

placeholder!(
    /// `EDA_IU_SCALE` (`include/eda_units.h`, unit `include.application.pure.p002`), taken by
    /// `STROKE_PARAMS::Format`.
    EdaIuScale
);
placeholder!(
    /// `UNITS_PROVIDER` (`include/units_provider.h`, unit `include.application.ui.p013`), taken
    /// by `STROKE_PARAMS::GetMsgPanelInfo`.
    UnitsProvider
);
placeholder!(
    /// `MSG_PANEL_ITEM` (`include/widgets/msgpanel.h`), the element `GetMsgPanelInfo` appends.
    MsgPanelItem
);
placeholder!(
    /// `KIGFX::RENDER_SETTINGS` (`include/render_settings.h`, unit `include.application.ui.p011`),
    /// taken by `STROKE_PARAMS::Stroke`.
    RenderSettings
);
placeholder!(
    /// `TEMPLATE_FIELDNAMES_LEXER` (the generated `template_fieldnames_lexer.h`, unit
    /// `build.common.generated.ui.p002`), taken by `TEMPLATE_FIELDNAME::Parse` and
    /// `TEMPLATES::parse`.
    TemplateFieldnamesLexer
);
placeholder!(
    /// One argument of `OUTPUTFORMATTER::Print`'s C variadic list. Its port (with `vprint`'s
    /// `vsnprintf` formatting) belongs to unit `common.application.ui.p033`; an empty slice is
    /// the call without arguments.
    PrintfArg
);

/// `STROKE_PARAMS_LEXER` (the generated `stroke_params_lexer.h`, unit
/// `build.common.generated.ui.p001`), the base of `STROKE_PARAMS_PARSER`. Its constructor is
/// deferred, so no value exists; the owning unit replaces this placeholder.
#[derive(Debug)]
pub enum StrokeParamsLexer {}

/// `enum class BITMAPS : unsigned int` (`include/bitmaps/bitmaps_list.h`, unit
/// `include.bitmaps.application.pure.p001`), minimum co-port as its value: `LINE_STYLE_DESC`
/// stores one. The enumerator names are left to the owning unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Bitmaps(pub u32);

/// `enum class KICAD_FORMAT::FORMAT_MODE` (`include/io/kicad/kicad_io_utils.h`, unit
/// `include.io.kicad.application.pure.p001`), minimum co-port: the fixed underlying type is
/// `int`, so every `int` is a value. `PRETTIFIED_FILE_OUTPUTFORMATTER` stores one and its
/// constructor defaults to `NORMAL`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FormatMode(pub i32);

impl FormatMode {
    /// `NORMAL`: follows standard pretty-printing rules.
    pub const NORMAL: Self = Self(0);
    /// `COMPACT_TEXT_PROPERTIES`: collapses certain text properties to single-line.
    pub const COMPACT_TEXT_PROPERTIES: Self = Self(1);
    /// `LIBRARY_TABLE`: puts library table rows on a single line.
    pub const LIBRARY_TABLE: Self = Self(2);
}
