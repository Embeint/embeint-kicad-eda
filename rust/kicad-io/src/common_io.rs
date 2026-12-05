// SPDX-License-Identifier: GPL-3.0-or-later
//! All seven bodies of common/io/{csv,io_utils}.cpp at the port pin.
//!
//! wxOutputStream is a byte stream, not std::ostream (there is no sentry, locale
//! facet or retry on a partial write). File and text-stream services are explicit
//! host objects. Their EOF, errors and seek return values must be preserved by
//! the host, rather than inferred by these bodies from a file's length.

use alloc::vec::Vec;
use kicad_hash::{Hash128, Mmh3Error, Mmh3Hash};
use kicad_map_helpers::wx_string::{WChar, WxError, WxString};

pub const UNIT: &str = "common.io.application.ui.p001";
pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Alloc,
    HostContract,
    Hash(Mmh3Error),
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}
impl From<WxError> for Error {
    fn from(_: WxError) -> Self {
        Self::Alloc
    }
}
impl From<Mmh3Error> for Error {
    fn from(e: Mmh3Error) -> Self {
        Self::Hash(e)
    }
}
pub(crate) fn reserve<T>(v: &mut Vec<T>, additional: usize) -> Result<()> {
    v.try_reserve(additional).map_err(|_| Error::Alloc)
}

/// A borrowed wxOutputStream. Write updates the host's LastWrite/error state;
/// the CSV writer ignores that state and continues with the next row.
pub trait OutputStream {
    fn write(&mut self, bytes: &[u8]) -> Result<()>;
}

/// Locale-dependent ToStdString and explicit-length FromUTF8(std::string).
/// This is a host converter just as the accepted Unix wx boundary is. Failed
/// conversions return an empty value; allocation/host failures remain errors.
pub trait CsvConversions {
    fn to_std_string(&mut self, text: &WxString) -> Result<Vec<u8>>;
    fn decode_utf8_range(&mut self, bytes: &[u8]) -> Result<WxString>;
    fn utf8_string(&mut self, units: &[WChar]) -> Result<Vec<u8>>;
}

/// CSV_WRITER retains an exclusive borrow of the supplied stream. Setters are
/// the two trivial inline header members co-ported to exercise the source bodies.
pub struct CsvWriter<'a, S: OutputStream + ?Sized> {
    stream: &'a mut S,
    delimiter: WxString,
    escape: WxString,
}
impl<'a, S: OutputStream + ?Sized> CsvWriter<'a, S> {
    pub fn new(stream: &'a mut S) -> Result<Self> {
        Ok(Self {
            stream,
            delimiter: WxString::from_units(&[44])?,
            escape: WxString::new(),
        })
    }
    pub fn set_delimiter(&mut self, delimiter: &WxString) -> Result<()> {
        self.delimiter = delimiter.try_clone()?;
        Ok(())
    }
    pub fn set_escape(&mut self, escape: &WxString) -> Result<()> {
        self.escape = escape.try_clone()?;
        Ok(())
    }
    pub fn write_line<C: CsvConversions>(&mut self, cols: &[WxString], conv: &mut C) -> Result<()> {
        let mut line = Vec::new();
        for (i, col) in cols.iter().enumerate() {
            // Replace all nonoverlapping original quotes. Replacement text is
            // never searched again, even when the escape contains a quote.
            if i > 0 {
                reserve(&mut line, self.delimiter.len())?;
                line.extend_from_slice(self.delimiter.units());
            }
            reserve(&mut line, 1)?;
            line.push(34);
            for &unit in col.units() {
                if unit == 34 {
                    if self.escape.is_empty() {
                        reserve(&mut line, 1)?;
                        line.push(34);
                    } else {
                        reserve(&mut line, self.escape.len())?;
                        line.extend_from_slice(self.escape.units());
                    }
                }
                reserve(&mut line, 1)?;
                line.push(unit);
            }
            reserve(&mut line, 1)?;
            line.push(34);
        }
        reserve(&mut line, 1)?;
        line.push(10);
        let bytes = conv.utf8_string(&line)?;
        self.stream.write(&bytes)
    }
    pub fn write_lines<C: CsvConversions>(
        &mut self,
        rows: &[Vec<WxString>],
        conv: &mut C,
    ) -> Result<()> {
        for row in rows {
            self.write_line(row, conv)?;
        }
        Ok(())
    }
}

