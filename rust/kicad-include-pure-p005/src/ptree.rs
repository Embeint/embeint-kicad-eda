// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/ptree.h`: KiCad s-expression support for `boost::property_tree::ptree`.
//!
//! The header has three typedefs (`PTREE`, `CPTREE`, `PTREE_ERROR`, names for the Boost types)
//! and two functions, `Scan` and `Format`, defined in `common/ptree.cpp`, owned by
//! [`COMMON_UI_P031`]. Boost's `ptree` is a third-party type outside this unit; the port names
//! it with opaque handles until a unit ports it.

use crate::{unported, Result, COMMON_UI_P031};

/// An opaque `PTREE*` (`boost::property_tree::ptree`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PtreeRef(pub u64);

/// An opaque `DSNLEXER*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DsnLexerRef(pub u64);

/// An opaque `OUTPUTFORMATTER*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutputFormatterRef(pub u64);

/// `void Scan( PTREE* aTree, DSNLEXER* aLexer )`: fill an empty tree from a KiCad s-expression
/// stream.
pub fn scan(_tree: Option<PtreeRef>, _lexer: Option<DsnLexerRef>) -> Result<()> {
    // UNPORTED(common.application.ui.p031): Scan(PTREE*, DSNLEXER*)
    unported("Scan(PTREE*, DSNLEXER*)", COMMON_UI_P031)
}

/// `void Format( OUTPUTFORMATTER* out, int aNestLevel, int aCtl, const CPTREE& aTree )`.
pub fn format(
    _out: Option<OutputFormatterRef>,
    _nest_level: i32,
    _ctl: i32,
    _tree: PtreeRef,
) -> Result<()> {
    // UNPORTED(common.application.ui.p031): Format(OUTPUTFORMATTER*, int, int, const CPTREE&)
    unported(
        "Format(OUTPUTFORMATTER*, int, int, const CPTREE&)",
        COMMON_UI_P031,
    )
}
