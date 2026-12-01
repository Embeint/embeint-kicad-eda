// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/settings/json_settings_internals.h`: [`JsonSettingsInternals`]
//! (`class JSON_SETTINGS_INTERNALS : public nlohmann::json`), the pimpl that hides `json.hpp`
//! from `JSON_SETTINGS`'s users.
//!
//! The class is an `nlohmann::json` (the document, [`JsonSettingsInternals::json`]) with one
//! private member, `m_original`, the file contents as loaded. Its inline bodies call the library
//! (`operator[]( const json_pointer& )`, `at`, `get<T>`, assignment) and the static
//! `PointerFromString`, which is defined in `common/settings/json_settings.cpp`
//! ([`JSON_SETTINGS_CPP_UNIT`]): every member that converts a dotted path returns its deferral
//! before touching the document, and the library continuation after it is implemented.

use crate::{unported, Result, JSON_SETTINGS_CPP_UNIT};

/// The vendored `nlohmann::json` value, supplied by the host. Each method is exactly the library
/// operation named; a thrown `nlohmann::json::exception` is [`crate::Error::Json`].
pub trait NlohmannJson: Sized {
    /// `nlohmann::json::json_pointer`.
    type Pointer;

    /// `basic_json()`: `null`.
    fn null() -> Self;

    /// `json_pointer( "" )`: the pointer with no reference tokens.
    fn root_pointer() -> Self::Pointer;

    /// `reference operator[]( const json_pointer& )`: `ptr.get_unchecked( this )`, which creates
    /// missing object members and array elements (converting `null` on the way).
    fn index_pointer_mut(&mut self, pointer: &Self::Pointer) -> Result<&mut Self>;

    /// `const_reference operator[]( const json_pointer& ) const`.
    fn index_pointer(&self, pointer: &Self::Pointer) -> Result<&Self>;

    /// `reference at( const json_pointer& )`: `ptr.get_checked( this )`.
    fn at_pointer_mut(&mut self, pointer: &Self::Pointer) -> Result<&mut Self>;

    /// `const_reference at( const json_pointer& ) const`.
    fn at_pointer(&self, pointer: &Self::Pointer) -> Result<&Self>;

    /// The copy constructor (`operator=( basic_json other )` takes its operand by value).
    fn try_clone(&self) -> Result<Self>;
}

/// `basic_json( ValueType&& )`: the library's (or an ADL `to_json`) conversion of a value.
pub trait JsonFrom<V>: NlohmannJson {
    /// Converts `value` into a JSON value.
    fn json_from(value: V) -> Result<Self>;
}

/// `basic_json::get<ValueType>()`.
pub trait JsonGet<V>: NlohmannJson {
    /// Converts this value to `V`.
    fn json_get(&self) -> Result<V>;
}

/// `class JSON_SETTINGS_INTERNALS : public nlohmann::json`.
#[derive(Debug)]
pub struct JsonSettingsInternals<J> {
    /// The `nlohmann::json` base: the settings document.
    pub json: J,
    /// `nlohmann::json m_original` (private; `JSON_SETTINGS` and `NESTED_SETTINGS` are friends):
    /// the file contents as loaded.
    pub original: J,
}

impl<J: NlohmannJson> JsonSettingsInternals<J> {
    /// `JSON_SETTINGS_INTERNALS() : nlohmann::json() {}`: a `null` document; `m_original` is
    /// default constructed (`null`).
    pub fn new() -> Self {
        Self {
            json: J::null(),
            original: J::null(),
        }
    }

    /// `static nlohmann::json::json_pointer PointerFromString( std::string aPath )`.
    pub fn pointer_from_string(_path: &[u8]) -> Result<J::Pointer> {
        // UNPORTED(common.settings.application.ui.p003): JSON_SETTINGS_INTERNALS::PointerFromString
        unported(
            "JSON_SETTINGS_INTERNALS::PointerFromString",
            JSON_SETTINGS_CPP_UNIT,
        )
    }

    /// `template<typename ValueType> void SetFromString( const std::string& aPath,
    /// ValueType aVal )`: `( *this )[aPath] = std::move( aVal );`. The assignment's right
    /// operand (the conversion to JSON) is sequenced before its left (`operator[]`).
    pub fn set_from_string<V>(&mut self, path: &[u8], value: V) -> Result<()>
    where
        J: JsonFrom<V>,
    {
        let converted = J::json_from(value)?;
        let target = self.index_string(path)?;
        *target = converted;
        Ok(())
    }

    /// `template<typename ValueType> ValueType Get( const std::string& aPath ) const`:
    /// `at( PointerFromString( aPath ) ).get<ValueType>()`.
    pub fn get<V>(&self, path: &[u8]) -> Result<V>
    where
        J: JsonGet<V>,
    {
        let pointer = Self::pointer_from_string(path)?;
        self.json.at_pointer(&pointer)?.json_get()
    }

    /// `nlohmann::json& At( const std::string& aPath )`: `at( PointerFromString( aPath ) )`.
    pub fn at(&mut self, path: &[u8]) -> Result<&mut J> {
        let pointer = Self::pointer_from_string(path)?;
        self.json.at_pointer_mut(&pointer)
    }

    /// `nlohmann::json& operator[]( const nlohmann::json::json_pointer& aPointer )`:
    /// `nlohmann::json::operator[]( aPointer )`.
    pub fn index_pointer(&mut self, pointer: &J::Pointer) -> Result<&mut J> {
        self.json.index_pointer_mut(pointer)
    }

    /// `nlohmann::json& operator[]( const std::string& aPath )`:
    /// `nlohmann::json::operator[]( PointerFromString( aPath ) )`.
    pub fn index_string(&mut self, path: &[u8]) -> Result<&mut J> {
        let pointer = Self::pointer_from_string(path)?;
        self.json.index_pointer_mut(&pointer)
    }

    /// `void CloneFrom( const JSON_SETTINGS_INTERNALS& aOther )` for another object:
    /// `this->nlohmann::json::operator[]( root ) = aOther.nlohmann::json::operator[]( root );`
    /// with `root` the empty pointer. The right operand (the const subscript of `aOther`) is
    /// evaluated first, then the left, then `operator=`'s by-value parameter is copied from the
    /// right and swapped in. `m_original` is not copied.
    pub fn clone_from(&mut self, other: &Self) -> Result<()> {
        let root = J::root_pointer();
        let source = other.json.index_pointer(&root)?;
        let target = self.json.index_pointer_mut(&root)?;
        *target = source.try_clone()?;
        Ok(())
    }

    /// `CloneFrom( *this )`: the same statement with `aOther` this object. Its document is
    /// copied and the copy swapped in, leaving the document as it was. (The left subscript is
    /// taken after the copy here; on the empty pointer neither subscript changes anything.)
    pub fn clone_from_self(&mut self) -> Result<()> {
        let root = J::root_pointer();
        let copy = self.json.index_pointer(&root)?.try_clone()?;
        let target = self.json.index_pointer_mut(&root)?;
        *target = copy;
        Ok(())
    }
}

impl<J: NlohmannJson> Default for JsonSettingsInternals<J> {
    fn default() -> Self {
        Self::new()
    }
}
