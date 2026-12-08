// SPDX-License-Identifier: GPL-3.0-or-later
//! Initial-C-locale diagnostic services, with exact limited regex primitives.
//! Unicode/locale/assert and production filesystem/clock services stay explicit.
use kicad_string_utils::{
    host::{self, Format, Host, Match, Regex},
    Error, Result, WxString,
};
#[derive(Default)]
pub struct CHost {
    pub clock: Option<ClockScript>,
}
pub struct ClockScript {
    pub date: [i32; 6],
    pub calls: u32,
}
fn wide(v: &[i32]) -> Result<WxString> {
    WxString::from_units(v).map_err(|_| Error::Alloc)
}
fn ascii(s: &str) -> Result<WxString> {
    wide(&s.bytes().map(i32::from).collect::<Vec<_>>())
}
fn lower(c: u32) -> u32 {
    if (65..=90).contains(&c) {
        c + 32
    } else {
        c
    }
}
fn regex_scheme_fold(c: u32) -> u32 {
    // PCRE2 UTF caseless matching includes the long-s equivalence even when
    // UCP character classes are disabled. This is distinct from C-locale case.
    if c == 0x17f {
        115
    } else {
        lower(c)
    }
}
fn space(c: i32) -> bool {
    [32, 9, 10, 13, 11, 12].contains(&c)
}
fn no_regex_encoding(text: &WxString) -> Result<()> {
    if text
        .units()
        .iter()
        .any(|&c| (c as u32) > 0x10ffff || (0xd800..=0xdfff).contains(&(c as u32)))
    {
        return host::unavailable("wxRegEx Unicode/error host");
    }
    Ok(())
}
fn word(c: i32) -> bool {
    c == 95 || (48..=57).contains(&c) || (65..=90).contains(&c) || (97..=122).contains(&c)
}
fn url_match(text: &WxString, boundary: bool) -> Result<Option<Match>> {
    let s = text.units();
    let allowed = |c: i32| word(c) || b"-+&@#/%?=~|!:,.;".iter().any(|&b| i32::from(b) == c);
    let last = |c: i32| {
        !space(c)
            && ![46, 44, 58, 59, 60, 62, 0xb6].contains(&c)
            && (!boundary || ![40, 41].contains(&c))
    };
    for start in 0..s.len() {
        if boundary && start > 0 && word(s[start - 1]) {
            continue;
        }
        for scheme in ["http://", "https://", "ftp://", "file://"] {
            let p = scheme.bytes().map(i32::from).collect::<Vec<_>>();
            let Some(candidate) = s.get(start..start + p.len()) else {
                continue;
            };
            if !candidate
                .iter()
                .zip(&p)
                .all(|(&a, &b)| regex_scheme_fold(a as u32) == b as u32)
            {
                continue;
            }
            let body = start + p.len();
            let mut end = body;
            while end < s.len() && allowed(s[end]) {
                end += 1;
            }
            if end < s.len() && last(s[end]) {
                end += 1;
            } else {
                while end > body && !last(s[end - 1]) {
                    end -= 1;
                }
            }
            if end > body {
                return Ok(Some(Match {
                    start,
                    len: end - start,
                    groups: vec![],
                }));
            }
        }
    }
    Ok(None)
}
impl Host for CHost {
    fn current_decode_null(&mut self) -> Result<WxString> {
        Ok(WxString::new())
    }
    fn windows(&self) -> bool {
        false
    }
    fn decimal_separator(&mut self) -> Result<i32> {
        Ok(46)
    }
    fn upper(&mut self, c: u32) -> Result<u32> {
        Ok(if (97..=122).contains(&c) { c - 32 } else { c })
    }
    fn lower(&mut self, c: u32) -> Result<u32> {
        Ok(lower(c))
    }
    fn digit(&mut self, c: u32) -> Result<bool> {
        Ok((48..=57).contains(&c))
    }
    fn alpha(&mut self, c: u32) -> Result<bool> {
        Ok((65..=90).contains(&c) || (97..=122).contains(&c))
    }
    fn space(&mut self, c: u32) -> Result<bool> {
        Ok(space(c as i32))
    }
    fn narrow_char(&mut self, c: u32) -> Result<i8> {
        if c < 128 {
            Ok(c as i8)
        } else {
            host::unavailable("wxUniChar::ToHi8bit assert host")
        }
    }
    fn cmp_no_case(&mut self, a: &WxString, b: &WxString) -> Result<i32> {
        for (&a, &b) in a.units().iter().zip(b.units()) {
            let (a, b) = (lower(a as u32), lower(b as u32));
            if a != b {
                return Ok((a as i32).wrapping_sub(b as i32));
            }
        }
        Ok(if a.len() < b.len() {
            -1
        } else if a.len() > b.len() {
            1
        } else {
            0
        })
    }
    fn forbidden_filename_chars(&mut self) -> Result<WxString> {
        ascii("*?")
    }
    fn unicode_extender(&mut self, c: u32) -> Result<bool> {
        if c < 128 {
            Ok(false)
        } else {
            host::unavailable("hb_unicode_general_category host")
        }
    }
    fn unicode_virama(&mut self, c: u32) -> Result<bool> {
        if c < 128 || (0xfe00..=0xfe0f).contains(&c) || (0xe0100..=0xe01ef).contains(&c) {
            Ok(false)
        } else {
            host::unavailable("hb_unicode_combining_class host")
        }
    }
    fn current_decode(&mut self, bytes: &[u8]) -> Result<WxString> {
        if bytes.iter().any(|&c| c >= 128) {
            Ok(WxString::new())
        } else {
            wide(&bytes.iter().map(|&c| i32::from(c)).collect::<Vec<_>>())
        }
    }
    fn regex_match(&mut self, kind: Regex, text: &WxString) -> Result<Option<Match>> {
        no_regex_encoding(text)?;
        let s = text.units();
        if kind == Regex::Link || kind == Regex::Url {
            return url_match(text, kind == Regex::Link);
        }
        for i in 0..s.len() {
            if kind == Regex::HtmlTags {
                if s[i] == 60 {
                    if let Some(n) = s[i + 1..].iter().position(|&c| c == 62) {
                        return Ok(Some(Match {
                            start: i,
                            len: n + 2,
                            groups: vec![],
                        }));
                    }
                }
                continue;
            }
            if s[i] != 38 {
                continue;
            }
            let start = i + 1;
            let mut end = start;
            let mut dec = &s[0..0];
            let mut hex = &s[0..0];
            let mut matched = false;
            if s.get(start) == Some(&35) {
                end = start + 1;
                while s.get(end).is_some_and(|c| (48..=57).contains(c)) {
                    end += 1;
                }
                if s.get(end) == Some(&59) {
                    dec = &s[start + 1..end];
                    matched = true;
                } else if s.get(start + 1) == Some(&120) {
                    end = start + 6;
                    if let Some(chars) = s.get(start + 2..end) {
                        if chars.iter().all(|c| word(*c) && *c != 95) && s.get(end) == Some(&59) {
                            hex = chars;
                            matched = true;
                        }
                    }
                }
            } else {
                for name in ["amp", "apos", "gt", "lt", "quot"] {
                    let name = name.bytes().map(i32::from).collect::<Vec<_>>();
                    if s.get(start..start + name.len()) == Some(name.as_slice())
                        && s.get(start + name.len()) == Some(&59)
                    {
                        end = start + name.len();
                        matched = true;
                        break;
                    }
                }
            }
            if matched {
                return Ok(Some(Match {
                    start: i,
                    len: end - i + 1,
                    groups: vec![
                        wide(&s[i..=end])?,
                        wide(&s[start..end])?,
                        wide(dec)?,
                        wide(hex)?,
                    ],
                }));
            }
        }
        Ok(None)
    }
    fn regex_replace_all(
        &mut self,
        kind: Regex,
        text: &WxString,
        replacement: &WxString,
    ) -> Result<WxString> {
        no_regex_encoding(text)?;
        let mut remaining = text.try_clone()?;
        let mut out = Vec::new();
        while let Some(m) = self.regex_match(kind, &remaining)? {
            if m.len == 0 {
                return Err(Error::Undefined("empty regex match"));
            }
            out.extend_from_slice(&remaining.units()[..m.start]);
            let matched = &remaining.units()[m.start..m.start + m.len];
            let r = replacement.units();
            let mut i = 0;
            while i < r.len() {
                if r[i] == 92 && r.get(i + 1) == Some(&48) {
                    out.extend_from_slice(matched);
                    i += 2;
                } else {
                    out.push(r[i]);
                    i += 1;
                }
            }
            remaining = wide(&remaining.units()[m.start + m.len..])?;
        }
        // wxRegEx::Replace appends the unmatched tail as a C string, even when
        // no replacement matched; explicit-length match prefixes retain NULs.
        let tail = remaining.units();
        out.extend_from_slice(&tail[..tail.iter().position(|&c| c == 0).unwrap_or(tail.len())]);
        wide(&out)
    }
    fn to_c_ulong(&mut self, text: &WxString, radix: u32) -> Result<u64> {
        let mut result = 0u64;
        for &c in text.units() {
            let digit = match c {
                48..=57 => (c - 48) as u64,
                65..=90 => (c - 65 + 10) as u64,
                97..=122 => (c - 97 + 10) as u64,
                _ => break,
            };
            if digit >= u64::from(radix) {
                break;
            }
            let Some(next) = result
                .checked_mul(u64::from(radix))
                .and_then(|v| v.checked_add(digit))
            else {
                return Ok(0);
            };
            result = next;
        }
        Ok(result)
    }
    fn to_long(&mut self, text: &WxString) -> Result<i64> {
        let mut result = 0i64;
        let mut digit = false;
        for &c in text.units() {
            if !(48..=57).contains(&c) {
                break;
            }
            digit = true;
            let Some(next) = result
                .checked_mul(10)
                .and_then(|v| v.checked_add(i64::from(c - 48)))
            else {
                return Ok(-1);
            };
            result = next;
        }
        Ok(if digit { result } else { -1 })
    }
    fn to_c_double(&mut self, text: &WxString, value: &mut f64) -> Result<bool> {
        let units = text.units();
        let end_nul = units.iter().position(|&c| c == 0).unwrap_or(units.len());
        let units = &units[..end_nul];
        let mut i = 0;
        while units.get(i).is_some_and(|&c| space(c)) {
            i += 1;
        }
        let start = i;
        if units.get(i).is_some_and(|c| *c == 43 || *c == 45) {
            i += 1;
        }
        let mut digits = 0;
        let mut nonzero = false;
        while units.get(i).is_some_and(|c| (48..=57).contains(c)) {
            nonzero |= units[i] != 48;
            i += 1;
            digits += 1;
        }
        if units.get(i) == Some(&46) {
            i += 1;
            while units.get(i).is_some_and(|c| (48..=57).contains(c)) {
                nonzero |= units[i] != 48;
                i += 1;
                digits += 1;
            }
        }
        if digits == 0 {
            return Ok(false);
        }
        if units.get(i).is_some_and(|c| *c == 101 || *c == 69) {
            let save = i;
            i += 1;
            if units.get(i).is_some_and(|c| *c == 43 || *c == 45) {
                i += 1;
            }
            let begin = i;
            while units.get(i).is_some_and(|c| (48..=57).contains(c)) {
                i += 1;
            }
            if begin == i {
                i = save;
            }
        }
        let token = units[start..i]
            .iter()
            .filter_map(|&c| char::from_u32(c as u32))
            .collect::<String>();
        let number = token
            .parse::<f64>()
            .map_err(|_| Error::Undefined("decimal host"))?;
        if !number.is_finite() || (number == 0.0 && nonzero) {
            return Ok(false);
        }
        if number != 0.0 && number.abs() <= f64::MIN_POSITIVE {
            return host::unavailable("wxString::ToCDouble underflow errno host");
        }
        *value = number;
        Ok(i == units.len())
    }
    fn format(&mut self, kind: Format, value: f64) -> Result<WxString> {
        use kicad_common::numeric_format::{c_locale_snprintf50, PrintFormat};
        match kind {
            Format::FmtFixed16 => ascii(&c_locale_snprintf50(PrintFormat::Fixed16, value)),
            Format::FmtGeneral10 => ascii(&c_locale_snprintf50(PrintFormat::General10, value)),
            Format::WxCDecimal(p) => {
                if p < -1 {
                    return host::unavailable("wxString::FromCDouble precision assert host");
                }
                if p > 100 {
                    return Err(Error::Limit("decimal precision limit"));
                }
                if !value.is_finite() {
                    return ascii(&c_locale_snprintf50(PrintFormat::General10, value));
                }
                if p >= 0 {
                    return ascii(&format!("{value:.precision$}", precision = p as usize));
                }
                if value == 0.0 {
                    return ascii(if value.is_sign_negative() { "-0" } else { "0" });
                }
                let scientific = format!("{value:.5e}");
                let (m, e) = scientific
                    .split_once('e')
                    .ok_or(Error::Undefined("decimal exponent"))?;
                let e = e
                    .parse::<i32>()
                    .map_err(|_| Error::Undefined("decimal exponent"))?;
                if !(-4..6).contains(&e) {
                    ascii(&format!(
                        "{}e{}{:02}",
                        m.trim_end_matches('0').trim_end_matches('.'),
                        if e < 0 { '-' } else { '+' },
                        e.unsigned_abs()
                    ))
                } else {
                    let s = format!("{value:.precision$}", precision = (5 - e) as usize);
                    ascii(if s.contains('.') {
                        s.trim_end_matches('0').trim_end_matches('.')
                    } else {
                        &s
                    })
                }
            }
        }
    }
    fn check_uri_prefix(&mut self, _valid: bool) -> Result<()> {
        host::unavailable("wxCHECK NormalizeFileUri assert host")
    }
    fn has_uri_scheme(&mut self, text: &WxString) -> Result<bool> {
        let s = text.units();
        if s.first()
            .is_none_or(|&c| !((65..=90).contains(&c) || (97..=122).contains(&c)))
        {
            return Ok(false);
        }
        for &c in &s[1..] {
            if c == 58 {
                return Ok(true);
            }
            if !word(c) && ![43, 45, 46].contains(&c) {
                break;
            }
        }
        Ok(false)
    }
    fn resolve_uri_vars(&mut self, _path: &WxString, _project: usize) -> Result<WxString> {
        // UNPORTED(common.application.ui.p003): ResolveUriByEnvVars
        Err(Error::Unported {
            unit: "common.application.ui.p003",
            upstream: "ResolveUriByEnvVars",
        })
    }
    fn filename_absolute(&mut self, path: &WxString) -> Result<bool> {
        Ok(path.units().first() == Some(&47))
    }
    fn project_path(&mut self, _project: usize) -> Result<WxString> {
        // UNPORTED(common.application.ui.p031): PROJECT::GetProjectPath
        Err(Error::Unported {
            unit: "common.application.ui.p031",
            upstream: "PROJECT::GetProjectPath",
        })
    }
    fn make_absolute(&mut self, _path: &WxString, _base: Option<&WxString>) -> Result<WxString> {
        host::unavailable("wxFileName::MakeAbsolute host")
    }
    fn file_exists(&mut self, path: &WxString) -> Result<bool> {
        // The native adapter creates exactly these request-owned filesystem
        // entries before the real source call. Other paths need a real host.
        if path.units() == ascii("./file")?.units() {
            Ok(true)
        } else if ["./dir", "./missing", "/"]
            .iter()
            .any(|s| path.units() == s.bytes().map(i32::from).collect::<Vec<_>>())
        {
            Ok(false)
        } else {
            host::unavailable("wxFileExists host")
        }
    }
    fn dir_exists(&mut self, path: &WxString) -> Result<bool> {
        if ["./dir", "/"]
            .iter()
            .any(|s| path.units() == s.bytes().map(i32::from).collect::<Vec<_>>())
        {
            Ok(true)
        } else if path.units() == ascii("./missing")?.units() {
            Ok(false)
        } else {
            host::unavailable("wxDirExists host")
        }
    }
    fn now(&mut self) -> Result<u64> {
        if let Some(clock) = self.clock.as_mut() {
            clock.calls = clock.calls.wrapping_add(1);
            Ok(1)
        } else {
            host::unavailable("wxDateTime::Now host")
        }
    }
    fn format_iso_combined(&mut self, instant: u64, separator: i32) -> Result<WxString> {
        if let Some(clock) = self.clock.as_ref() {
            if instant != 1 || separator != 84 {
                return Err(Error::Undefined("clock format contract"));
            }
            let [y, m, d, h, min, s] = clock.date;
            ascii(&format!("{y:04}-{m:02}-{d:02}T{h:02}:{min:02}:{s:02}"))
        } else {
            host::unavailable("wxDateTime::FormatISOCombined host")
        }
    }
}
