// SPDX-License-Identifier: GPL-3.0-or-later
//! Unit checks of the header bodies and of every typed deferral. The exact comparison with the
//! pinned C++ is the `kicad-include-thin-shim` corpus.

use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;

use kicad_gal::Color4D;
use kicad_kiplatform::printing::Untranslated;
use kicad_map_helpers::WxString;

use crate::richio::{
    FileHandle, FileHost, FileLineReader, InputStreamLineReader, LineReader, LineReaderExt,
    LineReaderState, OutputFormatter, OutputFormatterExt, OutputFormatterState, StringFormatter,
    StringLineReader, LINE_READER_LINE_DEFAULT_MAX, OUTPUTFMTBUFZ,
};
use crate::stroke_params::{
    default_line_style_label, default_wire_style_label, indeterminate_style, LineStyle,
    StrokeParams,
};
use crate::stroke_params_parser::StrokeParamsParser;
use crate::template_fieldnames::{FieldT, TemplateFieldname, Templates, MANDATORY_FIELDS};
use crate::{ThinError, ThinResult, RICHIO_CPP_UNIT, STROKE_LEXER_UNIT, STROKE_TEMPLATE_CPP_UNIT};

fn text(s: &str) -> WxString {
    let units: Vec<i32> = s.chars().map(|c| c as i32).collect();
    WxString::from_units(&units).unwrap_or_default()
}

fn state(line: Option<Vec<u8>>) -> LineReaderState {
    LineReaderState {
        length: 3,
        line_num: 7,
        line,
        capacity: 4,
        max_line_length: 10,
        source: text("clipboard"),
    }
}

#[derive(Default)]
struct Rewinds(Vec<FileHandle>);

impl FileHost for Rewinds {
    fn rewind(&mut self, file: FileHandle) {
        self.0.push(file);
    }
}

#[test]
fn line_reader_inline_bodies_read_the_state() {
    let reader = StringLineReader {
        base: state(Some(b"abc\0\0\0\0\0\0".to_vec())),
        lines: Vec::new(),
        ndx: 0,
    };
    let dynamic: &dyn LineReader = &reader;
    assert_eq!(dynamic.get_source().units(), text("clipboard").units());
    assert_eq!(dynamic.line_number(), 7);
    assert_eq!(dynamic.length(), 3);
    assert_eq!(dynamic.line().map(|l| l.len()), Some(9));
    assert!(core::ptr::eq(
        dynamic
            .as_char_ptr()
            .map_or(core::ptr::null(), <[u8]>::as_ptr),
        dynamic.line().map_or(core::ptr::null(), <[u8]>::as_ptr)
    ));
    let empty = InputStreamLineReader {
        base: state(None),
        stream: None,
    };
    assert!(empty.line().is_none());
}

#[test]
fn rewind_resets_the_line_number_after_the_host_call() {
    let mut host = Rewinds::default();
    let mut reader = FileLineReader {
        base: state(None),
        i_own: false,
        fp: Some(FileHandle(9)),
    };
    assert_eq!(reader.rewind(&mut host), Ok(()));
    assert_eq!(host.0, vec![FileHandle(9)]);
    assert_eq!(reader.line_number(), 0);
    reader.fp = None;
    reader.base.line_num = 5;
    assert!(matches!(
        reader.rewind(&mut host),
        Err(ThinError::Undefined { .. })
    ));
    assert_eq!(reader.base.line_num, 5);
    assert_eq!(host.0.len(), 1);
}

#[test]
fn readers_defer_their_out_of_line_bodies() {
    let source = text("s");
    for result in [
        LineReaderState::new(LINE_READER_LINE_DEFAULT_MAX).map(|_| ()),
        StringLineReader::new(b"a\nb", &source).map(|_| ()),
        InputStreamLineReader::new(None, &source).map(|_| ()),
        FileLineReader::from_file(None, &source, true, 0, 1).map(|_| ()),
        FileLineReader::open(&source, 0, 1).map(|_| ()),
    ] {
        assert!(matches!(result, Err(ThinError::Unported { unit, .. }) if unit == RICHIO_CPP_UNIT));
    }
    let mut reader = StringLineReader {
        base: state(None),
        lines: b"x".to_vec(),
        ndx: 0,
    };
    assert!(matches!(
        reader.read_line(),
        Err(ThinError::Unported {
            upstream: "STRING_LINE_READER::ReadLine",
            ..
        })
    ));
}

