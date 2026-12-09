// SPDX-License-Identifier: GPL-3.0-or-later
//! Genuine parser requests use the accepted tree codec and C-locale wx host.
use crate::codec::{self, get, hex, keys, object, read_hex, text, Error};
use core::cmp::Ordering;
use kicad_sexpr::{
    parser::{self, Parser},
    Node, SexprError, StdException,
};
use kicad_string_utils::{escaping, WxString};
use kicad_string_utils_shim::c_host::CHost;
use serde_json::{json, Map, Value};
struct File {
    data: Option<Vec<u8>>,
}
impl parser::InputFile for File {
    fn length(&mut self) -> parser::Result<u64> {
        Ok(self
            .data
            .as_ref()
            .map(|d| d.len() as u64)
            .unwrap_or(u64::MAX))
    }
    fn read(&mut self, bytes: &mut [u8]) -> parser::Result<usize> {
        let data = self.data.as_deref().unwrap_or_default();
        let n = data.len().min(bytes.len());
        bytes[..n].copy_from_slice(&data[..n]);
        Ok(n)
    }
}
struct Host {
    strings: CHost,
    files: Vec<(WxString, Vec<u8>)>,
}
// Decimal coefficient/exponent comparison is needed only at strtod's tiny
// boundary. glibc's after-rounding tininess test first rounds at the normal
// precision, before the subnormal shift. The cutoff at MIN is MIN - 2^-1076;
// exact subnormal values do not raise ERANGE. No tolerance is introduced.
fn decimal(bytes: &[u8]) -> (Vec<u8>, i32) {
    let digits = bytes
        .iter()
        .copied()
        .filter(u8::is_ascii_digit)
        .collect::<Vec<_>>();
    let fraction = bytes
        .iter()
        .position(|&b| b == b'.')
        .map(|p| bytes.len() - p - 1)
        .unwrap_or(0) as i32;
    let start = digits
        .iter()
        .position(|&b| b != b'0')
        .unwrap_or(digits.len());
    let mut out = digits[start..].to_vec();
    let mut exponent = -fraction;
    while out.last() == Some(&b'0') {
        out.pop();
        exponent += 1;
    }
    (out, exponent)
}
fn binary_decimal(mantissa: u64, exponent: i32) -> (Vec<u8>, i32) {
    let mut digits = mantissa
        .to_string()
        .bytes()
        .rev()
        .map(|b| b - b'0')
        .collect::<Vec<_>>();
    for _ in exponent..0 {
        let mut carry = 0;
        for d in &mut digits {
            let n = *d * 5 + carry;
            *d = n % 10;
            carry = n / 10;
        }
        if carry != 0 {
            digits.push(carry);
        }
    }
    let bytes = digits
        .into_iter()
        .rev()
        .map(|b| b + b'0')
        .collect::<Vec<_>>();
    (bytes, exponent)
}
fn compare(a: &(Vec<u8>, i32), b: &(Vec<u8>, i32)) -> Ordering {
    if a.0.is_empty() {
        return if b.0.is_empty() {
            Ordering::Equal
        } else {
            Ordering::Less
        };
    }
    if b.0.is_empty() {
        return Ordering::Greater;
    }
    let degree = (a.0.len() as i32 + a.1).cmp(&(b.0.len() as i32 + b.1));
    if degree != Ordering::Equal {
        return degree;
    }
    for i in 0..a.0.len().max(b.0.len()) {
        let order =
            a.0.get(i)
                .copied()
                .unwrap_or(b'0')
                .cmp(&b.0.get(i).copied().unwrap_or(b'0'));
        if order != Ordering::Equal {
            return order;
        }
    }
    Ordering::Equal
}
fn c_double(bytes: &[u8]) -> parser::Result<f64> {
    let start = usize::from(bytes.first() == Some(&b'-'));
    let mut i = start;
    let mut digits = 0;
    while bytes.get(i).is_some_and(u8::is_ascii_digit) {
        digits += 1;
        i += 1;
    }
    if bytes.get(i) == Some(&b'.') {
        i += 1;
        while bytes.get(i).is_some_and(u8::is_ascii_digit) {
            digits += 1;
            i += 1;
        }
    }
    if digits == 0 {
        return Err(SexprError::Undefined.into());
    }
    let prefix = &bytes[..i];
    let value = core::str::from_utf8(prefix)
        .map_err(|_| SexprError::Undefined)?
        .parse::<f64>()
        .map_err(|_| SexprError::Undefined)?;
    if !value.is_finite() {
        return Err(SexprError::Undefined.into());
    }
    let input = decimal(prefix);
    if value == 0.0 {
        if !input.0.is_empty() {
            return Err(SexprError::Undefined.into());
        }
    } else if value.abs() < f64::MIN_POSITIVE {
        let exact = binary_decimal(value.to_bits() & 0x000f_ffff_ffff_ffff, -1074);
        if compare(&input, &exact) != Ordering::Equal {
            return Err(SexprError::Undefined.into());
        }
    } else if value.abs() == f64::MIN_POSITIVE {
        let cutoff = binary_decimal((1u64 << 54) - 1, -1076);
        if compare(&input, &cutoff) == Ordering::Less {
            return Err(SexprError::Undefined.into());
        }
    }
    Ok(value)
}
impl parser::Host for Host {
    type File = File;
    fn strings(&mut self) -> &mut dyn kicad_string_utils::host::Host {
        &mut self.strings
    }
    fn open(&mut self, name: &WxString, mode: &[u8]) -> parser::Result<File> {
        if mode != b"rb" {
            return Err(SexprError::Undefined.into());
        }
        if name.units() == [46]
            || name.units() == [46, 46]
            || name.units().iter().any(|c| [47, 92].contains(c))
        {
            return Err(parser::Error::Limit("unowned fixture path"));
        }
        Ok(File {
            data: self
                .files
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, d)| d.clone()),
        })
    }
    fn c_double(&mut self, bytes: &[u8]) -> parser::Result<f64> {
        c_double(bytes)
    }
}
fn result<T>(value: parser::Result<T>, success: impl FnOnce(T) -> Value) -> Result<Value, Error> {
    match value {
        Ok(v) => Ok(success(v)),
        Err(parser::Error::Tree(e)) => codec::raised(e),
        Err(parser::Error::Parse(e)) => {
            Ok(json!({"exception":{"type":"SEXPR::PARSE_EXCEPTION","what":hex(e.what())}}))
        }
        Err(parser::Error::Limit(m)) => Err(m.into()),
        Err(parser::Error::Unported { unit, upstream }) => Err(Error::Unported { unit, upstream }),
    }
}
pub fn run(op: &str, input: &Map<String, Value>) -> Result<Value, Error> {
    if op != "program" {
        return Err("unknown parser operation".into());
    }
    keys(input, &["op", "files", "steps"])?;
    let mut host = Host {
        strings: CHost::default(),
        files: Vec::new(),
    };
    let files = get(input, "files")?
        .as_array()
        .filter(|v| v.len() <= 8)
        .ok_or("expected bounded files")?;
    for file in files {
        let file = object(file)?;
        keys(file, &["name", "bytes"])?;
        let raw = read_hex(get(file, "name")?)?;
        let name = escaping::from_utf8(&raw, false, &mut host.strings)
            .map_err(|_| Error::from("fixture filename"))?;
        let encoded_length = name
            .units()
            .iter()
            .filter_map(|&c| char::from_u32(c as u32))
            .map(char::len_utf8)
            .sum::<usize>();
        if encoded_length > 255 {
            return Err("fixture filename".into());
        }
        if name.is_empty()
            || name.units() == [46]
            || name.units() == [46, 46]
            || name.units().iter().any(|c| [0, 47, 92].contains(c))
        {
            return Err("fixture filename".into());
        }
        if host.files.iter().any(|(n, _)| n == &name) {
            return Err("duplicate fixture filename".into());
        }
        host.files.push((name, read_hex(get(file, "bytes")?)?));
    }
    let steps = get(input, "steps")?
        .as_array()
        .filter(|v| v.len() <= 256)
        .ok_or("expected bounded steps")?;
    let mut parser = Parser::new();
    let mut out = Vec::new();
    for step in steps {
        let step = object(step)?;
        let kind = text(step, "kind")?;
        let value = match kind {
            "parse" => {
                keys(step, &["kind", "bytes"])?;
                let bytes = read_hex(get(step, "bytes")?)?;
                result(
                    parser.parse(&bytes, &mut host),
                    |node| json!({"tree":node.as_ref().map(|n|codec::dump(n.view()))}),
                )?
            }
            "parse_file" => {
                keys(step, &["kind", "name"])?;
                let name = read_hex(get(step, "name")?)?;
                result(
                    parser.parse_from_file(&name, &mut host),
                    |node| json!({"tree":node.as_ref().map(|n|codec::dump(n.view()))}),
                )?
            }
            "get_file" => {
                keys(step, &["kind", "name"])?;
                let name = read_hex(get(step, "name")?)?;
                result(
                    Parser::get_file_contents(&name, &mut host),
                    |bytes| json!({"bytes":hex(&bytes)}),
                )?
            }
            "reset" => {
                keys(step, &["kind"])?;
                parser = Parser::new();
                json!({"reset":true})
            }
            _ => return Err("unknown parser step".into()),
        };
        out.push(value);
    }
    Ok(json!({"steps":out}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_state_survives_exceptions_quotes_and_ignored_tails() -> Result<(), Error> {
        let input = json!({"op":"program","files":[],"steps":[
         {"kind":"parse","bytes":hex(b"\n(\n12\n\"hi\nq\" x) ignored\n")},
         {"kind":"parse","bytes":hex(b"\n\"missing\nquote")},
         {"kind":"parse","bytes":hex(b"next ")},
         {"kind":"reset"},{"kind":"parse","bytes":hex(b"last ")}
        ]});
        let output = run("program", object(&input)?)?;
        assert_eq!(
            output["steps"][0]["tree"],
            json!([
                ["list", 2, 3],
                ["integer", 12, 3],
                ["string", "68690a71", 4],
                ["symbol", "78", 4]
            ])
        );
        assert_eq!(
            output["steps"][1]["exception"]["type"],
            "SEXPR::PARSE_EXCEPTION"
        );
        assert_eq!(
            output["steps"][2]["tree"],
            json!([["symbol", "6e657874", 5]])
        );
        assert_eq!(
            output["steps"][4]["tree"],
            json!([["symbol", "6c617374", 1]])
        );
        Ok(())
    }
    #[test]
    fn numeric_prefix_octals_and_uninitialized_reads_remain_distinct() -> Result<(), Error> {
        let input = json!({"op":"program","files":[],"steps":[{"kind":"parse","bytes":hex(b"(08 010 -077 1..2 -.0)")} ]});
        let output = run("program", object(&input)?)?;
        assert_eq!(
            output["steps"][0]["tree"],
            json!([
                ["list", 1, 5],
                ["integer", 0, 1],
                ["integer", 8, 1],
                ["integer", -63, 1],
                ["double", "3ff0000000000000", 1],
                ["double", "8000000000000000", 1]
            ])
        );
        assert!(matches!(
            c_double(b"."),
            Err(parser::Error::Tree(SexprError::Undefined))
        ));
        assert_eq!(
            c_double(b"1..2")
                .map_err(|_| Error::from("numeric"))?
                .to_bits(),
            1.0f64.to_bits()
        );
        Ok(())
    }
    #[test]
    fn file_read_count_is_ignored_and_raii_closes_every_exit() -> parser::Result<()> {
        use std::{cell::Cell, rc::Rc};
        struct ShortFile {
            closed: Rc<Cell<u32>>,
            length: u64,
        }
        impl Drop for ShortFile {
            fn drop(&mut self) {
                self.closed.set(self.closed.get() + 1);
            }
        }
        impl parser::InputFile for ShortFile {
            fn length(&mut self) -> parser::Result<u64> {
                Ok(self.length)
            }
            fn read(&mut self, bytes: &mut [u8]) -> parser::Result<usize> {
                if let Some(b) = bytes.first_mut() {
                    *b = b'a';
                }
                Ok(1)
            }
        }
        struct ShortHost {
            strings: CHost,
            closed: Rc<Cell<u32>>,
            length: u64,
            names: Vec<Vec<i32>>,
        }
        impl parser::Host for ShortHost {
            type File = ShortFile;
            fn strings(&mut self) -> &mut dyn kicad_string_utils::host::Host {
                &mut self.strings
            }
            fn open(&mut self, name: &WxString, mode: &[u8]) -> parser::Result<ShortFile> {
                assert_eq!(mode, b"rb");
                self.names.push(name.units().to_vec());
                Ok(ShortFile {
                    closed: self.closed.clone(),
                    length: self.length,
                })
            }
            fn c_double(&mut self, _: &[u8]) -> parser::Result<f64> {
                Err(parser::Error::Unported {
                    unit: parser::UNIT,
                    upstream: "numeric test host",
                })
            }
        }
        let closed = Rc::new(Cell::new(0));
        let mut host = ShortHost {
            strings: CHost::default(),
            closed: closed.clone(),
            length: 4,
            names: Vec::new(),
        };
        assert_eq!(
            Parser::get_file_contents(b"\xc3\xa9", &mut host)?,
            b"a\0\0\0"
        );
        assert_eq!(closed.get(), 1);
        assert_eq!(host.names, vec![vec![233]]);
        host.length = 0;
        assert!(matches!(
            Parser::get_file_contents(b"empty", &mut host),
            Err(parser::Error::Parse(_))
        ));
        assert_eq!(closed.get(), 2);
        Ok(())
    }
}
