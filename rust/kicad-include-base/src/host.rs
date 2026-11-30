// SPDX-License-Identifier: GPL-3.0-or-later
//! Host identities for the objects these headers pass by pointer or reference without reading
//! them (a non-null pointer's value). A nullable pointer is an `Option` of one.

/// A `wxImage` (or `const wxImage*`), owned by the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ImageId(pub u64);

/// A `wxBitmap`, owned by the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BitmapId(pub u64);

/// A `wxDataObjectComposite*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DataObjectId(pub u64);

/// A `const PROJECT*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProjectId(pub u64);

/// A `REPORTER*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReporterId(pub u64);

/// A `const std::function<bool( wxString* )>*` text variable resolver.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ResolverId(pub u64);

/// A `wxFileName*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileNameId(pub u64);
