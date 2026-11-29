// SPDX-License-Identifier: GPL-3.0-or-later
//! `wxString::FormatV` of `kimathLogDebug`'s format and varargs, as the reference process
//! evaluates it: wx 3.2.4 (`wxUSE_UNICODE_WCHAR`) on Linux passes the format's wide string
//! unchanged to glibc 2.39 `vswprintf` in the C locale (`wxVsnprintf`; no format conversion),
//! growing the buffer from 1024 wide characters by doubling and giving up at
//! `MAX_BUFFER_SIZE` (`DoStringPrintfV`, string.cpp).
//!
//! Supported: every conversion a `long long` or `double` vararg (the only types the port's
//! callers pass) can satisfy, with every flag, width, precision and length modifier ISO C,
//! POSIX or the glibc manual defines for it, numbered (`%N$`) arguments, `%%` and glibc's `%m`.
//! A call whose behaviour C leaves undefined is refused: an invalid or incomplete conversion
//! specification ([`MathUtilError::UndefinedConversion`]), or a conversion whose argument is
//! missing, of another type, or (for an unsigned conversion) a negative `long long`
//! ([`MathUtilError::UndefinedFormat`]). Each rule and its source is listed in the unit's AUDIT.md.
//!
//! Reference effects that are not undefined are reproduced: a width or precision above
//! `INT_MAX` makes glibc fail with `EOVERFLOW` in an unnumbered format and is ignored in a
//! numbered one; output of `MAX_BUFFER_SIZE` or more wide characters fails; a failed
//! `vswprintf` leaves wx with an empty message. Lengths are computed before any text is built,
//! so no allocation exceeds the reference's own limit.

use super::{LogArgument, MathUtilError};

/// wx 3.2.4 `DoStringPrintfV`'s `MAX_BUFFER_SIZE` (128 Mi wide characters): `vswprintf` needs
/// room for the terminating NUL, so the longest message that fits is one character shorter.
pub const WX_PRINTF_MAX_BUFFER: u64 = 128 * 1024 * 1024;

const INT_MAX: u64 = 0x7fff_ffff;
/// Fraction digits beyond which a binary64's exact decimal expansion is all zeros (2^-1074
/// has 1074).
const MAX_FIXED_DIGITS: u64 = 1100;
/// Significant digits beyond which a binary64's exact decimal expansion is all zeros (at most
/// 767 are nonzero).
const MAX_SIGNIFICANT_DIGITS: u64 = 800;
/// `strerror( 0 )` in the C locale: `DoStringPrintfV` sets `errno = 0` just before the call
/// and glibc reads `errno` on entry.
const STRERROR_0: &str = "Success";

/// A width or precision as written: absent, a decimal count, a count above `INT_MAX`
/// (glibc's `read_int` returns -1), or `*` (an `int` vararg).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Count {
    Absent,
    Value(u64),
    Overflow,
    Star,
}

/// glibc's length modifiers. `L` and `q` are glibc's documented `long long` synonyms for
/// integer conversions; `W` is a supported `wN`/`wfN`, `WInvalid` one glibc rejects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Length {
    None,
    Hh,
    H,
    L,
    Ll,
    BigL,
    Q,
    J,
    Z,
    T,
    W,
    WInvalid,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Flags {
    left: bool,
    plus: bool,
    space: bool,
    alt: bool,
    zero: bool,
    group: bool,
    i18n: bool,
}

/// A position as written: `None`, `Some( Ok( n ) )` with 1 <= n <= `INT_MAX`, or
/// `Some( Err( () ) )` for an index above `INT_MAX`.
type Position = Option<Result<u64, ()>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Spec {
    position: Position,
    flags: Flags,
    width: Count,
    precision: Count,
    length: Length,
    conversion: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece<'a> {
    Text(&'a str),
    Spec(Spec),
}

/// What a valid specification consumes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Takes {
    /// `%%` and `%m`.
    Nothing,
    /// `d i u o x X b B` with a `long long` length; `unsigned` for all but `d` and `i`.
    LongLong { unsigned: bool },
    /// `f F e E g G a A` without a length or with `l`.
    Double,
    /// Any other argument type (`int`, `long`, `long double`, a pointer, ...): never a
    /// transported vararg, so the call is undefined.
    Other,
}

