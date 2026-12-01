// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/i18n_utility.h`: `_HKI( x )`, which marks a string literal for translation
//! extraction while keeping it in English.

/// `_HKI( x )`: `wxT( x )`, the literal itself (a wide literal `L"..."` in the pinned
/// `wchar_t` build; no translation is applied).
pub const fn hki(x: &'static str) -> &'static str {
    x
}

/// The source text `_HKI( "<x>" )` expands to in the pinned wxWidgets 3.2 `wchar_t` build:
/// `wxT` prepends `L` to the literal. Used to compare the macro expansion with the oracle's
/// stringised one.
pub fn hki_expansion(literal_source: &str) -> alloc::string::String {
    let mut out = alloc::string::String::from("L");
    out.push_str(literal_source);
    out
}
