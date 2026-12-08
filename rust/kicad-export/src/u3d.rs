// SPDX-License-Identifier: GPL-3.0-or-later
// Derived from KiCad's U3D primitives, Copyright (C) 2025 Mark Roszko and
// The KiCad Developers; Copyright (C) 2007 Ecma International (Java reference).
// The upstream bit-stream/context/data-block sources are Apache-2.0 licensed.
//! Exact U3D arithmetic coding and block storage at the frozen KiCad pin.
//! Unsigned C++ arithmetic wraps, including the escape-symbol increment.
extern crate alloc;
use alloc::vec::Vec;
use kicad_hash::hash::StdHash;
use kicad_math::vector::Vector3D;

pub const UNIT: &str = "pcbnew.exporters.u3d.application.pure.p001";
pub const WRITER_UNIT: &str = "pcbnew.exporters.u3d.application.ui.p001";
pub const STATIC_FULL: u32 = 0x400;
pub const MAX_RANGE: u32 = STATIC_FULL + 0x3fff;
pub const CONTEXT_8: u32 = 0;
pub const HALF_MASK: u32 = 0x8000;
pub const NOT_HALF_MASK: u32 = 0x7fff;
pub const QUARTER_MASK: u32 = 0x4000;
pub const NOT_THREE_QUARTER_MASK: u32 = 0x3fff;
pub const SWAP_8: [u32; 16] = [0, 8, 4, 12, 2, 10, 6, 14, 1, 9, 5, 13, 3, 11, 7, 15];
pub const HEADER_DEFINED_UNITS: u32 = 8;
pub mod block_types {
    pub const MODIFIER_CHAIN: u32 = 0xffffff14;
    pub const GROUP_NODE: u32 = 0xffffff21;
    pub const MODEL_NODE: u32 = 0xffffff22;
    pub const LIGHT_NODE: u32 = 0xffffff23;
    pub const MESH_DECLARATION: u32 = 0xffffff31;
    pub const MESH_CONTINUATION: u32 = 0xffffff3b;
    pub const SHADING_MODIFIER: u32 = 0xffffff45;
    pub const LIGHT_RESOURCE: u32 = 0xffffff51;
    pub const LIT_TEXTURE_SHADER: u32 = 0xffffff53;
    pub const MATERIAL_RESOURCE: u32 = 0xffffff54;
    pub const FILE_HEADER: u32 = 0x00443355;
}
const INCREMENT: usize = 0x23f8;
const MAX_WORDS: usize = 1_048_576;
const MAX_HISTOGRAM_WORDS: usize = 2_097_152;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Invalid(&'static str),
    Allocation,
    Unported {
        upstream: &'static str,
        unit: &'static str,
    },
}
pub type Result<T> = core::result::Result<T, Error>;

