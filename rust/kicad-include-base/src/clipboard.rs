// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/clipboard.h`: `CLIPBOARD_MIME_DATA` and the clipboard functions, defined in
//! `common/clipboard.cpp` (unit [`CLIPBOARD_COMMON_UNIT`]). The header's bodies are the
//! struct's implicit default constructor and `AddPngToClipboardData`'s default argument
//! (`aFallbackImage = nullptr`), the provided method of [`ClipboardApi`]; [`Deferred`] defers
//! the full declarations.

use crate::host::{BitmapId, DataObjectId, ImageId};
use crate::{unported, Error, Result, CLIPBOARD_COMMON_UNIT};
use alloc::string::String;
use alloc::vec::Vec;
use kicad_map_helpers::wx_string::WxString;

/// `wxMemoryBuffer` (wx 3.2.4 `include/wx/buffer.h`): the data length and the allocated size
/// (`GetDataLen`, `GetBufSize`) and the data.
#[derive(Debug, PartialEq, Eq)]
pub struct WxMemoryBuffer {
    data: Vec<u8>,
    buf_size: usize,
}

impl WxMemoryBuffer {
    /// `wxMemoryBufferData::DefBufSize`.
    pub const DEF_BUF_SIZE: usize = 1024;

    /// `wxMemoryBuffer( size_t size = wxMemoryBufferData::DefBufSize )`: an empty buffer of
    /// `size` allocated bytes (allocated fallibly).
    pub fn new(size: usize) -> Result<Self> {
        let mut data = Vec::new();
        data.try_reserve_exact(size)
            .map_err(|_| Error::ResourceLimit {
                operation: "wxMemoryBuffer",
            })?;
        Ok(Self {
            data,
            buf_size: size,
        })
    }

    /// `GetDataLen()`.
    pub fn get_data_len(&self) -> usize {
        self.data.len()
    }

    /// `GetBufSize()`.
    pub fn get_buf_size(&self) -> usize {
        self.buf_size
    }

    /// `GetData()`: the first `GetDataLen()` bytes.
    pub fn data(&self) -> &[u8] {
        &self.data
    }
}

/// `CLIPBOARD_MIME_DATA`.
#[derive(Debug, PartialEq, Eq)]
pub struct ClipboardMimeData {
    pub mime_type: WxString,
    pub data: WxMemoryBuffer,
    /// Optional bitmap image to add to clipboard via wxBitmapDataObject.
    pub image: Option<BitmapId>,
}

impl ClipboardMimeData {
    /// The implicit default constructor: an empty `wxString`, a default `wxMemoryBuffer` and
    /// an empty `std::optional<wxBitmap>`.
    pub fn new() -> Result<Self> {
        Ok(Self {
            mime_type: WxString::default(),
            data: WxMemoryBuffer::new(WxMemoryBuffer::DEF_BUF_SIZE)?,
            image: None,
        })
    }
}

/// The functions `clipboard.h` declares.
pub trait ClipboardApi {
    /// `bool SaveClipboard( const std::string& aTextUTF8 )`.
    fn save_clipboard(&self, text_utf8: &str) -> Result<bool>;
    /// `bool SaveClipboard( const std::string& aTextUTF8, const
    /// std::vector<CLIPBOARD_MIME_DATA>& aMimeData )`.
    fn save_clipboard_mime(&self, text_utf8: &str, mime_data: &[ClipboardMimeData])
        -> Result<bool>;
    /// `bool SaveTabularDataToClipboard( const std::vector<std::vector<wxString>>& aData )`.
    fn save_tabular_data_to_clipboard(&self, data: &[Vec<WxString>]) -> Result<bool>;
    /// `bool GetTabularDataFromClipboard( std::vector<std::vector<wxString>>& aData )`.
    fn get_tabular_data_from_clipboard(&self, data: &mut Vec<Vec<WxString>>) -> Result<bool>;
    /// `std::string GetClipboardUTF8()`.
    fn get_clipboard_utf8(&self) -> Result<String>;
    /// `std::unique_ptr<wxBitmap> GetImageFromClipboard()`.
    fn get_image_from_clipboard(&self) -> Result<Option<BitmapId>>;
    /// `bool EncodeImageToPng( const wxImage& aImage, wxMemoryBuffer& aOutput )`.
    fn encode_image_to_png(&self, image: ImageId, output: &mut WxMemoryBuffer) -> Result<bool>;
    /// `bool AddPngToClipboardData( wxDataObjectComposite* aData, const wxMemoryBuffer&
    /// aPngData, const wxImage* aFallbackImage )`.
    fn add_png_to_clipboard_data_with(
        &self,
        data: Option<DataObjectId>,
        png_data: &WxMemoryBuffer,
        fallback_image: Option<ImageId>,
    ) -> Result<bool>;
    /// `bool AddTransparentImageToClipboardData( wxDataObjectComposite* aData, wxImage aImage )`.
    fn add_transparent_image_to_clipboard_data(
        &self,
        data: Option<DataObjectId>,
        image: ImageId,
    ) -> Result<bool>;

