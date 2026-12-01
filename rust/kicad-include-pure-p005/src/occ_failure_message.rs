// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/occ_failure_message.h`: `OccFailureMessage`.
//!
//! The function reads an OpenCASCADE `Standard_Failure`'s message: `what()` from OCCT 8
//! (`OCC_VERSION_HEX >= 0x080000`), `GetMessageString()` before it. The branch is chosen by the
//! preprocessor from the OCCT headers; the port takes the version as a parameter and keeps both
//! branches. `Standard_Failure` is an OCCT library class, so its two accessors are supplied by
//! the host through [`StandardFailure`].
//!
//! Harness limit: the phase 0 oracle does not build OpenCASCADE (no OCCT headers in the
//! reference environment), so neither branch is compared.

/// The two accessors of `Standard_Failure` the header reads.
pub trait StandardFailure {
    /// `const char* what() const` (OCCT 8, from `std::exception`): the message bytes up to the
    /// terminating NUL.
    fn what(&self) -> &[u8];

    /// `Standard_CString GetMessageString() const` (before OCCT 8): the message bytes up to the
    /// terminating NUL.
    fn get_message_string(&self) -> &[u8];
}

/// The `OCC_VERSION_HEX` from which `what()` is read (`0x080000`, OCCT 8.0.0).
pub const OCC_WHAT_VERSION_HEX: u32 = 0x08_0000;

/// `inline const char* OccFailureMessage( const Standard_Failure& aFailure )` compiled
/// against OCCT `occ_version_hex` (`OCC_VERSION_HEX`).
pub fn occ_failure_message<F: StandardFailure + ?Sized>(
    failure: &F,
    occ_version_hex: u32,
) -> &[u8] {
    if occ_version_hex >= OCC_WHAT_VERSION_HEX {
        failure.what()
    } else {
        failure.get_message_string()
    }
}
