// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! All six definitions of pcbnew.exporters.fab_model.application.pure.p001.
use kicad_common::{layer_ids::PcbLayerId, lseq::Lseq};

pub const UNIT: &str = "pcbnew.exporters.fab_model.application.pure.p001";
pub const OUT_OF_LINE_UNIT: &str = "pcbnew.exporters.fab_model.application.ui.p001";

/// Scoped C++ enum SECTION has fixed underlying int, including unnamed values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Section(pub i32);
impl Section {
    pub const PADSTACKS: Self = Self(0);
    pub const BOM_AVL: Self = Self(1);
    pub const PACKAGES: Self = Self(2);
    pub const COMPONENTS: Self = Self(3);
    pub const STACKUP: Self = Self(4);
    pub const PROFILE: Self = Self(5);
    pub const SOLDERMASK: Self = Self(6);
    pub const SOLDERPASTE: Self = Self(7);
    pub const SILKSCREEN: Self = Self(8);
    pub const DRILL_ROUT: Self = Self(9);
    pub const DOCUMENTATION: Self = Self(10);
    pub const OUTER_COPPER: Self = Self(11);
    pub const INNER_COPPER: Self = Self(12);
    pub const DIELECTRIC: Self = Self(13);
    pub const MISC_FAB: Self = Self(14);
    pub const LOGICAL_NET: Self = Self(15);
    pub const PHYSICAL_NET: Self = Self(16);
    pub const DFX: Self = Self(17);
    pub const COUNT: Self = Self(18);
}

const MASK: u32 = (1 << 18) - 1;

