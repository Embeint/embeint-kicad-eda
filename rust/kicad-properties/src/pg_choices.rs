// SPDX-License-Identifier: GPL-3.0-or-later
//! Minimum `wxPGChoices` model (wxWidgets 3.2.4, `include/wx/propgrid/property.h`,
//! `src/propgrid/property.cpp` and `propgrid.cpp`) for the bodies of
//! `include/properties/property.h`.
//!
//! A `wxPGChoices` points to reference-counted `wxPGChoicesData` (or to none, the empty
//! state). Copying shares the data; every mutation (`Add`, `Clear`) first calls
//! `AllocExclusive()`, which copies shared data. Sharing is therefore never observable and the
//! model is a value: a list of `( label, value )` entries. `GetCount()` and `Index()` give the
//! same answers for no data and for empty data, so that distinction is not kept either.
//!
//! `Add( label, value )` appends an entry and, when `value` is `wxPG_INVALID_VALUE`
//! (`INT_MAX`), replaces it with the entry's index (`wxPGChoicesData::Insert`).

use alloc::vec::Vec;

use crate::{PropertiesError, PropertiesResult, WxString};

/// `wxPG_INVALID_VALUE`.
pub const PG_INVALID_VALUE: i32 = i32::MAX;

/// The most entries a list holds here, so that every index is an `int`.
pub const MAX_ENTRIES: usize = 1 << 20;

/// `wxPGChoices`: its entries' texts and values in order.
#[derive(Debug, Default, PartialEq)]
pub struct PgChoices {
    entries: Vec<(WxString, i32)>,
}

impl PgChoices {
    /// `wxPGChoices()`.
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// The copy constructor (which shares the data; observably a copy).
    pub fn try_clone(&self) -> PropertiesResult<Self> {
        const UPSTREAM: &str = "wxPGChoices::wxPGChoices(const wxPGChoices&)";
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(self.entries.len())
            .map_err(|_| PropertiesError::Alloc { upstream: UPSTREAM })?;
        for (label, value) in &self.entries {
            let label = label
                .try_clone()
                .map_err(|_| PropertiesError::Alloc { upstream: UPSTREAM })?;
            entries.push((label, *value));
        }
        Ok(Self { entries })
    }

    /// `Add( const wxString& label, int value = wxPG_INVALID_VALUE )`: appends the entry; a
    /// value of `wxPG_INVALID_VALUE` becomes the entry's index.
    pub fn add(&mut self, label: &WxString, value: i32) -> PropertiesResult<()> {
        const UPSTREAM: &str = "wxPGChoices::Add(const wxString&, int)";
        if self.entries.len() >= MAX_ENTRIES {
            return Err(PropertiesError::Alloc { upstream: UPSTREAM });
        }
        let label = label
            .try_clone()
            .map_err(|_| PropertiesError::Alloc { upstream: UPSTREAM })?;
        self.entries
            .try_reserve(1)
            .map_err(|_| PropertiesError::Alloc { upstream: UPSTREAM })?;
        // index = (int) m_items.size(), bounded by MAX_ENTRIES.
        let index = i32::try_from(self.entries.len())
            .map_err(|_| PropertiesError::Alloc { upstream: UPSTREAM })?;
        let value = if value == PG_INVALID_VALUE {
            index
        } else {
            value
        };
        self.entries.push((label, value));
        Ok(())
    }

    /// `Clear()`.
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// `GetCount()`: `(unsigned int) m_items.size()`.
    pub fn count(&self) -> u32 {
        // Bounded by MAX_ENTRIES.
        self.entries.len() as u32
    }

    /// `Index( int val )`: the first entry with that value, `-1` for none.
    pub fn index(&self, value: i32) -> i32 {
        self.entries
            .iter()
            .position(|(_, v)| *v == value)
            .map_or(-1, |i| i as i32)
    }

    /// `GetLabel( ind )`. `None` for an index past the end, where the reference asserts and
    /// then reads past its vector (undefined).
    pub fn label(&self, index: u32) -> Option<&WxString> {
        self.entries.get(index as usize).map(|(label, _)| label)
    }

    /// `GetValue( ind )`, `None` past the end as for [`Self::label`].
    pub fn value(&self, index: u32) -> Option<i32> {
        self.entries.get(index as usize).map(|(_, value)| *value)
    }

    /// The entries, in order.
    pub fn entries(&self) -> &[(WxString, i32)] {
        &self.entries
    }
}
