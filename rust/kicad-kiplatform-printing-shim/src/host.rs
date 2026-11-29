// SPDX-License-Identifier: GPL-3.0-or-later
//! Recording hosts, the Rust counterparts of the bodies in
//! `port/oracle/reference/kiplatform_printing_probe.cpp`: a translator that returns one fixed
//! translation for any message id and records the ids it is asked for, and a `PrintPDF` body
//! that records its arguments and returns a fixed result.

use kicad_kiplatform::printing::{Msgid, PrintResult, PrintingError, PrintingPlatform, Translate};
use kicad_map_helpers::{WxError, WxString};

/// `_()` bound to a recording translator.
pub struct RecordingTranslations {
    /// The message ids requested, in order.
    pub msgids: Vec<&'static str>,
    translation: WxString,
}

impl RecordingTranslations {
    /// A translator answering every message id with `translation`.
    pub fn new(translation: WxString) -> Self {
        Self {
            msgids: Vec::new(),
            translation,
        }
    }
}

impl Translate for RecordingTranslations {
    fn get_translation(&mut self, msgid: Msgid) -> Result<WxString, WxError> {
        self.msgids.push(msgid.as_str());
        self.translation.try_clone()
    }
}

/// A `PrintPDF` body recording what it receives.
pub struct RecordingPrinting {
    /// Calls received.
    pub calls: u32,
    /// The last `aFile` bytes received.
    pub file: Vec<u8>,
    /// The last `aCurrentPage` received.
    pub current_page: i32,
    returned: PrintResult,
}

impl RecordingPrinting {
    /// A body returning `returned`.
    pub fn new(returned: PrintResult) -> Self {
        Self {
            calls: 0,
            file: Vec::new(),
            current_page: 0,
            returned,
        }
    }
}

impl PrintingPlatform for RecordingPrinting {
    type PrintData = ();
    type Error = PrintingError;

    fn print_pdf(&mut self, file: &[u8], current_page: i32) -> Result<PrintResult, PrintingError> {
        self.calls += 1;
        self.file = file.to_vec();
        self.current_page = current_page;
        Ok(self.returned)
    }

    fn reset_print_to_file_path(&mut self, _data: &mut ()) -> Result<(), PrintingError> {
        Ok(())
    }
}