/// glibc `read_int`: consumes every digit; above `INT_MAX` the value is lost.
fn read_int(bytes: &[u8], at: &mut usize) -> Count {
    let mut value = 0_u64;
    let mut overflow = false;
    while let Some(digit) = bytes.get(*at).filter(|b| b.is_ascii_digit()) {
        if !overflow {
            value = value * 10 + u64::from(digit - b'0');
            overflow = value > INT_MAX;
        }
        *at += 1;
    }
    if overflow {
        Count::Overflow
    } else {
        Count::Value(value)
    }
}

/// One specification starting after its `%`, as glibc's `__parse_one_specwc` reads it.
fn parse_spec(bytes: &[u8], at: &mut usize) -> Spec {
    let mut position = None;
    if bytes.get(*at).is_some_and(u8::is_ascii_digit) {
        let begin = *at;
        let n = read_int(bytes, at);
        if n != Count::Value(0) && bytes.get(*at) == Some(&b'$') {
            *at += 1;
            position = Some(match n {
                Count::Value(n) => Ok(n),
                _ => Err(()),
            });
        } else {
            *at = begin;
        }
    }
    let mut flags = Flags::default();
    while let Some(byte) = bytes.get(*at) {
        match byte {
            b' ' => flags.space = true,
            b'+' => flags.plus = true,
            b'-' => flags.left = true,
            b'#' => flags.alt = true,
            b'0' => flags.zero = true,
            b'\'' => flags.group = true,
            b'I' => flags.i18n = true,
            _ => break,
        }
        *at += 1;
    }
    let star = |bytes: &[u8], at: &mut usize| {
        // `*` or `*m$`; digits not followed by `$` are left for the conversion.
        *at += 1;
        let begin = *at;
        if bytes.get(*at).is_some_and(u8::is_ascii_digit) {
            let n = read_int(bytes, at);
            if n != Count::Value(0) && bytes.get(*at) == Some(&b'$') {
                *at += 1;
                return Count::Star;
            }
        }
        *at = begin;
        Count::Star
    };
    let width = match bytes.get(*at) {
        Some(b'*') => star(bytes, at),
        Some(byte) if byte.is_ascii_digit() => read_int(bytes, at),
        _ => Count::Absent,
    };
    let mut precision = Count::Absent;
    if bytes.get(*at) == Some(&b'.') {
        *at += 1;
        precision = match bytes.get(*at) {
            Some(b'*') => star(bytes, at),
            Some(byte) if byte.is_ascii_digit() => read_int(bytes, at),
            // "%.?" is "%.0?".
            _ => Count::Value(0),
        };
    }
    let next = |at: &usize| bytes.get(*at).copied().unwrap_or(0);
    let length = match next(at) {
        b'h' if bytes.get(*at + 1) == Some(&b'h') => {
            *at += 2;
            Length::Hh
        }
        b'h' => {
            *at += 1;
            Length::H
        }
        b'l' if bytes.get(*at + 1) == Some(&b'l') => {
            *at += 2;
            Length::Ll
        }
        b'l' => {
            *at += 1;
            Length::L
        }
        b'L' => {
            *at += 1;
            Length::BigL
        }
        b'q' => {
            *at += 1;
            Length::Q
        }
        b'j' => {
            *at += 1;
            Length::J
        }
        b'z' | b'Z' => {
            *at += 1;
            Length::Z
        }
        b't' => {
            *at += 1;
            Length::T
        }
        b'w' => {
            *at += 1;
            let fast = next(at) == b'f';
            if fast {
                *at += 1;
            }
            let bits = if next(at).is_ascii_digit() {
                read_int(bytes, at)
            } else {
                Count::Value(0)
            };
            match bits {
                Count::Value(8 | 16 | 32 | 64) => Length::W,
                _ => Length::WInvalid,
            }
        }
        _ => Length::None,
    };
    let conversion = next(at);
    if conversion != 0 {
        *at += 1;
    }
    Spec {
        position,
        flags,
        width,
        precision,
        length,
        conversion,
    }
}

