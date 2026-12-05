// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use alloc::{collections::VecDeque, rc::Rc, vec, vec::Vec};
use core::cell::RefCell;

#[derive(Default)]
struct Convert {
    fail_input: bool,
    fail_cell: Option<usize>,
    converted: usize,
}
impl CsvConversions for Convert {
    fn to_std_string(&mut self, text: &WxString) -> Result<Vec<u8>> {
        if self.fail_input {
            return Err(Error::Alloc);
        }
        let mut bytes = Vec::new();
        reserve(&mut bytes, text.len())?;
        bytes.extend(text.units().iter().map(|&u| u as u8));
        Ok(bytes)
    }
    fn decode_utf8_range(&mut self, bytes: &[u8]) -> Result<WxString> {
        if self.fail_cell == Some(self.converted) {
            return Err(Error::Alloc);
        }
        self.converted += 1;
        Ok(WxString::from_utf8_range(bytes)?)
    }
    fn utf8_string(&mut self, units: &[i32]) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        reserve(&mut bytes, units.len())?;
        bytes.extend(units.iter().map(|&u| u as u8));
        Ok(bytes)
    }
}
#[test]
fn decode_preserves_exception_mutation_order() -> Result<()> {
    let input = WxString::from_utf8_range(b"a,b\nc,d")?;
    let mut data = vec![vec![WxString::from_utf8_range(b"old")?]];
    let mut conv = Convert {
        fail_input: true,
        ..Default::default()
    };
    assert_eq!(
        auto_decode_csv(&input, &mut data, &mut conv),
        Err(Error::Alloc)
    );
    assert_eq!(
        data.first().and_then(|r| r.first()).map(WxString::units),
        Some(&[111, 108, 100][..])
    );
    let mut conv = Convert {
        fail_cell: Some(1),
        ..Default::default()
    };
    assert_eq!(
        auto_decode_csv(&input, &mut data, &mut conv),
        Err(Error::Alloc)
    );
    assert_eq!(data.len(), 1);
    assert_eq!(data.first().map(Vec::len), Some(2));
    assert_eq!(
        data.first().and_then(|r| r.first()).map(WxString::units),
        Some(&[97][..])
    );
    assert!(data
        .first()
        .and_then(|r| r.get(1))
        .is_some_and(WxString::is_empty));
    Ok(())
}
#[test]
fn allocation_size_overflow_is_typed() {
    let mut values: Vec<u64> = Vec::new();
    assert_eq!(reserve(&mut values, usize::MAX), Err(Error::Alloc));
}
#[derive(Default)]
struct ShortWrites(Vec<Vec<u8>>);
impl OutputStream for ShortWrites {
    fn write(&mut self, bytes: &[u8]) -> Result<()> {
        let mut b = Vec::new();
        reserve(&mut b, bytes.len())?;
        b.extend_from_slice(bytes);
        reserve(&mut self.0, 1)?;
        self.0.push(b);
        Ok(())
    }
}
#[test]
fn writer_keeps_stream_borrow_and_writes_each_row_once() -> Result<()> {
    let mut stream = ShortWrites::default();
    let mut conv = Convert::default();
    {
        let mut writer = CsvWriter::new(&mut stream)?;
        writer.set_escape(&WxString::from_utf8_range(b"x\"")?)?;
        writer.write_lines(
            &[vec![WxString::from_utf8_range(b"a\"b")?], vec![]],
            &mut conv,
        )?;
    }
    assert_eq!(stream.0, vec![b"\"ax\"\"b\"\n".to_vec(), b"\n".to_vec()]);
    Ok(())
}