pub fn auto_decode_csv<C: CsvConversions>(
    input: &WxString,
    data: &mut Vec<Vec<WxString>>,
    conv: &mut C,
) -> Result<bool> {
    let delimiter = if input.units().contains(&9) {
        b'\t'
    } else {
        b','
    };
    let bytes = conv.to_std_string(input)?;
    // Construction may throw: the caller's existing data is cleared only after
    // the document has been constructed, as in the C++ body.
    let document = crate::rapidcsv_compat::parse(&bytes, delimiter)?;
    data.clear();
    let columns = document.first().map_or(0, Vec::len);
    for row in document {
        let mut out = Vec::new();
        reserve(&mut out, columns)?;
        out.resize_with(columns, WxString::new);
        // emplace_back(colCount) precedes each conversion: preserve partial
        // output if a conversion reports an allocation or host failure.
        reserve(data, 1)?;
        data.push(out);
        let out = data.last_mut().ok_or(Error::HostContract)?;
        for (dest, source) in out.iter_mut().zip(row.iter()) {
            *dest = conv.decode_utf8_range(source)?;
        }
    }
    Ok(data.first().is_some_and(|row| !row.is_empty()))
}

pub const COMPOUND_FILE_HEADER: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

/// Services of one genuine wxFFileInputStream and its wxTextInputStream. The
/// host owns closing the stream. `length`/`seek` are signed wxFileOffset values.
pub trait InputFile {
    fn is_ok(&mut self) -> Result<bool>;
    fn eof(&mut self) -> Result<bool>;
    fn length(&mut self) -> Result<i64>;
    fn seek_start(&mut self, offset: i64) -> Result<i64>;
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize>;
    fn read_all(&mut self, buffer: &mut [u8]) -> Result<bool>;
    fn read_line(&mut self) -> Result<WxString>;
    fn trim_left(&mut self, text: &WxString) -> Result<WxString>;
}
pub trait FileHost {
    type File: InputFile;
    /// `quiet` is the scoped wxLogNull used only by the two probe bodies.
    fn open(&mut self, path: &WxString, quiet: bool) -> Result<Self::File>;
    /// HASH_128::ToString under the host's C++ locale (accepted kicad-hash).
    fn hash_to_string(&mut self, hash: &Hash128) -> Result<WxString>;
}

pub fn file_starts_with_prefix<H: FileHost>(
    host: &mut H,
    path: &WxString,
    prefix: &WxString,
    ignore_whitespace: bool,
) -> Result<bool> {
    let mut input = host.open(path, true)?;
    if input.is_ok()? && !input.eof()? {
        let mut line = input.read_line()?;
        if ignore_whitespace {
            // Do not trim the first line; test Eof before IsEmpty, including
            // when the previous line was nonempty.
            while !input.eof()? && line.is_empty() {
                line = input.read_line()?;
                line = input.trim_left(&line)?;
            }
        }
        return Ok(line.units().starts_with(prefix.units()));
    }
    Ok(false)
}

pub fn file_has_binary_header<H: FileHost>(
    host: &mut H,
    path: &WxString,
    header: &[u8],
    offset: u64,
) -> Result<bool> {
    let mut input = host.open(path, true)?;
    if input.is_ok()? && !input.eof()? {
        // The source performs size_t wrap, not a checked sum. A failed GetLength
        // becomes SIZE_MAX. SeekI's -1 is true, whereas a returned 0 is false.
        if (input.length()? as u64) < offset.wrapping_add(header.len() as u64) {
            return Ok(false);
        }
        if offset != 0 && input.seek_start(offset as i64)? == 0 {
            return Ok(false);
        }
        let mut parsed = Vec::new();
        reserve(&mut parsed, header.len())?;
        parsed.resize(header.len(), 0);
        if !input.read_all(&mut parsed)? {
            return Ok(false);
        }
        return Ok(parsed == header);
    }
    Ok(false)
}

pub fn file_hash_mmh3<H: FileHost>(host: &mut H, path: &WxString) -> Result<Option<WxString>> {
    let mut input = host.open(path, false)?;
    let mut hash = Mmh3Hash::with_seed(0x68AF835D);
    if input.is_ok()? {
        let mut buf = [0u8; 1024];
        while !input.eof()? {
            let count = input.read(&mut buf)?;
            if count > 0 {
                let bytes = buf.get(..count).ok_or(Error::HostContract)?;
                hash.add_data(bytes)?;
            } else {
                break;
            }
        }
        return Ok(Some(host.hash_to_string(&hash.digest()?)?));
    }
    Ok(None)
}

#[cfg(test)]
#[path = "common_io_tests.rs"]
mod tests;