/// Value model of the public BASE = std::bitset<18>. Inherited bitset operations
/// can pass their BASE result to SectionSet::from_base without a second type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SectionBits(u32);
impl SectionBits {
    pub const fn from_u64(bits: u64) -> Self {
        Self((bits as u32) & MASK)
    }
    pub const fn to_u64(self) -> u64 {
        self.0 as u64
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitsetOperation {
    Test,
    Set,
}

/// A genuine std::bitset bounds exception. Index is the reference Linux64 size_t
/// conversion, independent of the Rust target's pointer width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BitsetOutOfRange {
    pub operation: BitsetOperation,
    pub index: u64,
}

impl core::fmt::Display for BitsetOutOfRange {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let op = match self.operation {
            BitsetOperation::Test => "test",
            BitsetOperation::Set => "set",
        };
        write!(
            f,
            "bitset::{op}: __position (which is {}) >= _Nb (which is 18)",
            self.index
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SectionSet(SectionBits);
impl SectionSet {
    /// SECTION_SET(): the base bitset starts empty.
    pub const fn new() -> Self {
        Self(SectionBits(0))
    }
    /// SECTION_SET(const BASE&): preserve all 18 bits of the base result.
    pub const fn from_base(base: SectionBits) -> Self {
        Self(base)
    }
    /// SECTION_SET(initializer_list<SECTION>): Set(section) in source order.
    pub fn from_sections(sections: &[Section]) -> Result<Self, BitsetOutOfRange> {
        let mut result = Self::new();
        for &section in sections {
            result.insert(section)?;
        }
        Ok(result)
    }
    pub const fn base(&self) -> SectionBits {
        self.0
    }
    pub fn contains(&self, section: Section) -> Result<bool, BitsetOutOfRange> {
        let bit = Self::bit(section, BitsetOperation::Test)?;
        Ok(self.0 .0 & bit != 0)
    }
    /// Set(section, aOn): returns this same object. Bounds check precedes mutation.
    pub fn set(&mut self, section: Section, on: bool) -> Result<&mut Self, BitsetOutOfRange> {
        let bit = Self::bit(section, BitsetOperation::Set)?;
        if on {
            self.0 .0 |= bit;
        } else {
            self.0 .0 &= !bit;
        }
        Ok(self)
    }
    /// Set(section) uses the C++ default aOn=true.
    pub fn insert(&mut self, section: Section) -> Result<&mut Self, BitsetOutOfRange> {
        self.set(section, true)
    }
    fn bit(section: Section, operation: BitsetOperation) -> Result<u32, BitsetOutOfRange> {
        if !(0..18).contains(&section.0) {
            return Err(BitsetOutOfRange {
                operation,
                index: section.0 as i64 as u64,
            });
        }
        Ok(1_u32 << section.0)
    }
}

/// FabBackdrillMustNotCut. Preserve the authored sequence, first occurrence,
/// duplicates and every fixed-int PCB_LAYER_ID value; do not sort or filter.
pub fn backdrill_must_not_cut(stack: &Lseq, start: PcbLayerId, must_cut: PcbLayerId) -> PcbLayerId {
    let layers = stack.layers();
    let Some(index) = layers.iter().position(|&layer| layer == must_cut) else {
        return PcbLayerId(-1);
    };
    // Pinned PCB_LAYER_ID constants F_Cu=0, B_Cu=2, UNDEFINED_LAYER=-1.
    let neighbor = match start.0 {
        0 => index.checked_add(1).and_then(|i| layers.get(i)),
        2 => index.checked_sub(1).and_then(|i| layers.get(i)),
        _ => None,
    };
    neighbor.copied().unwrap_or(PcbLayerId(-1))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_copy_and_exception_preservation() -> Result<(), BitsetOutOfRange> {
        let mut set = SectionSet::from_base(SectionBits::from_u64(u64::MAX));
        let saved = set;
        let ptr = core::ptr::from_ref(&set);
        assert!(core::ptr::eq(ptr, set.set(Section::DFX, false)?));
        assert!(saved.contains(Section::DFX)?);
        assert!(!set.contains(Section::DFX)?);
        let before = set;
        let err = set.insert(Section(-1)).err();
        assert_eq!(
            err,
            Some(BitsetOutOfRange {
                operation: BitsetOperation::Set,
                index: u64::MAX
            })
        );
        assert_eq!(set, before);
        assert_eq!(SectionSet::new().base().to_u64(), 0);
        Ok(())
    }
    #[test]
    fn constructor_lists_repeat_and_fail_in_order() -> Result<(), BitsetOutOfRange> {
        let set = SectionSet::from_sections(&[Section::DFX, Section::PADSTACKS, Section::DFX])?;
        assert_eq!(set.base().to_u64(), (1 << 17) | 1);
        assert_eq!(
            SectionSet::from_sections(&[Section(18), Section(-1)]).err(),
            Some(BitsetOutOfRange {
                operation: BitsetOperation::Set,
                index: 18
            })
        );
        Ok(())
    }
    #[test]
    fn backdrill_keeps_first_occurrence_and_unknown_layers(
    ) -> Result<(), alloc::collections::TryReserveError> {
        let stack = Lseq::from_layers(&[
            PcbLayerId(0),
            PcbLayerId(4),
            PcbLayerId(4),
            PcbLayerId(-2),
            PcbLayerId(2),
        ])?;
        assert_eq!(
            backdrill_must_not_cut(&stack, PcbLayerId(0), PcbLayerId(4)),
            PcbLayerId(4)
        );
        assert_eq!(
            backdrill_must_not_cut(&stack, PcbLayerId(2), PcbLayerId(4)),
            PcbLayerId(0)
        );
        assert_eq!(
            backdrill_must_not_cut(&stack, PcbLayerId(0), PcbLayerId(-2)),
            PcbLayerId(2)
        );
        assert_eq!(
            backdrill_must_not_cut(&stack, PcbLayerId(17), PcbLayerId(4)),
            PcbLayerId(-1)
        );
        assert_eq!(
            backdrill_must_not_cut(&stack, PcbLayerId(0), PcbLayerId(2)),
            PcbLayerId(-1)
        );
        Ok(())
    }
    extern crate alloc;
}
