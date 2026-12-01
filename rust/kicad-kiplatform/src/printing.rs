// SPDX-License-Identifier: GPL-3.0-or-later
//! `KIPLATFORM::PRINTING` from `libs/kiplatform/include/printing.h` (unit
//! [`crate::PRINTING_UNIT`]).
//!
//! Ported from the header: the `PRINTING_TRACE` trace mask, the [`PrintResult`] enumerators,
//! the inline [`print_result_to_string`] and the default argument `aCurrentPage = 0` of
//! `PrintPDF` ([`PrintingPlatform::print_pdf_without_current_page`]). `PrintPDF` and
//! `ResetPrintToFilePath` are the host boundary [`PrintingPlatform`]; their Linux bodies,
//! `libs/kiplatform/os/unix/printing.cpp` ([`crate::owners::OS_UNIX_UI`]), are ported in
//! `kicad_kiplatform_unix` (`UnixPlatform`), which this crate cannot depend on. [`UnixPrinting`]
//! is this crate's stand-in for them and defers both with a typed [`PrintingError::Unported`].
//!
//! `_()` in the inline body is `wxGetTranslation`, which depends on the translations the host
//! has loaded; it is the [`Translate`] boundary. [`Untranslated`] is the state with no
//! `wxTranslations` object, in which `wxGetTranslation` returns its argument.

use core::marker::PhantomData;

use alloc::vec::Vec;
use kicad_map_helpers::{WChar, WxError, WxString};

/// `#define PRINTING_TRACE "KICAD_PRINT"`, the wxLogTrace mask of the printing bodies.
pub const PRINTING_TRACE: &str = "KICAD_PRINT";

/// `enum class KIPLATFORM::PRINTING::PRINT_RESULT`.
///
/// A scoped enumeration has the fixed underlying type `int`, so every `int` is a value of the
/// type (`static_cast<PRINT_RESULT>( anInt )` is well defined), not only the seven named
/// enumerators. The value is therefore kept as its `int`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PrintResult(i32);

impl PrintResult {
    /// `PRINT_RESULT::OK = 0`.
    pub const OK: Self = Self(0);
    /// `PRINT_RESULT::CANCELLED`.
    pub const CANCELLED: Self = Self(1);
    /// `PRINT_RESULT::FILE_NOT_FOUND`.
    pub const FILE_NOT_FOUND: Self = Self(2);
    /// `PRINT_RESULT::FAILED_TO_LOAD`.
    pub const FAILED_TO_LOAD: Self = Self(3);
    /// `PRINT_RESULT::FAILED_TO_PRINT`.
    pub const FAILED_TO_PRINT: Self = Self(4);
    /// `PRINT_RESULT::UNSUPPORTED`.
    pub const UNSUPPORTED: Self = Self(5);
    /// `PRINT_RESULT::UNKNOWN_ERROR`.
    pub const UNKNOWN_ERROR: Self = Self(6);

    /// The enumerators in declaration order, with their names.
    pub const ENUMERATORS: [(&'static str, Self); 7] = [
        ("OK", Self::OK),
        ("CANCELLED", Self::CANCELLED),
        ("FILE_NOT_FOUND", Self::FILE_NOT_FOUND),
        ("FAILED_TO_LOAD", Self::FAILED_TO_LOAD),
        ("FAILED_TO_PRINT", Self::FAILED_TO_PRINT),
        ("UNSUPPORTED", Self::UNSUPPORTED),
        ("UNKNOWN_ERROR", Self::UNKNOWN_ERROR),
    ];

    /// `static_cast<PRINT_RESULT>( aValue )`.
    pub const fn from_value(value: i32) -> Self {
        Self(value)
    }

    /// `static_cast<int>( aResult )`.
    pub const fn value(self) -> i32 {
        self.0
    }
}

/// A message id the header passes to `_()`: a narrow ASCII string literal.
///
/// They are created only from the ASCII literals of pinned headers: this module's, and other
/// headers' `_()` literals through [`Msgid::new`] (`include/stroke_params.h`'s style labels).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Msgid(&'static str);

impl Msgid {
    /// The message id of `_( text )` for another header's literal (`text` is ASCII, as every
    /// KiCad message id is).
    pub const fn new(text: &'static str) -> Self {
        Self(text)
    }

