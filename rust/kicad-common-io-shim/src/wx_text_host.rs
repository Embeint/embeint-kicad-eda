// SPDX-License-Identifier: GPL-3.0-or-later
// wxTextInputStream / wxConvAuto compatibility, derived from wxWidgets 3.2.4
// and 3.2.9 src/common/{txtstrm,convauto,strconv,stream}.cpp.
// Copyright (c) Guilhem Lavaux; (c) 2006 Vadim Zeitlin;
// conversion helpers: Copyright (c) 1999 Ove Kaaven,
// Robert Roebling, Vaclav Slavik, 2000-2003 Vadim Zeitlin, 2004 Ryan Norton,
// Fredrik Roubert. wxWindows Library Licence 3.1 permits GPL distribution.
// See WX-LICENSE.txt. This is the native test host, not another owned unit.
use kicad_io::common_io::Result;
use kicad_map_helpers::wx_string::WxString;
use std::collections::VecDeque;

#[derive(Clone, Copy)]
enum Encoding {
    Unknown,
    Utf8 { forced: bool },
    Latin1,
    Utf16 { little: bool },
    Utf32 { little: bool },
}

/// The converter persists across characters and lines. In particular, a later
/// UTF8 failure changes only future conversion attempts, never earlier output.
pub(super) struct TextInput {
    encoding: Encoding,
    skip_bom: usize,
    last_bytes: Vec<u8>,
    valid_begin: usize,
    pushback: VecDeque<u8>,
}
impl Default for TextInput {
    fn default() -> Self {
        Self {
            encoding: Encoding::Unknown,
            skip_bom: 0,
            last_bytes: Vec::new(),
            valid_begin: 0,
            pushback: VecDeque::new(),
        }
    }
}

fn utf8_len(lead: u8) -> usize {
    match lead {
        0..=0x7F => 1,
        0xC2..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF4 => 4,
        _ => 0,
    }
}
fn incomplete_utf8(bytes: &[u8]) -> bool {
    let Some(&first) = bytes.first() else {
        return false;
    };
    let length = utf8_len(first);
    length > bytes.len() && bytes.iter().skip(1).all(|b| b & 0xC0 == 0x80)
}