fn resize(v: &mut Vec<u32>, n: usize) -> Result<()> {
    if n > MAX_WORDS {
        return Err(Error::Invalid("word limit exceeded"));
    }
    if n > v.len() {
        v.try_reserve(n - v.len()).map_err(|_| Error::Allocation)?;
    }
    v.resize(n, 0);
    Ok(())
}
fn copy(v: &[u32]) -> Result<Vec<u32>> {
    let mut out = Vec::new();
    resize(&mut out, v.len())?;
    out.copy_from_slice(v);
    Ok(out)
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct DataBlock {
    data: Vec<u32>,
    data_size: u32,
    metadata: Vec<u32>,
    metadata_size: u32,
    priority: u32,
    block_type: u32,
}
impl DataBlock {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn data_size(&self) -> u32 {
        self.data_size
    }
    pub fn data(&self) -> &[u32] {
        &self.data
    }
    pub fn metadata_size(&self) -> u32 {
        self.metadata_size
    }
    pub fn metadata(&self) -> &[u32] {
        &self.metadata
    }
    pub fn priority(&self) -> u32 {
        self.priority
    }
    pub fn block_type(&self) -> u32 {
        self.block_type
    }
    pub fn set_priority(&mut self, n: u32) {
        self.priority = n;
    }
    pub fn set_block_type(&mut self, n: u32) {
        self.block_type = n;
    }
    pub fn set_data_size(&mut self, n: u32) -> Result<()> {
        resize(&mut self.data, (n as usize >> 2) + usize::from(n & 3 != 0))?;
        self.data_size = n;
        Ok(())
    }
    pub fn set_metadata_size(&mut self, n: u32) -> Result<()> {
        resize(
            &mut self.metadata,
            (n as usize >> 2) + usize::from(n & 3 != 0),
        )?;
        self.metadata_size = n;
        Ok(())
    }
    /// SetData deliberately does not change the declared byte size.
    pub fn set_data(&mut self, v: &[u32]) -> Result<()> {
        self.data = copy(v)?;
        Ok(())
    }
    /// Unlike SetData, SetMetaData ignores a vector of the wrong length.
    pub fn set_metadata(&mut self, v: &[u32]) {
        if v.len() == self.metadata.len() {
            self.metadata.copy_from_slice(v);
        }
    }
}

#[derive(Default)]
struct Histogram {
    symbols: Vec<u32>,
    cumulative: Vec<u32>,
}
#[derive(Default)]
pub struct ContextManager {
    histograms: Vec<(u32, Histogram)>,
    allocated: usize,
}
impl ContextManager {
    pub fn new() -> Self {
        Self::default()
    }
    fn histogram(&self, context: u32) -> Option<&Histogram> {
        self.histograms
            .iter()
            .find(|(key, _)| *key == context)
            .map(|(_, h)| h)
    }
    pub fn add_symbol(&mut self, context: u32, symbol: u32) -> Result<()> {
        if context == 0 || context >= STATIC_FULL || symbol >= 0xffff {
            return Ok(());
        }
        if self.histogram(context).is_none() {
            self.histograms
                .try_reserve(1)
                .map_err(|_| Error::Allocation)?;
            self.histograms.push((context, Histogram::default()));
        }
        let h = self
            .histograms
            .iter_mut()
            .find(|(key, _)| *key == context)
            .map(|(_, h)| h)
            .ok_or(Error::Invalid("missing histogram"))?;
        if h.cumulative.len() <= symbol as usize {
            let len = symbol as usize + 32;
            let extra = (len - h.cumulative.len()) * 2;
            if self.allocated + extra > MAX_HISTOGRAM_WORDS {
                return Err(Error::Invalid("histogram limit exceeded"));
            }
            let empty = h.cumulative.is_empty();
            resize(&mut h.cumulative, len)?;
            resize(&mut h.symbols, len)?;
            self.allocated += extra;
            if empty {
                if let Some(v) = h.cumulative.first_mut() {
                    *v = 1;
                }
                if let Some(v) = h.symbols.first_mut() {
                    *v = 1;
                }
            }
        }
        if h.cumulative.first().copied().unwrap_or(0) >= 0x1fff {
            let mut accum = 0_u32;
            for (s, c) in h.symbols.iter_mut().zip(h.cumulative.iter_mut()).rev() {
                *s >>= 1;
                accum = accum.wrapping_add(*s);
                *c = accum;
            }
            if let Some(v) = h.symbols.first_mut() {
                *v = v.wrapping_add(1);
            }
            if let Some(v) = h.cumulative.first_mut() {
                *v = v.wrapping_add(1);
            }
        }
        let s = h
            .symbols
            .get_mut(symbol as usize)
            .ok_or(Error::Invalid("symbol storage"))?;
        *s = s.wrapping_add(1);
        for c in h.cumulative.iter_mut().take(symbol as usize + 1) {
            *c = c.wrapping_add(1);
        }
        Ok(())
    }
    pub fn symbol_frequency(&self, context: u32, symbol: u32) -> u32 {
        if context == 0 || context >= STATIC_FULL {
            return 1;
        }
        self.histogram(context)
            .and_then(|h| h.symbols.get(symbol as usize))
            .copied()
            .unwrap_or(u32::from(symbol == 0))
    }
    pub fn cumulative_symbol_frequency(&self, context: u32, symbol: u32) -> u32 {
        if context == 0 || context >= STATIC_FULL {
            return symbol.wrapping_sub(1);
        }
        self.histogram(context)
            .and_then(|h| {
                h.cumulative.first().map(|total| {
                    total.wrapping_sub(h.cumulative.get(symbol as usize).copied().unwrap_or(0))
                })
            })
            .unwrap_or(0)
    }
    pub fn total_symbol_frequency(&self, context: u32) -> u32 {
        if context == 0 {
            return 256;
        }
        if context >= STATIC_FULL {
            return context - STATIC_FULL;
        }
        self.histogram(context)
            .and_then(|h| h.cumulative.first())
            .copied()
            .unwrap_or(1)
    }
    pub fn symbol_from_frequency(&self, context: u32, frequency: u32) -> u32 {
        if context == 0 || context >= STATIC_FULL {
            return frequency.wrapping_add(1);
        }
        let Some(h) = self.histogram(context) else {
            return 0;
        };
        let Some(total) = h.cumulative.first() else {
            return 0;
        };
        let mut value = 0;
        if frequency != 0 && *total >= frequency {
            for (i, c) in h.cumulative.iter().enumerate() {
                if total.wrapping_sub(*c) <= frequency {
                    value = i as u32;
                } else {
                    break;
                }
            }
        }
        value
    }
}

pub struct BitStreamWriter {
    contexts: ContextManager,
    high: u32,
    low: u32,
    underflow: u32,
    compressed: bool,
    data: Vec<u32>,
    position: usize,
    local: u32,
    next: u32,
    offset: u32,
}
impl BitStreamWriter {
    pub fn new() -> Result<Self> {
        let mut data = Vec::new();
        resize(&mut data, INCREMENT)?;
        Ok(Self {
            contexts: ContextManager::new(),
            high: 0xffff,
            low: 0,
            underflow: 0,
            compressed: false,
            data,
            position: 0,
            local: 0,
            next: 0,
            offset: 0,
        })
    }
    pub fn bit_count(&self) -> i32 {
        (((self.position as u32) << 5) + self.offset) as i32
    }
    fn put_local(&mut self) -> Result<()> {
        *self
            .data
            .get_mut(self.position)
            .ok_or(Error::Invalid("writer position"))? = self.local;
        *self
            .data
            .get_mut(self.position + 1)
            .ok_or(Error::Invalid("writer position"))? = self.next;
        Ok(())
    }
    fn increment_position(&mut self) -> Result<()> {
        self.position += 1;
        if self.position + 2 > self.data.len() {
            resize(&mut self.data, self.position + 2 + INCREMENT)?;
        }
        *self
            .data
            .get_mut(self.position - 1)
            .ok_or(Error::Invalid("writer position"))? = self.local;
        self.local = self.next;
        self.next = *self
            .data
            .get(self.position + 1)
            .ok_or(Error::Invalid("writer position"))?;
        Ok(())
    }
    fn write_bit(&mut self, bit: u32) -> Result<()> {
        self.local = (self.local & !(1 << self.offset)) | ((bit & 1) << self.offset);
        self.offset += 1;
        if self.offset >= 32 {
            self.offset -= 32;
            self.increment_position()?;
        }
        Ok(())
    }
    fn write_symbol(&mut self, context: u32, symbol: u32) -> Result<bool> {
        let mut symbol = symbol.wrapping_add(1);
        let total = self.contexts.total_symbol_frequency(context);
        if total == 0 {
            return Err(Error::Invalid("zero-frequency static context"));
        }
        let mut cumulative = self.contexts.cumulative_symbol_frequency(context, symbol);
        let mut frequency = self.contexts.symbol_frequency(context, symbol);
        if frequency == 0 {
            symbol = 0;
            cumulative = self.contexts.cumulative_symbol_frequency(context, symbol);
            frequency = self.contexts.symbol_frequency(context, symbol);
        }
        let escape = symbol == 0;
        let range = self.high.wrapping_add(1).wrapping_sub(self.low);
        self.high = self
            .low
            .wrapping_sub(1)
            .wrapping_add(range.wrapping_mul(cumulative.wrapping_add(frequency)) / total);
        self.low = self
            .low
            .wrapping_add(range.wrapping_mul(cumulative) / total);
        self.contexts.add_symbol(context, symbol)?;
        let mut bit = self.low >> 15;
        while self.high & 0x8000 == self.low & 0x8000 {
            self.high &= !0x8000;
            self.high = self.high.wrapping_add(self.high.wrapping_add(1));
            self.write_bit(bit)?;
            while self.underflow > 0 {
                self.underflow -= 1;
                self.write_bit(!bit & 1)?;
            }
            self.low &= !0x8000;
            self.low = self.low.wrapping_add(self.low);
            bit = self.low >> 15;
        }
        while self.high & 0x4000 == 0 && self.low & 0x4000 == 0x4000 {
            self.high &= !0x8000;
            self.high <<= 1;
            self.low <<= 1;
            self.high |= 0x8001;
            self.low &= !0x8000;
            self.underflow = self.underflow.wrapping_add(1);
        }
        Ok(escape)
    }
    pub fn write_u8(&mut self, value: u8) -> Result<()> {
        self.write_symbol(0, u32::from(value.reverse_bits()))?;
        Ok(())
    }
    pub fn write_u16(&mut self, value: u16) -> Result<()> {
        for v in value.to_le_bytes() {
            self.write_u8(v)?;
        }
        Ok(())
    }
    pub fn write_u32(&mut self, value: u32) -> Result<()> {
        for v in value.to_le_bytes() {
            self.write_u8(v)?;
        }
        Ok(())
    }
    pub fn write_u64(&mut self, value: u64) -> Result<()> {
        for v in value.to_le_bytes() {
            self.write_u8(v)?;
        }
        Ok(())
    }
    pub fn write_i32(&mut self, value: i32) -> Result<()> {
        self.write_u32(value as u32)
    }
    pub fn write_f32(&mut self, value: f32) -> Result<()> {
        self.write_u32(value.to_bits())
    }
    pub fn write_f64(&mut self, value: f64) -> Result<()> {
        self.write_u64(value.to_bits())
    }
    fn compressed(&mut self, context: u32, value: u32) -> Result<bool> {
        self.compressed = true;
        if context != 0 && context < MAX_RANGE {
            self.write_symbol(context, value)
        } else {
            Ok(true)
        }
    }
    pub fn write_compressed_u32(&mut self, context: u32, value: u32) -> Result<()> {
        if self.compressed(context, value)? {
            self.write_u32(value)?;
            if context != 0 && context < MAX_RANGE {
                self.contexts.add_symbol(context, value.wrapping_add(1))?;
            }
        }
        Ok(())
    }
    pub fn write_compressed_u16(&mut self, context: u32, value: u16) -> Result<()> {
        if self.compressed(context, u32::from(value))? {
            self.write_u16(value)?;
            if context != 0 && context < MAX_RANGE {
                self.contexts.add_symbol(context, u32::from(value) + 1)?;
            }
        }
        Ok(())
    }
    pub fn write_compressed_u8(&mut self, context: u32, value: u8) -> Result<()> {
        if self.compressed(context, u32::from(value))? {
            self.write_u8(value)?;
            if context != 0 && context < MAX_RANGE {
                self.contexts.add_symbol(context, u32::from(value) + 1)?;
            }
        }
        Ok(())
    }
    /// The 16-bit prefix wraps but the reference still writes *every* input byte.
    pub fn write_string(&mut self, bytes: &[u8]) -> Result<()> {
        self.write_u16(bytes.len() as u16)?;
        for byte in bytes {
            self.write_u8(*byte)?;
        }
        Ok(())
    }
    pub fn align_to_byte(&mut self) -> Result<()> {
        self.offset += (8 - (self.bit_count() as u32 & 7)) & 7;
        if self.offset >= 32 {
            self.offset -= 32;
            self.increment_position()?;
        }
        Ok(())
    }
    pub fn align_to_4byte(&mut self) -> Result<()> {
        if self.offset > 0 {
            self.offset = 0;
            self.increment_position()?;
        }
        Ok(())
    }
    pub fn write_data_block(&mut self, block: &DataBlock) -> Result<()> {
        let n = (block.data_size as usize >> 2) + usize::from(block.data_size & 3 != 0);
        let m = (block.metadata_size as usize >> 2) + usize::from(block.metadata_size & 3 != 0);
        if n > block.data.len() || m > block.metadata.len() {
            return Err(Error::Invalid("block storage shorter than declared size"));
        }
        self.write_u32(block.block_type)?;
        self.write_u32(block.data_size)?;
        self.write_u32(block.metadata_size)?;
        for value in block
            .data
            .iter()
            .take(n)
            .chain(block.metadata.iter().take(m))
        {
            self.write_u32(*value)?;
        }
        Ok(())
    }
    /// Retrieval is mutating and the compressed terminator is written on *each* call.
    /// SetData then copies the complete allocation, including unused trailing words.
    pub fn data_block(&mut self) -> Result<DataBlock> {
        if self.compressed {
            self.write_u32(0)?;
        }
        self.align_to_byte()?;
        let bytes = ((self.position as u32) << 2) + (self.offset >> 3);
        self.put_local()?;
        let mut block = DataBlock::new();
        block.set_data_size(bytes)?;
        block.set_data(&self.data)?;
        Ok(block)
    }
}

/// `NCollection_Vec4<float>` value and the existing qualified libstdc++ hash.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color(pub [f32; 4]);
impl Color {
    pub fn std_hash(self) -> u64 {
        let [x, y, z, w] = self.0;
        x.std_hash() ^ (y.std_hash() << 1) ^ (z.std_hash() << 2) ^ (w.std_hash() << 3)
    }
}
/// Equality lookup preserves insertion indices without exposing unordered-map
/// bucket iteration. NaN keys cannot satisfy the native container's equivalence
/// relation; hashing a NaN by itself is supported.
#[derive(Default)]
pub struct ColorIndexMap {
    entries: Vec<(Color, u32)>,
}
impl ColorIndexMap {
    pub fn get(&self, color: Color) -> Option<u32> {
        self.entries
            .iter()
            .find(|(c, _)| *c == color)
            .map(|(_, v)| *v)
    }
    pub fn insert(&mut self, color: Color, value: u32) -> Result<()> {
        if color.0.iter().any(|v| v.is_nan()) {
            return Err(Error::Invalid("NaN color key"));
        }
        if let Some((_, v)) = self.entries.iter_mut().find(|(c, _)| *c == color) {
            *v = value;
        } else {
            self.entries.try_reserve(1).map_err(|_| Error::Allocation)?;
            self.entries.push((color, value));
        }
        Ok(())
    }
}
#[derive(Default)]
pub struct Mesh {
    pub coords: Vec<Vector3D>,
    pub normals: Vec<Vector3D>,
    pub coord_indices: Vec<u32>,
    pub normal_indices: Vec<u32>,
    pub diffuse_color_indices: Vec<u32>,
    pub specular_color_indices: Vec<u32>,
    pub diffuse_colors: Vec<Color>,
    pub specular_colors: Vec<Color>,
    pub diffuse_colors_index_map: ColorIndexMap,
    pub specular_colors_index_map: ColorIndexMap,
    pub diffuse_color: Color,
    pub specular_color: kicad_math::vector::Vector3<f32>,
    pub name: Vec<u8>,
    pub parent_name: Vec<u8>,
    /// The native aggregate leaves this scalar uninitialized until its caller assigns it.
    pub per_vertex_color: Option<bool>,
}
impl Mesh {
    pub fn is_empty(&self) -> bool {
        self.coords.is_empty() || self.coord_indices.is_empty()
    }
    pub fn get_or_add_unique_diffuse_color(&mut self, color: Color) -> Result<u32> {
        get_or_add(
            &mut self.diffuse_colors,
            &mut self.diffuse_colors_index_map,
            color,
        )
    }
    pub fn get_or_add_unique_specular_color(&mut self, color: Color) -> Result<u32> {
        get_or_add(
            &mut self.specular_colors,
            &mut self.specular_colors_index_map,
            color,
        )
    }
}
fn get_or_add(colors: &mut Vec<Color>, map: &mut ColorIndexMap, color: Color) -> Result<u32> {
    if let Some(index) = map.get(color) {
        return Ok(index);
    }
    let index = u32::try_from(colors.len()).map_err(|_| Error::Invalid("color count limit"))?;
    colors.try_reserve(1).map_err(|_| Error::Allocation)?;
    map.insert(color, index)?;
    colors.push(color);
    Ok(index)
}

/// The source-owned constructor is unavailable. Its two inline reference getters
/// are preserved; no public API fabricates a private writer or an OCC bounding box.
pub struct Writer<B> {
    center: Vector3D,
    mesh_bounding_box: B,
}
impl<B> Writer<B> {
    pub fn new(_filename: &[u8]) -> Result<Self> {
        // UNPORTED(pcbnew.exporters.u3d.application.ui.p001): U3D::WRITER::WRITER
        Err(Error::Unported {
            upstream: "U3D::WRITER::WRITER",
            unit: WRITER_UNIT,
        })
    }
    pub fn center(&self) -> &Vector3D {
        &self.center
    }
    pub fn mesh_bounding_box(&self) -> &B {
        &self.mesh_bounding_box
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn data_and_metadata_have_different_assignment_contracts() -> Result<()> {
        let mut b = DataBlock::new();
        b.set_data_size(5)?;
        b.set_data(&[11])?;
        assert_eq!(b.data_size(), 5);
        assert_eq!(b.data(), &[11]);
        b.set_metadata_size(5)?;
        b.set_metadata(&[7]);
        assert_eq!(b.metadata(), &[0, 0]);
        b.set_metadata(&[7, 8]);
        assert_eq!(b.metadata(), &[7, 8]);
        b.set_data_size(9)?;
        assert_eq!(b.data(), &[11, 0, 0]);
        b.set_metadata_size(1)?;
        assert_eq!(b.metadata(), &[7]);
        b.set_priority(u32::MAX);
        b.set_block_type(0xffffff31);
        assert_eq!(b.priority(), u32::MAX);
        assert_eq!(b.block_type(), 0xffffff31);
        Ok(())
    }
    #[test]
    fn untouched_writer_keeps_complete_storage_and_little_endian_scalars() -> Result<()> {
        let mut w = BitStreamWriter::new()?;
        let b = w.data_block()?;
        assert_eq!(b.data_size(), 0);
        assert_eq!(b.data().len(), 9208);
        w.write_u16(0x1234)?;
        w.write_i32(-1)?;
        w.write_f32(f32::from_bits(0x7fc00001))?;
        let b = w.data_block()?;
        assert_eq!(b.data_size(), 10);
        assert_eq!(b.data().first(), Some(&0xffff1234));
        assert_eq!(b.data().get(1), Some(&0x0001ffff));
        assert_eq!(b.data().get(2), Some(&0x00007fc0));
        Ok(())
    }
    #[test]
    fn each_compressed_retrieval_writes_another_terminator() -> Result<()> {
        let mut w = BitStreamWriter::new()?;
        w.write_compressed_u32(0, 7)?;
        assert_eq!(w.bit_count(), 32);
        let a = w.data_block()?;
        assert_eq!(a.data_size(), 8);
        let b = w.data_block()?;
        assert_eq!(b.data_size(), 12);
        w.write_u8(9)?;
        assert_eq!(w.bit_count(), 104);
        Ok(())
    }
    #[test]
    fn histogram_rescaling_escape_and_trailing_zero_inverse() -> Result<()> {
        let mut h = ContextManager::new();
        assert_eq!(h.symbol_frequency(1, 0), 1);
        assert_eq!(h.symbol_frequency(1, 1), 0);
        h.add_symbol(1, 1)?;
        assert_eq!(h.symbol_from_frequency(1, 2), 32);
        for _ in 1..8190 {
            h.add_symbol(1, 1)?;
        }
        assert_eq!(h.total_symbol_frequency(1), 8191);
        h.add_symbol(1, 1)?;
        assert_eq!(h.total_symbol_frequency(1), 4097);
        assert_eq!(h.symbol_frequency(1, 0), 1);
        assert_eq!(h.symbol_frequency(1, 1), 4096);
        assert_eq!(h.cumulative_symbol_frequency(0, 0), u32::MAX);
        assert_eq!(h.symbol_from_frequency(1024, u32::MAX), 0);
        Ok(())
    }
    #[test]
    fn color_maps_remain_independent_of_public_color_vectors() -> Result<()> {
        let mut m = Mesh::default();
        let z = Color([-0.0, 0.0, 0.0, 0.0]);
        m.diffuse_colors.push(z);
        assert_eq!(m.get_or_add_unique_diffuse_color(Color([0.0; 4]))?, 1);
        m.diffuse_colors_index_map.insert(z, 42)?;
        assert_eq!(m.get_or_add_unique_diffuse_color(z)?, 42);
        assert_eq!(m.diffuse_colors.len(), 2);
        assert_eq!(m.get_or_add_unique_specular_color(z)?, 0);
        assert_eq!(
            m.specular_colors.first().map(|c| c.0.map(f32::to_bits)),
            Some([0x80000000, 0, 0, 0])
        );
        assert_eq!(z.std_hash(), 0);
        Ok(())
    }
    #[test]
    fn getter_state_cannot_bypass_source_constructor() {
        assert!(matches!(
            Writer::<()>::new(b""),
            Err(Error::Unported {
                unit: WRITER_UNIT,
                ..
            })
        ));
        let _: fn(&Writer<()>) -> &Vector3D = Writer::<()>::center;
        let _: fn(&Writer<()>) -> &() = Writer::<()>::mesh_bounding_box;
    }
}