#[derive(Default)]
struct Script {
    calls: Rc<RefCell<Vec<&'static str>>>,
    ok: bool,
    eof: VecDeque<bool>,
    lines: VecDeque<WxString>,
    length: i64,
    seek: i64,
    all: bool,
    reads: VecDeque<Vec<u8>>,
}
impl Script {
    fn call(&self, name: &'static str) {
        self.calls.borrow_mut().push(name);
    }
}
impl Drop for Script {
    fn drop(&mut self) {
        self.call("close");
    }
}
impl InputFile for Script {
    fn is_ok(&mut self) -> Result<bool> {
        self.call("is_ok");
        Ok(self.ok)
    }
    fn eof(&mut self) -> Result<bool> {
        self.call("eof");
        self.eof.pop_front().ok_or(Error::HostContract)
    }
    fn length(&mut self) -> Result<i64> {
        self.call("length");
        Ok(self.length)
    }
    fn seek_start(&mut self, offset: i64) -> Result<i64> {
        self.call("seek");
        assert_eq!(offset, -1);
        Ok(self.seek)
    }
    fn read(&mut self, b: &mut [u8]) -> Result<usize> {
        self.call("read");
        let value = self.reads.pop_front().ok_or(Error::HostContract)?;
        let dest = b.get_mut(..value.len()).ok_or(Error::HostContract)?;
        dest.copy_from_slice(&value);
        Ok(value.len())
    }
    fn read_all(&mut self, b: &mut [u8]) -> Result<bool> {
        self.call("read_all");
        b.fill(65);
        Ok(self.all)
    }
    fn read_line(&mut self) -> Result<WxString> {
        self.call("read_line");
        self.lines.pop_front().ok_or(Error::HostContract)
    }
    fn trim_left(&mut self, text: &WxString) -> Result<WxString> {
        self.call("trim");
        let first = text
            .units()
            .iter()
            .position(|&u| u != 32)
            .unwrap_or(text.len());
        Ok(WxString::from_units(
            text.units().get(first..).ok_or(Error::HostContract)?,
        )?)
    }
}
struct Host {
    file: Option<Script>,
    calls: Rc<RefCell<Vec<&'static str>>>,
}
impl FileHost for Host {
    type File = Script;
    fn open(&mut self, _: &WxString, quiet: bool) -> Result<Script> {
        self.calls
            .borrow_mut()
            .push(if quiet { "open_quiet" } else { "open" });
        self.file.take().ok_or(Error::HostContract)
    }
    fn hash_to_string(&mut self, _: &Hash128) -> Result<WxString> {
        self.calls.borrow_mut().push("to_string");
        Ok(WxString::new())
    }
}
fn host(mut file: Script) -> Host {
    let calls = Rc::new(RefCell::new(Vec::new()));
    file.calls = Rc::clone(&calls);
    Host {
        file: Some(file),
        calls,
    }
}
#[test]
fn prefix_skips_only_empty_lines_then_trims_and_tests_eof_first() -> Result<()> {
    let mut h = host(Script {
        ok: true,
        eof: VecDeque::from(vec![false, false, false]),
        lines: VecDeque::from(vec![WxString::new(), WxString::from_utf8_range(b" a")?]),
        calls: Rc::new(RefCell::new(Vec::new())),
        length: 0,
        seek: 0,
        all: false,
        reads: VecDeque::new(),
    });
    assert!(file_starts_with_prefix(
        &mut h,
        &WxString::new(),
        &WxString::from_utf8_range(b"a")?,
        true
    )?);
    assert_eq!(
        *h.calls.borrow(),
        vec![
            "open_quiet",
            "is_ok",
            "eof",
            "read_line",
            "eof",
            "read_line",
            "trim",
            "eof",
            "close"
        ]
    );
    Ok(())
}
#[test]
fn binary_header_wraps_offset_and_continues_after_minus_one_seek() -> Result<()> {
    let mut h = host(Script {
        ok: true,
        eof: VecDeque::from(vec![false]),
        length: 0,
        seek: -1,
        all: true,
        calls: Rc::new(RefCell::new(Vec::new())),
        lines: VecDeque::new(),
        reads: VecDeque::new(),
    });
    assert!(file_has_binary_header(
        &mut h,
        &WxString::new(),
        b"A",
        u64::MAX
    )?);
    assert_eq!(
        *h.calls.borrow(),
        vec![
            "open_quiet",
            "is_ok",
            "eof",
            "length",
            "seek",
            "read_all",
            "close"
        ]
    );
    let mut h = host(Script {
        ok: true,
        eof: VecDeque::from(vec![false]),
        length: 0,
        seek: 0,
        all: true,
        calls: Rc::new(RefCell::new(Vec::new())),
        lines: VecDeque::new(),
        reads: VecDeque::new(),
    });
    assert!(!file_has_binary_header(
        &mut h,
        &WxString::new(),
        b"A",
        u64::MAX
    )?);
    assert_eq!(
        *h.calls.borrow(),
        vec!["open_quiet", "is_ok", "eof", "length", "seek", "close"]
    );
    Ok(())
}
#[test]
fn hash_stops_at_zero_read_even_without_eof_and_formats_before_close() -> Result<()> {
    let mut h = host(Script {
        ok: true,
        eof: VecDeque::from(vec![false, false]),
        reads: VecDeque::from(vec![vec![1, 2, 3], vec![]]),
        calls: Rc::new(RefCell::new(Vec::new())),
        lines: VecDeque::new(),
        length: 0,
        seek: 0,
        all: false,
    });
    assert!(file_hash_mmh3(&mut h, &WxString::new())?.is_some());
    assert_eq!(
        *h.calls.borrow(),
        vec![
            "open",
            "is_ok",
            "eof",
            "read",
            "eof",
            "read",
            "to_string",
            "close"
        ]
    );
    Ok(())
}