    /// The literal's text.
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

/// `_( "Success" )`.
pub const MSGID_SUCCESS: Msgid = Msgid("Success");
/// `_( "Cancelled" )`.
pub const MSGID_CANCELLED: Msgid = Msgid("Cancelled");
/// `_( "File not found" )`.
pub const MSGID_FILE_NOT_FOUND: Msgid = Msgid("File not found");
/// `_( "Failed to load PDF" )`.
pub const MSGID_FAILED_TO_LOAD: Msgid = Msgid("Failed to load PDF");
/// `_( "Failed to print" )`.
pub const MSGID_FAILED_TO_PRINT: Msgid = Msgid("Failed to print");
/// `_( "Unsupported" )`.
pub const MSGID_UNSUPPORTED: Msgid = Msgid("Unsupported");
/// `_( "Unknown error" )`.
pub const MSGID_UNKNOWN_ERROR: Msgid = Msgid("Unknown error");

/// `_( aMsgid )`, i.e. `wxGetTranslation( aMsgid )` with the default (empty) domain and
/// context, implemented by the host that owns the loaded translations.
pub trait Translate {
    /// The translation of `msgid`, or the untranslated text when no loaded catalogue has
    /// one. The only failure is a refused string allocation.
    fn get_translation(&mut self, msgid: Msgid) -> Result<WxString, WxError>;
}

/// No `wxTranslations` object is installed (no `wxLocale` or `wxTranslations::Set`), the
/// state of a program that never selects a language. `wxGetTranslation` then returns
/// `wxTranslations::GetUntranslatedString( aMsgid )`, the message id itself. The narrow
/// literal is converted by `wxString( const char* )`; every message id is ASCII, which each
/// libc locale converts one unit per byte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Untranslated;

impl Translate for Untranslated {
    fn get_translation(&mut self, msgid: Msgid) -> Result<WxString, WxError> {
        let units: Vec<WChar> = msgid.as_str().bytes().map(WChar::from).collect();
        WxString::from_units(&units)
    }
}

/// `inline const wxString PrintResultToString( PRINT_RESULT aResult )`.
///
/// Each named result selects its message; every other value, `UNKNOWN_ERROR` included, takes
/// the `default` label. The message is translated through `translations` and the result is
/// that translation, copied into the returned `wxString`.
pub fn print_result_to_string<T: Translate + ?Sized>(
    result: PrintResult,
    translations: &mut T,
) -> Result<WxString, WxError> {
    let msgid = match result {
        PrintResult::OK => MSGID_SUCCESS,
        PrintResult::CANCELLED => MSGID_CANCELLED,
        PrintResult::FILE_NOT_FOUND => MSGID_FILE_NOT_FOUND,
        PrintResult::FAILED_TO_LOAD => MSGID_FAILED_TO_LOAD,
        PrintResult::FAILED_TO_PRINT => MSGID_FAILED_TO_PRINT,
        PrintResult::UNSUPPORTED => MSGID_UNSUPPORTED,
        _ => MSGID_UNKNOWN_ERROR,
    };
    translations.get_translation(msgid)
}

/// A platform printing function that this port cannot run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrintingError {
    /// The body is owned by `unit`, which is not ported yet.
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}

/// The `KIPLATFORM::PRINTING` functions declared in `printing.h`, implemented per platform.
pub trait PrintingPlatform {
    /// Host handle for a `wxPrintData`.
    type PrintData;
    /// Why a call did not complete (a deferral, a refused allocation or a host failure).
    type Error;

    /// `PRINT_RESULT PrintPDF( const std::string& aFile, int aCurrentPage )`. `file` is the
    /// `std::string`'s bytes.
    fn print_pdf(&mut self, file: &[u8], current_page: i32) -> Result<PrintResult, Self::Error>;

    /// `PrintPDF( aFile )`: the default argument `aCurrentPage = 0` (no current page).
    fn print_pdf_without_current_page(&mut self, file: &[u8]) -> Result<PrintResult, Self::Error> {
        self.print_pdf(file, 0)
    }