#[test]
fn output_formatter_constructor_allocates_or_throws() -> ThinResult<()> {
    let state = OutputFormatterState::new(OUTPUTFMTBUFZ, 0x22)?;
    assert_eq!(state.buffer().len(), 500);
    assert!(state.buffer().iter().all(|&b| b == 0));
    assert_eq!(state.quote_char(), &[0x22, 0]);
    assert_eq!(
        OutputFormatterState::new(-1, 0x22).map(|_| ()),
        Err(ThinError::LengthError {
            upstream: "OUTPUTFORMATTER::OUTPUTFORMATTER",
            what: "cannot create std::vector larger than max_size()",
        })
    );
    let zero = OutputFormatterState::new(0, -128)?;
    assert!(zero.buffer().is_empty());
    assert_eq!(zero.quote_char(), &[-128, 0]);
    Ok(())
}

#[test]
fn string_formatter_inline_members() -> ThinResult<()> {
    let mut formatter = StringFormatter::new(4, 0x27)?;
    formatter.mutable_string().extend_from_slice(b"(a b)");
    assert_eq!(formatter.get_string().as_slice(), b"(a b)");
    formatter.clear();
    assert!(formatter.get_string().is_empty());
    let dynamic: &mut dyn OutputFormatter = &mut formatter;
    assert_eq!(dynamic.finish(), Ok(true));
    assert!(matches!(dynamic.indent(1), Err(ThinError::Unported { .. })));
    assert!(matches!(
        dynamic.quotes(b"x"),
        Err(ThinError::Unported { .. })
    ));
    assert!(matches!(
        dynamic.write(b"x", 1),
        Err(ThinError::Unported { .. })
    ));
    assert!(matches!(
        formatter.strip_useless(),
        Err(ThinError::Unported { .. })
    ));
    Ok(())
}

#[test]
fn stroke_params_members() {
    let stroke = StrokeParams::default();
    assert_eq!(stroke.get_width(), 0);
    assert_eq!(stroke.get_line_style(), LineStyle::DEFAULT);
    assert!(Color4D::equals(&stroke.get_color(), &Color4D::UNSPECIFIED));
    let mut other = StrokeParams::new(5, LineStyle::DASH, &Color4D::BLACK);
    assert!(stroke.not_equals(&other));
    other.set_width(0);
    other.set_line_style(LineStyle(-1));
    other.set_color(&Color4D::UNSPECIFIED);
    assert!(stroke.equals(&other));
    let mut nan = Color4D::new();
    nan.r = f64::NAN;
    other.set_color(&nan);
    assert!(!other.equals(&other.clone()));
    let mut texted = Color4D::new();
    texted.m_text = Some(Rc::new(text("red")));
    other.set_color(&texted);
    let copy = other.get_color();
    assert!(
        matches!((&copy.m_text, &other.color().m_text), (Some(a), Some(b)) if Rc::ptr_eq(a, b))
    );
    assert!(matches!(
        stroke.less(&other),
        Err(ThinError::Unported { unit, .. }) if unit == STROKE_TEMPLATE_CPP_UNIT
    ));
    assert!(StrokeParams::get_line_style_token(LineStyle::DOT).is_err());
}

#[test]
fn labels_are_untranslated_without_catalogues() {
    let mut host = Untranslated;
    assert_eq!(
        default_line_style_label(&mut host).map(|s| s.units().to_vec()),
        Ok(text("Solid").units().to_vec())
    );
    assert_eq!(
        default_wire_style_label(&mut host).map(|s| s.units().to_vec()),
        Ok(text("Default").units().to_vec())
    );
    assert_eq!(
        indeterminate_style(&mut host).map(|s| s.units().to_vec()),
        Ok(text("Leave unchanged").units().to_vec())
    );
}

#[test]
fn parser_defers_at_the_generated_lexer() {
    assert!(matches!(
        StrokeParamsParser::new(None, 1_000_000),
        Err(ThinError::Unported { unit, .. }) if unit == STROKE_LEXER_UNIT
    ));
}

#[test]
fn template_field_names() -> ThinResult<()> {
    assert_eq!(MANDATORY_FIELDS[0], FieldT::REFERENCE);
    let default = TemplateFieldname::new();
    assert!(default.name.is_empty() && !default.visible && !default.url);
    let mut named = TemplateFieldname::from_name(&text("MPN"))?;
    named.visible = true;
    let copy = TemplateFieldname::copy_from(&named)?;
    assert!(copy.visible && !copy.url && copy.name.units() == text("MPN").units());
    let templates = Templates::new();
    assert!(templates.resolved_dirty());
    assert!(templates.globals().is_empty() && templates.project().is_empty());
    assert!(templates.resolved().is_empty());
    Ok(())
}