    /// `AddPngToClipboardData( aData, aPngData )`: `aFallbackImage = nullptr`.
    fn add_png_to_clipboard_data(
        &self,
        data: Option<DataObjectId>,
        png_data: &WxMemoryBuffer,
    ) -> Result<bool> {
        self.add_png_to_clipboard_data_with(data, png_data, None)
    }
}

/// The production functions: every body is in `common/clipboard.cpp`, deferred.
#[derive(Clone, Copy, Debug, Default)]
pub struct Deferred;

impl ClipboardApi for Deferred {
    fn save_clipboard(&self, _text_utf8: &str) -> Result<bool> {
        // UNPORTED(common.application.ui.p003): SaveClipboard
        unported("SaveClipboard(const std::string&)", CLIPBOARD_COMMON_UNIT)
    }
    fn save_clipboard_mime(
        &self,
        _text_utf8: &str,
        _mime_data: &[ClipboardMimeData],
    ) -> Result<bool> {
        // UNPORTED(common.application.ui.p003): SaveClipboard
        unported(
            "SaveClipboard(const std::string&, const std::vector<CLIPBOARD_MIME_DATA>&)",
            CLIPBOARD_COMMON_UNIT,
        )
    }
    fn save_tabular_data_to_clipboard(&self, _data: &[Vec<WxString>]) -> Result<bool> {
        // UNPORTED(common.application.ui.p003): SaveTabularDataToClipboard
        unported("SaveTabularDataToClipboard", CLIPBOARD_COMMON_UNIT)
    }
    fn get_tabular_data_from_clipboard(&self, _data: &mut Vec<Vec<WxString>>) -> Result<bool> {
        // UNPORTED(common.application.ui.p003): GetTabularDataFromClipboard
        unported("GetTabularDataFromClipboard", CLIPBOARD_COMMON_UNIT)
    }
    fn get_clipboard_utf8(&self) -> Result<String> {
        // UNPORTED(common.application.ui.p003): GetClipboardUTF8
        unported("GetClipboardUTF8", CLIPBOARD_COMMON_UNIT)
    }
    fn get_image_from_clipboard(&self) -> Result<Option<BitmapId>> {
        // UNPORTED(common.application.ui.p003): GetImageFromClipboard
        unported("GetImageFromClipboard", CLIPBOARD_COMMON_UNIT)
    }
    fn encode_image_to_png(&self, _image: ImageId, _output: &mut WxMemoryBuffer) -> Result<bool> {
        // UNPORTED(common.application.ui.p003): EncodeImageToPng
        unported("EncodeImageToPng", CLIPBOARD_COMMON_UNIT)
    }
    fn add_png_to_clipboard_data_with(
        &self,
        _data: Option<DataObjectId>,
        _png_data: &WxMemoryBuffer,
        _fallback_image: Option<ImageId>,
    ) -> Result<bool> {
        // UNPORTED(common.application.ui.p003): AddPngToClipboardData
        unported("AddPngToClipboardData", CLIPBOARD_COMMON_UNIT)
    }
    fn add_transparent_image_to_clipboard_data(
        &self,
        _data: Option<DataObjectId>,
        _image: ImageId,
    ) -> Result<bool> {
        // UNPORTED(common.application.ui.p003): AddTransparentImageToClipboardData
        unported("AddTransparentImageToClipboardData", CLIPBOARD_COMMON_UNIT)
    }
}