    /// `void ResetPrintToFilePath( wxPrintData& aData )`.
    fn reset_print_to_file_path(&mut self, data: &mut Self::PrintData) -> Result<(), Self::Error>;
}

/// A stand-in for the Linux bodies, `libs/kiplatform/os/unix/printing.cpp`, owned by
/// [`crate::owners::OS_UNIX_UI`] and ported in `kicad_kiplatform_unix`. This crate does not
/// contain them, so both defer. `D` is the host's `wxPrintData` handle.
pub struct UnixPrinting<D> {
    print_data: PhantomData<fn(&mut D)>,
}

impl<D> UnixPrinting<D> {
    /// The Unix printing functions.
    pub const fn new() -> Self {
        Self {
            print_data: PhantomData,
        }
    }
}

impl<D> Default for UnixPrinting<D> {
    fn default() -> Self {
        Self::new()
    }
}

impl<D> PrintingPlatform for UnixPrinting<D> {
    type PrintData = D;
    type Error = PrintingError;

    fn print_pdf(
        &mut self,
        _file: &[u8],
        _current_page: i32,
    ) -> Result<PrintResult, PrintingError> {
        // UNPORTED(libs.kiplatform.os.unix.application.ui.p001): KIPLATFORM::PRINTING::PrintPDF
        Err(PrintingError::Unported {
            upstream: "KIPLATFORM::PRINTING::PrintPDF",
            unit: crate::owners::OS_UNIX_UI,
        })
    }

    fn reset_print_to_file_path(&mut self, _data: &mut D) -> Result<(), PrintingError> {
        // UNPORTED(libs.kiplatform.os.unix.application.ui.p001): KIPLATFORM::PRINTING::ResetPrintToFilePath
        Err(PrintingError::Unported {
            upstream: "KIPLATFORM::PRINTING::ResetPrintToFilePath",
            unit: crate::owners::OS_UNIX_UI,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MSGIDS: [Msgid; 7] = [
        MSGID_SUCCESS,
        MSGID_CANCELLED,
        MSGID_FILE_NOT_FOUND,
        MSGID_FAILED_TO_LOAD,
        MSGID_FAILED_TO_PRINT,
        MSGID_UNSUPPORTED,
        MSGID_UNKNOWN_ERROR,
    ];

    #[test]
    fn enumerators_count_from_zero_in_declaration_order() {
        for (index, (_, result)) in PrintResult::ENUMERATORS.iter().enumerate() {
            assert_eq!(usize::try_from(result.value()).ok(), Some(index));
        }
    }

    #[test]
    fn every_message_id_is_ascii() {
        assert!(MSGIDS.iter().all(|m| m.as_str().is_ascii()));
    }

    #[test]
    fn untranslated_results_select_the_message_and_others_are_unknown() -> Result<(), WxError> {
        for (index, (_, result)) in PrintResult::ENUMERATORS.iter().enumerate() {
            let text = print_result_to_string(*result, &mut Untranslated)?;
            let expected: Vec<WChar> = MSGIDS[index].as_str().bytes().map(WChar::from).collect();
            assert_eq!(text.units(), expected.as_slice());
        }
        for value in [i32::MIN, -1, 7, 8, i32::MAX] {
            let text = print_result_to_string(PrintResult::from_value(value), &mut Untranslated)?;
            let expected: Vec<WChar> = "Unknown error".bytes().map(WChar::from).collect();
            assert_eq!(text.units(), expected.as_slice());
        }
        Ok(())
    }

    #[test]
    fn unix_bodies_defer_to_their_owner() {
        let mut unix = UnixPrinting::<()>::new();
        let owner = crate::owners::OS_UNIX_UI;
        assert_eq!(
            unix.print_pdf_without_current_page(b"a.pdf"),
            Err(PrintingError::Unported {
                upstream: "KIPLATFORM::PRINTING::PrintPDF",
                unit: owner
            })
        );
        assert_eq!(
            unix.reset_print_to_file_path(&mut ()),
            Err(PrintingError::Unported {
                upstream: "KIPLATFORM::PRINTING::ResetPrintToFilePath",
                unit: owner
            })
        );
    }
}