/// Splits the format into text and specifications; the first invalid or incomplete
/// specification is [`MathUtilError::UndefinedConversion`].
fn parse(format: &str) -> Result<Vec<Piece<'_>>, MathUtilError> {
    let bytes = format.as_bytes();
    let mut pieces = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let end = format
            .get(at..)
            .and_then(|rest| rest.find('%'))
            .map_or(bytes.len(), |offset| at + offset);
        if end > at {
            pieces.push(Piece::Text(
                format
                    .get(at..end)
                    .ok_or(MathUtilError::UndefinedConversion)?,
            ));
        }
        if end == bytes.len() {
            break;
        }
        at = end + 1;
        let spec = parse_spec(bytes, &mut at);
        takes(&spec)?;
        pieces.push(Piece::Spec(spec));
    }
    Ok(pieces)
}

/// The argument a specification consumes, or [`MathUtilError::UndefinedConversion`] when the
/// specification itself is undefined (ISO C 7.21.6.1/9, the flag rules of 7.21.6.1/6, POSIX
/// for `'`, the glibc manual for `I`, `L`/`q` with integers and `%m`).
fn takes(spec: &Spec) -> Result<Takes, MathUtilError> {
    let f = spec.flags;
    let only = |allowed: &str| {
        let used = [
            (f.left, '-'),
            (f.plus, '+'),
            (f.space, ' '),
            (f.alt, '#'),
            (f.zero, '0'),
            (f.group, '\''),
            (f.i18n, 'I'),
        ];
        used.iter()
            .all(|(set, flag)| !set || allowed.contains(*flag))
    };
    let undefined = Err(MathUtilError::UndefinedConversion);
    let star = spec.width == Count::Star || spec.precision == Count::Star;
    match spec.conversion {
        b'%' => {
            let bare = spec.position.is_none()
                && f == Flags::default()
                && spec.width == Count::Absent
                && spec.precision == Count::Absent
                && spec.length == Length::None;
            if bare {
                Ok(Takes::Nothing)
            } else {
                undefined
            }
        }
        b'd' | b'i' | b'u' | b'o' | b'x' | b'X' | b'b' | b'B' => {
            let flags_ok = if matches!(spec.conversion, b'd' | b'i' | b'u') {
                only("-+ 0'I")
            } else {
                only("-+ 0#")
            };
            if !flags_ok || spec.length == Length::WInvalid {
                return undefined;
            }
            if star || !matches!(spec.length, Length::Ll | Length::BigL | Length::Q) {
                return Ok(Takes::Other);
            }
            Ok(Takes::LongLong {
                unsigned: !matches!(spec.conversion, b'd' | b'i'),
            })
        }
        b'f' | b'F' | b'e' | b'E' | b'g' | b'G' | b'a' | b'A' => {
            let flags_ok = if matches!(spec.conversion, b'f' | b'F' | b'g' | b'G') {
                only("-+ 0#'")
            } else {
                only("-+ 0#")
            };
            match spec.length {
                _ if !flags_ok => undefined,
                Length::None | Length::L if star => Ok(Takes::Other),
                Length::None | Length::L => Ok(Takes::Double),
                // long double
                Length::BigL => Ok(Takes::Other),
                _ => undefined,
            }
        }
        b'm' => {
            if !only("-+ #") || spec.length != Length::None {
                undefined
            } else if star {
                Ok(Takes::Other)
            } else {
                Ok(Takes::Nothing)
            }
        }
        // char, strings, pointers and the %n count are never transported varargs.
        b'c' | b's' | b'C' | b'S' | b'p' | b'n' => Ok(Takes::Other),
        _ => undefined,
    }
}

/// The vararg value a specification formats (`None` for `%%` and `%m`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Value {
    None,
    Signed(i64),
    Float(f64),
}

