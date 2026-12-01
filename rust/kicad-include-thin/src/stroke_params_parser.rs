// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/stroke_params_parser.h`: `STROKE_PARAMS_PARSER` (unit [`crate::UNIT`]).
//!
//! The header's one inline body is the constructor `STROKE_PARAMS_PARSER( LINE_READER* aReader,
//! int iuPerMM ) : STROKE_PARAMS_LEXER( aReader ), m_iuPerMM( iuPerMM ) {}`. Its base
//! constructor is the generated `stroke_params_lexer.h`'s (unit [`STROKE_LEXER_UNIT`], which
//! calls `DSNLEXER`'s in `common/dsnlexer.cpp`), so the constructor defers there, before its
//! member initialiser; [`StrokeParamsLexer`] is a placeholder without values until that unit
//! lands. `ParseStroke`, `parseInt` and `parseDouble` are defined in `common/stroke_params.cpp`
//! (unit [`STROKE_TEMPLATE_CPP_UNIT`]).

use crate::deferred::StrokeParamsLexer;
use crate::richio::LineReader;
use crate::stroke_params::StrokeParams;
use crate::{unported, ThinResult, STROKE_LEXER_UNIT, STROKE_TEMPLATE_CPP_UNIT};

/// `class STROKE_PARAMS_PARSER : public STROKE_PARAMS_LEXER`.
#[derive(Debug)]
pub struct StrokeParamsParser {
    /// The `STROKE_PARAMS_LEXER` base.
    pub lexer: StrokeParamsLexer,
    /// `int m_iuPerMM`.
    iu_per_mm: i32,
}

/// `STROKE_PARAMS_LEXER( LINE_READER* aLineReader )`, the generated base constructor.
fn stroke_params_lexer(reader: Option<&mut dyn LineReader>) -> ThinResult<StrokeParamsLexer> {
    let _ = reader;
    // UNPORTED(build.common.generated.ui.p001): STROKE_PARAMS_LEXER::STROKE_PARAMS_LEXER
    unported(
        "STROKE_PARAMS_LEXER::STROKE_PARAMS_LEXER( LINE_READER* )",
        STROKE_LEXER_UNIT,
    )
}

impl StrokeParamsParser {
    /// `STROKE_PARAMS_PARSER( LINE_READER* aReader, int iuPerMM ) :
    /// STROKE_PARAMS_LEXER( aReader ), m_iuPerMM( iuPerMM ) {}`: the base first (the lexer does
    /// not own the reader), then the member. `None` is the null reader.
    pub fn new(reader: Option<&mut dyn LineReader>, iu_per_mm: i32) -> ThinResult<Self> {
        let lexer = stroke_params_lexer(reader)?;
        Ok(Self { lexer, iu_per_mm })
    }

    /// `m_iuPerMM`.
    pub fn iu_per_mm(&self) -> i32 {
        self.iu_per_mm
    }

    /// `void ParseStroke( STROKE_PARAMS& aStroke )`.
    pub fn parse_stroke(&mut self, stroke: &mut StrokeParams) -> ThinResult<()> {
        let _ = stroke;
        // UNPORTED(common.application.ui.p036): STROKE_PARAMS_PARSER::ParseStroke
        unported(
            "STROKE_PARAMS_PARSER::ParseStroke",
            STROKE_TEMPLATE_CPP_UNIT,
        )
    }

    /// `int parseInt( const char* aText )` (private).
    pub fn parse_int(&mut self, text: &core::ffi::CStr) -> ThinResult<i32> {
        let _ = text;
        // UNPORTED(common.application.ui.p036): STROKE_PARAMS_PARSER::parseInt
        unported("STROKE_PARAMS_PARSER::parseInt", STROKE_TEMPLATE_CPP_UNIT)
    }

    /// `double parseDouble( const char* aText )` (private).
    pub fn parse_double(&mut self, text: &core::ffi::CStr) -> ThinResult<f64> {
        let _ = text;
        // UNPORTED(common.application.ui.p036): STROKE_PARAMS_PARSER::parseDouble
        unported(
            "STROKE_PARAMS_PARSER::parseDouble",
            STROKE_TEMPLATE_CPP_UNIT,
        )
    }
}