impl TextInput {
    // wxConvAuto::DetectBOM is called on progressively longer prefixes. An
    // incomplete possible BOM is not Latin1, even if EOF arrives next.
    fn detect(&mut self, bytes: &[u8]) -> bool {
        let (encoding, skip) = match bytes.len() {
            0 => return false,
            1 if matches!(bytes[0], 0 | 0xFF | 0xFE | 0xEF) => return false,
            2 | 3 => {
                if bytes.starts_with(&[0xEF, 0xBB]) {
                    if bytes.len() == 2 {
                        return false;
                    }
                    if bytes[2] == 0xBF {
                        (Encoding::Utf8 { forced: true }, 3)
                    } else {
                        (Encoding::Utf8 { forced: false }, 0)
                    }
                } else if bytes.starts_with(&[0xFE, 0xFF]) {
                    (Encoding::Utf16 { little: false }, 2)
                } else if bytes.starts_with(&[0xFF, 0xFE]) {
                    if bytes.len() != 3 || bytes[2] == 0 {
                        return false;
                    }
                    (Encoding::Utf16 { little: true }, 2)
                } else if bytes.starts_with(&[0, 0]) {
                    if bytes.len() != 3 || bytes[2] == 0xFE {
                        return false;
                    }
                    (Encoding::Utf8 { forced: false }, 0)
                } else {
                    (Encoding::Utf8 { forced: false }, 0)
                }
            }
            _ if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) => (Encoding::Utf8 { forced: true }, 3),
            _ if bytes.starts_with(&[0, 0, 0xFE, 0xFF]) => (Encoding::Utf32 { little: false }, 4),
            _ if bytes.starts_with(&[0xFF, 0xFE, 0, 0]) => (Encoding::Utf32 { little: true }, 4),
            _ if bytes.starts_with(&[0xFE, 0xFF]) => (Encoding::Utf16 { little: false }, 2),
            _ if bytes.starts_with(&[0xFF, 0xFE]) => (Encoding::Utf16 { little: true }, 2),
            _ => (Encoding::Utf8 { forced: false }, 0),
        };
        self.encoding = encoding;
        self.skip_bom = skip;
        true
    }

    /// One real ToWChar attempt, including permanent fallback selection and
    /// consuming a recognized BOM only after conversion succeeds.
    fn convert(&mut self, input: &[u8]) -> Result<Option<Vec<i32>>> {
        if matches!(self.encoding, Encoding::Unknown) && !self.detect(input) {
            return Ok(None);
        }
        let bytes = input.get(self.skip_bom..).unwrap_or_default();
        if bytes.is_empty() {
            return Ok(None);
        }
        let out = match self.encoding {
            Encoding::Unknown => return Ok(None),
            Encoding::Latin1 => Some(bytes.iter().map(|&b| i32::from(b)).collect()),
            Encoding::Utf8 { forced } => {
                let decoded = WxString::from_utf8_range(bytes)?;
                if !decoded.is_empty() {
                    Some(decoded.units().to_vec())
                } else if !forced {
                    // wxConvAuto delays fallback for a truncated valid prefix,
                    // including up to two leading NULs considered during BOM detection.
                    let nulls = if bytes.len() >= 2 && bytes[0] == 0 {
                        if bytes[1] == 0 {
                            2
                        } else {
                            1
                        }
                    } else {
                        0
                    };
                    if bytes.len() < nulls + 4 && incomplete_utf8(&bytes[nulls..]) {
                        return Ok(None);
                    }
                    self.encoding = Encoding::Latin1;
                    Some(bytes.iter().map(|&b| i32::from(b)).collect())
                } else {
                    None
                }
            }
            Encoding::Utf16 { little } => {
                if bytes.len() % 2 != 0 {
                    return Ok(None);
                }
                let words: Vec<u16> = bytes
                    .chunks_exact(2)
                    .map(|c| {
                        if little {
                            u16::from_le_bytes([c[0], c[1]])
                        } else {
                            u16::from_be_bytes([c[0], c[1]])
                        }
                    })
                    .collect();
                let mut out = Vec::new();
                let mut i = 0;
                while let Some(&word) = words.get(i) {
                    i += 1;
                    if (0xD800..=0xDFFF).contains(&word) {
                        let Some(&low) = words.get(i).filter(|&&v| (0xDC00..=0xDFFF).contains(&v))
                        else {
                            return Ok(None);
                        };
                        i += 1;
                        // wxDecodeSurrogate checks the second word's range,
                        // and treats *any* first surrogate as the high word.
                        out.push(((i32::from(word) - 0xD7C0) << 10) + i32::from(low) - 0xDC00);
                    } else {
                        out.push(i32::from(word));
                    }
                }
                Some(out)
            }
            Encoding::Utf32 { little } => {
                if bytes.len() % 4 != 0 {
                    return Ok(None);
                }
                Some(
                    bytes
                        .chunks_exact(4)
                        .map(|c| {
                            let c = [c[0], c[1], c[2], c[3]];
                            if little {
                                i32::from_le_bytes(c)
                            } else {
                                i32::from_be_bytes(c)
                            }
                        })
                        .collect(),
                )
            }
        };
        if out.is_some() {
            self.skip_bom = 0;
        }
        Ok(out)
    }

    fn get_char(
        &mut self,
        bytes: &[u8],
        pos: &mut u64,
        eof: &mut bool,
        error: &mut bool,
    ) -> Result<i32> {
        let consumed = self.valid_begin.min(self.last_bytes.len());
        self.last_bytes.drain(..consumed);
        let mut length = 0;
        // wxTextInputStream uses a ten-byte buffer and retries from one byte
        // when detection/fallback converted more than one character at once.
        while length < 10 {
            if length >= self.last_bytes.len() {
                let next = self.pushback.pop_front().or_else(|| {
                    let next = bytes.get(*pos as usize).copied();
                    if next.is_some() {
                        *pos += 1;
                    }
                    next
                });
                let Some(next) = next else {
                    *eof = true;
                    *error = false;
                    return Ok(0);
                };
                self.last_bytes.push(next);
            }
            length += 1;
            let attempt = self.last_bytes[..length].to_vec();
            if let Some(out) = self.convert(&attempt)? {
                if out.len() == 1 {
                    self.valid_begin = length;
                    return Ok(out[0]);
                }
                length = 0;
            }
        }
        self.valid_begin = 0;
        Ok(0)
    }

    pub(super) fn read_line(
        &mut self,
        bytes: &[u8],
        pos: &mut u64,
        eof: &mut bool,
        error: &mut bool,
    ) -> Result<WxString> {
        let mut line = Vec::new();
        loop {
            let ch = self.get_char(bytes, pos, eof, error)?;
            // ReadLine checks stream EOF before checking the returned NUL.
            if *eof {
                break;
            }
            if ch == 0 {
                *error = true;
                break;
            }
            if ch == 10 {
                break;
            }
            if ch == 13 {
                let next = self.get_char(bytes, pos, eof, error)?;
                if next != 0 && next != 10 {
                    // UngetLast returns *all* valid bytes, including any ahead
                    // of the decoded character, and resets the decoder buffer.
                    if !*error || *eof {
                        self.pushback = self
                            .last_bytes
                            .iter()
                            .copied()
                            .chain(self.pushback.drain(..))
                            .collect();
                        *eof = false;
                        *error = false;
                    }
                    self.last_bytes.clear();
                    self.valid_begin = 0;
                }
                break;
            }
            line.push(ch);
        }
        Ok(WxString::from_units(&line)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_invalid_bytes_do_not_redecode_an_earlier_line() -> Result<()> {
        let mut text = TextInput::default();
        let (mut pos, mut eof, mut error) = (0, false, false);
        let bytes = b"\xc3\xa9\n\xff\xc3\xa9\n";
        assert_eq!(
            text.read_line(bytes, &mut pos, &mut eof, &mut error)?
                .units(),
            &[233]
        );
        assert_eq!(
            text.read_line(bytes, &mut pos, &mut eof, &mut error)?
                .units(),
            &[255, 195, 169]
        );
        assert!(!eof && !error);
        Ok(())
    }

    #[test]
    fn cr_ungets_raw_bytes_and_keeps_changed_converter_state() -> Result<()> {
        let mut text = TextInput::default();
        let (mut pos, mut eof, mut error) = (0, false, false);
        let bytes = b"a\r\xff\xc3\xa9\n";
        assert_eq!(
            text.read_line(bytes, &mut pos, &mut eof, &mut error)?
                .units(),
            &[97]
        );
        assert_eq!(
            text.read_line(bytes, &mut pos, &mut eof, &mut error)?
                .units(),
            &[255, 195, 169]
        );
        Ok(())
    }

    #[test]
    fn bom_forces_utf8_and_incomplete_bom_is_not_latin1() -> Result<()> {
        for (bytes, expected) in [
            (&b"\xef\xbb\xbf\x61\xff\n"[..], &[97][..]),
            (&b"\xef\xbb"[..], &[][..]),
        ] {
            let mut text = TextInput::default();
            let (mut pos, mut eof, mut error) = (0, false, false);
            assert_eq!(
                text.read_line(bytes, &mut pos, &mut eof, &mut error)?
                    .units(),
                expected
            );
            assert!(eof && !error);
        }
        Ok(())
    }

    #[test]
    fn nul_ends_the_line_with_read_error_then_eof_replaces_error() -> Result<()> {
        let mut text = TextInput::default();
        let (mut pos, mut eof, mut error) = (0, false, false);
        assert!(text
            .read_line(b"\0a", &mut pos, &mut eof, &mut error)?
            .is_empty());
        assert!(!eof && error);
        assert_eq!(
            text.read_line(b"\0a", &mut pos, &mut eof, &mut error)?
                .units(),
            &[97]
        );
        assert!(eof && !error);
        Ok(())
    }
}