/// Binds each specification to its vararg; any undefined binding is
/// [`MathUtilError::UndefinedFormat`]. Returns the values and whether the format is numbered.
fn bind(
    pieces: &[Piece<'_>],
    arguments: &[LogArgument],
) -> Result<(Vec<Value>, bool), MathUtilError> {
    let undefined = MathUtilError::UndefinedFormat;
    let specs: Vec<(&Spec, Takes)> = pieces
        .iter()
        .filter_map(|piece| match piece {
            Piece::Spec(spec) => Some(spec),
            Piece::Text(_) => None,
        })
        .map(|spec| takes(spec).map(|t| (spec, t)))
        .collect::<Result<_, _>>()?;
    let numbered = specs
        .iter()
        .any(|(spec, _)| spec.conversion != b'%' && spec.position.is_some());
    let value = |takes: Takes, argument: Option<&LogArgument>| match (takes, argument) {
        (Takes::LongLong { unsigned }, Some(LogArgument::Signed(v))) if !unsigned || *v >= 0 => {
            Ok(Value::Signed(*v))
        }
        (Takes::Double, Some(LogArgument::Float(v))) => Ok(Value::Float(*v)),
        _ => Err(undefined),
    };
    let mut values = Vec::with_capacity(specs.len());
    if !numbered {
        let mut next = arguments.iter();
        for (_, takes) in &specs {
            values.push(match takes {
                Takes::Nothing => Value::None,
                Takes::Other => return Err(undefined),
                _ => value(*takes, next.next())?,
            });
        }
        return Ok((values, false));
    }
    // Numbered: every conversion but %% numbered, %m excluded, no gaps (POSIX fprintf).
    let mut used = vec![false; arguments.len()];
    let mut kinds = vec![None; arguments.len()];
    // glibc's positional parser gives L and q integers PA_INT on LP64 (it sets only
    // is_long_double), so printf_positional fetches that argument with va_arg( int ): its low
    // 32 bits. The type of the last specification naming an argument decides how it is
    // fetched; an int fetch leaves the upper half of the stored value uninitialized, which a
    // long long specification of the same argument would read.
    let mut int_fetch = vec![false; arguments.len()];
    let mut long_reader = vec![false; arguments.len()];
    for (spec, takes) in &specs {
        if spec.conversion == b'%' {
            values.push(Value::None);
            continue;
        }
        let index = match (spec.position, takes) {
            (Some(Ok(n)), Takes::LongLong { .. } | Takes::Double) => {
                usize::try_from(n - 1).map_err(|_| undefined)?
            }
            _ => return Err(undefined),
        };
        let argument = arguments.get(index).ok_or(undefined)?;
        let kind = matches!(takes, Takes::Double);
        let slot = kinds.get_mut(index).ok_or(undefined)?;
        if slot.is_some_and(|k| k != kind) {
            return Err(undefined);
        }
        *slot = Some(kind);
        if let Some(flag) = used.get_mut(index) {
            *flag = true;
        }
        let as_int = matches!(takes, Takes::LongLong { .. })
            && matches!(spec.length, Length::BigL | Length::Q);
        if let (Some(fetch), Some(reader)) = (int_fetch.get_mut(index), long_reader.get_mut(index))
        {
            *fetch = as_int;
            *reader |= matches!(takes, Takes::LongLong { .. }) && !as_int;
        }
        values.push(match value(*takes, Some(argument))? {
            Value::Signed(v) if as_int => {
                if matches!(takes, Takes::LongLong { unsigned: true }) {
                    Value::Signed(i64::from(v as u32))
                } else {
                    Value::Signed(i64::from(v as i32))
                }
            }
            bound => bound,
        });
    }
    let highest = used.iter().rposition(|u| *u).map_or(0, |i| i + 1);
    if used.iter().take(highest).any(|u| !u)
        || int_fetch
            .iter()
            .zip(&long_reader)
            .any(|(int, long)| *int && *long)
    {
        return Err(undefined);
    }
    Ok((values, true))
}

/// The message under construction: text and runs of one character, with its exact length
/// tracked before anything is built.
#[derive(Default)]
struct Out {
    parts: Vec<Part>,
    len: u64,
}

enum Part {
    Text(String),
    Fill(char, u64),
}

impl Out {
    fn text(&mut self, text: &str) {
        if !text.is_empty() {
            self.len = self.len.saturating_add(text.len() as u64);
            self.parts.push(Part::Text(text.into()));
        }
    }

    fn char(&mut self, c: char) {
        self.fill(c, 1);
    }

    /// `Xprintf_buffer_pad`: nothing for a count of zero or less.
    fn fill(&mut self, c: char, count: i64) {
        if let Ok(count @ 1..) = u64::try_from(count) {
            self.len = self.len.saturating_add(count);
            self.parts.push(Part::Fill(c, count));
        }
    }

    /// The message wx keeps: empty when `vswprintf` fails at `MAX_BUFFER_SIZE`.
    fn finish(self) -> String {
        if self.len >= WX_PRINTF_MAX_BUFFER {
            return String::new();
        }
        let mut message = String::new();
        for part in self.parts {
            match part {
                Part::Text(text) => message.push_str(&text),
                Part::Fill(c, count) => message.extend(core::iter::repeat_n(
                    c,
                    usize::try_from(count).unwrap_or_default(),
                )),
            }
        }
        message
    }
}

/// `wxString::FormatV( format, args )` with the format already converted to a `wxString`.
pub fn format_printf(format: &str, arguments: &[LogArgument]) -> Result<String, MathUtilError> {
    let pieces = parse(format)?;
    let (values, numbered) = bind(&pieces, arguments)?;
    let mut out = Out::default();
    let mut next = values.iter();
    for piece in &pieces {
        let spec = match piece {
            Piece::Text(text) => {
                out.text(text);
                continue;
            }
            Piece::Spec(spec) => spec,
        };
        let value = next.next().copied().unwrap_or(Value::None);
        // An unnumbered format fails with EOVERFLOW (glibc's fast path); the positional parser
        // keeps the field unset instead.
        let count = |count: Count| match count {
            Count::Absent => Ok(None),
            Count::Value(n) => Ok(Some(n)),
            Count::Overflow if numbered => Ok(None),
            _ => Err(()),
        };
        let (Ok(width), Ok(precision)) = (count(spec.width), count(spec.precision)) else {
            return Ok(String::new());
        };
        let width = width.map_or(0, |w| w as i64);
        let precision = precision.map(|p| p as i64);
        match (spec.conversion, value) {
            (b'%', _) => out.char('%'),
            // %#m prints __get_errname( 0 ), the string "0"; %m strerror( 0 ).
            (b'm', _) if spec.flags.alt => string(&mut out, "0", spec.flags.left, width, precision),
            (b'm', _) => string(&mut out, STRERROR_0, spec.flags.left, width, precision),
            (conversion, Value::Signed(v)) => {
                let base = match conversion {
                    b'o' => 8,
                    b'x' | b'X' => 16,
                    b'b' | b'B' => 2,
                    _ => 10,
                };
                let signed = matches!(conversion, b'd' | b'i');
                integer(&mut out, spec, base, signed, v, width, precision);
            }
            (b'a' | b'A', Value::Float(v)) => hex_float(&mut out, spec, v, width, precision),
            (_, Value::Float(v)) => decimal_float(&mut out, spec, v, width, precision),
            _ => return Err(MathUtilError::UndefinedFormat),
        }
    }
    Ok(out.finish())
}

/// glibc's `%s` of a narrow string in a wide printf (`outstring_converted_wide_string`).
fn string(out: &mut Out, text: &str, left: bool, width: i64, precision: Option<i64>) {
    let len = precision.map_or(text.len(), |p| text.len().min(p as usize));
    let pad = width - len as i64;
    if !left {
        out.fill(' ', pad);
    }
    out.text(text.get(..len).unwrap_or_default());
    if left {
        out.fill(' ', pad);
    }
}

fn digits(mut magnitude: u64, base: u64, upper: bool) -> String {
    let symbols: &[u8; 16] = if upper {
        b"0123456789ABCDEF"
    } else {
        b"0123456789abcdef"
    };
    let mut text = Vec::new();
    loop {
        text.push(
            symbols
                .get((magnitude % base) as usize)
                .copied()
                .unwrap_or(b'0'),
        );
        magnitude /= base;
        if magnitude == 0 {
            break;
        }
    }
    text.reverse();
    String::from_utf8(text).unwrap_or_default()
}

/// vfprintf-process-arg.c `longlong_number` / `number`, in the C locale (no grouping, the
/// `I` outdigits are the ASCII digits).
fn integer(
    out: &mut Out,
    spec: &Spec,
    base: u64,
    signed: bool,
    value: i64,
    mut width: i64,
    precision: Option<i64>,
) {
    let f = spec.flags;
    let negative = signed && value < 0;
    let magnitude = if signed {
        value.unsigned_abs()
    } else {
        value as u64
    };
    // ISO specifies + and space only for signed conversions.
    let (plus, space) = if signed {
        (f.plus, f.space)
    } else {
        (false, false)
    };
    // A given precision cancels the 0 flag.
    let zero_pad = f.zero && !f.left && precision.is_none();
    let precision = precision.unwrap_or(1);
    let alt = f.alt;
    let text = if precision == 0 && magnitude == 0 {
        if base == 8 && alt {
            "0".to_string()
        } else {
            String::new()
        }
    } else {
        digits(magnitude, base, spec.conversion == b'X')
    };
    let number_length = text.len() as i64;
    let octal_marker = precision <= number_length && magnitude != 0 && alt && base == 8;
    let prec_inc = (precision - number_length).max(0);
    let prefix = magnitude != 0 && alt && (base == 16 || base == 2);
    let sign = if negative {
        Some('-')
    } else if plus {
        Some('+')
    } else if space {
        Some(' ')
    } else {
        None
    };
    let marker = char::from(spec.conversion);
    if !f.left {
        width -= number_length + prec_inc;
        if prefix {
            width -= 2;
        }
        if octal_marker {
            width -= 1;
        }
        if sign.is_some() {
            width -= 1;
        }
        if !zero_pad {
            out.fill(' ', width);
            width = 0;
        }
        if let Some(sign) = sign {
            out.char(sign);
        }
        if prefix {
            out.char('0');
            out.char(marker);
        }
        width += prec_inc;
        out.fill('0', width);
        if octal_marker {
            out.char('0');
        }
        out.text(&text);
    } else {
        if let Some(sign) = sign {
            out.char(sign);
            width -= 1;
        }
        if prefix {
            out.char('0');
            out.char(marker);
            width -= 2;
        }
        if octal_marker {
            width -= 1;
        }
        width -= number_length + prec_inc;
        out.fill('0', prec_inc);
        if octal_marker {
            out.char('0');
        }
        out.text(&text);
        out.fill(' ', width);
    }
}

/// `inf`/`nan` (printf_fp.c and printf_fphex.c): space padded whatever the flags.
fn special(out: &mut Out, spec: &Spec, value: f64, mut width: i64) {
    let f = spec.flags;
    let negative = value.is_sign_negative();
    let upper = spec.conversion.is_ascii_uppercase();
    let text = match (value.is_nan(), upper) {
        (true, false) => "nan",
        (true, true) => "NAN",
        (false, false) => "inf",
        (false, true) => "INF",
    };
    let sign = sign_of(negative, f);
    if sign.is_some() {
        width -= 1;
    }
    width -= 3;
    if !f.left {
        out.fill(' ', width);
    }
    if let Some(sign) = sign {
        out.char(sign);
    }
    out.text(text);
    if f.left {
        out.fill(' ', width);
    }
}

fn sign_of(negative: bool, f: Flags) -> Option<char> {
    if negative {
        Some('-')
    } else if f.plus {
        Some('+')
    } else if f.space {
        Some(' ')
    } else {
        None
    }
}

/// The exact decimal value of `abs` rounded to `precision` fraction digits (ties to even, as
/// glibc in round-to-nearest), as digits with a point when `precision` is positive, and the
/// count of zeros that follow beyond [`MAX_FIXED_DIGITS`].
fn fixed(abs: f64, precision: u64) -> (String, u64) {
    let shown = precision.min(MAX_FIXED_DIGITS);
    (format!("{abs:.*}", shown as usize), precision - shown)
}

/// `abs` rounded to `significant` (>= 1) significant digits: the digits (at most
/// [`MAX_SIGNIFICANT_DIGITS`]), the decimal exponent of the first, and the zeros that follow.
fn significant(abs: f64, significant: u64) -> (String, i64, u64) {
    let shown = significant.clamp(1, MAX_SIGNIFICANT_DIGITS);
    let text = format!("{abs:.*e}", (shown - 1) as usize);
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let exponent = exponent.parse::<i64>().unwrap_or(0);
    (mantissa.replace('.', ""), exponent, significant - shown)
}

fn exponent_text(letter: char, exponent: i64) -> String {
    let sign = if exponent < 0 { '-' } else { '+' };
    format!("{letter}{sign}{:02}", exponent.unsigned_abs())
}

/// `%f %F %e %E %g %G` of a binary64 (printf_fp.c): the number is `head`, `zeros` zeros and
/// `tail`, then padded.
fn decimal_float(out: &mut Out, spec: &Spec, value: f64, mut width: i64, precision: Option<i64>) {
    if !value.is_finite() {
        return special(out, spec, value, width);
    }
    let f = spec.flags;
    let abs = value.abs();
    let upper = spec.conversion.is_ascii_uppercase();
    let letter = if upper { 'E' } else { 'e' };
    let precision = precision.unwrap_or(6) as u64;
    let (head, zeros, tail) = match spec.conversion.to_ascii_lowercase() {
        b'f' => {
            let (mut head, zeros) = fixed(abs, precision);
            if precision == 0 && f.alt {
                head.push('.');
            }
            (head, zeros, String::new())
        }
        b'e' => {
            let (digits, exponent, zeros) = significant(abs, precision + 1);
            let mut head = digits.get(..1).unwrap_or_default().to_string();
            if precision > 0 || f.alt {
                head.push('.');
            }
            head.push_str(digits.get(1..).unwrap_or_default());
            (head, zeros, exponent_text(letter, exponent))
        }
        _ => general(abs, precision.max(1), f.alt, letter),
    };
    let length = head.len() as i64 + zeros as i64 + tail.len() as i64;
    let sign = sign_of(value.is_sign_negative(), f);
    if sign.is_some() {
        width -= 1;
    }
    width -= length;
    let zero_pad = f.zero && !f.left;
    if !f.left && !zero_pad {
        out.fill(' ', width);
    }
    if let Some(sign) = sign {
        out.char(sign);
    }
    if zero_pad {
        out.fill('0', width);
    }
    out.text(&head);
    out.fill('0', zeros as i64);
    out.text(&tail);
    if f.left {
        out.fill(' ', width);
    }
}

/// `%g` with `p` significant digits: ISO C's style choice on the exponent `x` after rounding,
/// trailing zeros removed unless `#`.
///
/// glibc chooses the style on the exponent before rounding and repairs a carry afterwards.
/// The repair differs from ISO C in one case: a value with exactly `p` integer digits that
/// rounds up to 10^p switches to `e` style but keeps the `f` style's minimum of zero fraction
/// digits, so with `#` the zeros are dropped and only the point stays (`%#g` of 999999.5 is
/// `1.e+06`, not `1.00000e+06`).
fn general(abs: f64, p: u64, alt: bool, letter: char) -> (String, u64, String) {
    let (digits, x, extra) = significant(abs, p);
    let p_signed = p as i64;
    if alt && x == p_signed && significant(abs, MAX_SIGNIFICANT_DIGITS).1 == p_signed - 1 {
        return ("1.".to_string(), 0, exponent_text(letter, x));
    }
    let (int, mut frac, mut zeros, tail) = if p_signed > x && x >= -4 {
        if x >= 0 {
            let split = (x + 1) as usize;
            let int = digits.get(..split).unwrap_or_default().to_string();
            let frac = digits.get(split..).unwrap_or_default().to_string();
            (int, frac, extra, String::new())
        } else {
            let mut frac = "0".repeat((-x - 1) as usize);
            frac.push_str(&digits);
            ("0".to_string(), frac, extra, String::new())
        }
    } else {
        let int = digits.get(..1).unwrap_or_default().to_string();
        let frac = digits.get(1..).unwrap_or_default().to_string();
        (int, frac, extra, exponent_text(letter, x))
    };
    if !alt {
        zeros = 0;
        let kept = frac.trim_end_matches('0').len();
        frac.truncate(kept);
    }
    let mut head = int;
    if alt || !frac.is_empty() || zeros > 0 {
        head.push('.');
    }
    head.push_str(&frac);
    (head, zeros, tail)
}

/// `%a %A` of a binary64 (printf_fphex.c, glibc 2.39), including its rounding of the hex
/// digits to the precision in round-to-nearest.
fn hex_float(out: &mut Out, spec: &Spec, value: f64, mut width: i64, precision: Option<i64>) {
    if !value.is_finite() {
        return special(out, spec, value, width);
    }
    let f = spec.flags;
    let upper = spec.conversion == b'A';
    let bits = value.to_bits();
    let mantissa = bits & ((1 << 52) - 1);
    let biased = ((bits >> 52) & 0x7ff) as i64;
    let mut numstr: Vec<u8> = if upper {
        format!("{mantissa:013X}")
    } else {
        format!("{mantissa:013x}")
    }
    .into_bytes();
    let mut leading = if biased == 0 { b'0' } else { b'1' };
    let (exp_negative, exponent) = match biased {
        0 if mantissa == 0 => (false, 0),
        0 => (true, 1022),
        b if b >= 1023 => (false, b - 1023),
        b => (true, 1023 - b),
    };
    let digit_value = |c: u8| match c {
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => c - b'0',
    };
    let (precision, numend) = if mantissa != 0 {
        let numend = numstr.iter().rposition(|c| *c != b'0').map_or(0, |i| i + 1) as i64;
        match precision {
            None => (numend, numend),
            Some(p) if p < numend => {
                let pi = p as usize;
                let last = if pi > 0 {
                    numstr.get(pi - 1).copied().unwrap_or(b'0')
                } else {
                    leading
                };
                let next = digit_value(numstr.get(pi).copied().unwrap_or(b'0'));
                let more_bits = (next & 7) != 0 || p + 1 < numend;
                if next >= 8 && ((digit_value(last) & 1) == 1 || more_bits) {
                    let mut carried = true;
                    for c in numstr.iter_mut().take(pi).rev() {
                        if *c == b'9' {
                            *c = spec.conversion;
                            carried = false;
                            break;
                        } else if c.to_ascii_lowercase() < b'f' {
                            *c += 1;
                            carried = false;
                            break;
                        }
                        *c = b'0';
                    }
                    if carried {
                        // A binary64's leading digit is 0 or 1.
                        leading += 1;
                    }
                }
                (p, numend)
            }
            Some(p) => (p, numend),
        }
    } else {
        (precision.unwrap_or(0), 0)
    };
    let exp_text = exponent.to_string();
    let sign = sign_of(value.is_sign_negative(), f);
    width -= i64::from(sign.is_some()) + 2 + 1 + precision + 1 + 1 + exp_text.len() as i64;
    if precision > 0 || f.alt {
        width -= 1;
    }
    let zero_pad = f.zero && !f.left;
    if !f.left && !zero_pad {
        out.fill(' ', width);
    }
    if let Some(sign) = sign {
        out.char(sign);
    }
    out.char('0');
    out.char(if upper { 'X' } else { 'x' });
    if zero_pad {
        out.fill('0', width);
    }
    out.char(char::from(leading));
    if precision > 0 || f.alt {
        out.char('.');
    }
    if precision > 0 {
        let shown = numend.min(precision) as usize;
        out.text(core::str::from_utf8(numstr.get(..shown).unwrap_or_default()).unwrap_or_default());
        out.fill('0', precision - numend);
    }
    out.char(if upper { 'P' } else { 'p' });
    out.char(if exp_negative { '-' } else { '+' });
    out.text(&exp_text);
    if f.left {
        out.fill(' ', width);
    }
}
