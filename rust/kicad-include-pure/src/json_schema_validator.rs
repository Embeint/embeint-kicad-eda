// SPDX-License-Identifier: GPL-3.0-or-later
//! `include/json_schema_validator.h`: `JSON_SCHEMA_VALIDATOR`, the wrapper kicommon code
//! validates JSON through. Its constructors, `Validate` and `setRootSchema` are defined in
//! `common/json_schema_validator.cpp` ([`REALIGNMENT_JSON_UNIT`]); its validator member is
//! `nlohmann::json_schema::json_validator` (thirdparty `json_schema_validator`).

use core::marker::PhantomData;

use crate::{unported, Result, REALIGNMENT_JSON_UNIT};

/// `Validate`'s default `aInitialUri`: `nlohmann::json_uri( "#" )`, the root of the schema.
pub const VALIDATE_DEFAULT_INITIAL_URI: &str = "#";

/// An `nlohmann::json_uri`, held as the string it is constructed from (`json_uri( const
/// std::string& )`; parsing it is the thirdparty library's `json_uri::update`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonUri(pub alloc::string::String);

impl JsonUri {
    /// `nlohmann::json_uri( uri )`.
    pub fn new(uri: &str) -> Self {
        Self(alloc::string::String::from(uri))
    }
}

/// `JSON_SCHEMA_VALIDATOR`. `V` is the host's `nlohmann::json_schema::json_validator`, `J` its
/// `nlohmann::json` and `H` its `nlohmann::json_schema::error_handler`.
///
/// Dropping it is the defaulted `~JSON_SCHEMA_VALIDATOR()`, which destroys `m_validator`.
#[derive(Debug)]
pub struct JsonSchemaValidator<V, J, H: ?Sized> {
    /// `m_validator`.
    pub m_validator: V,
    _json: PhantomData<fn(&J, &mut H)>,
}

impl<V, J, H: ?Sized> JsonSchemaValidator<V, J, H> {
    /// `JSON_SCHEMA_VALIDATOR( const wxFileName& aSchemaFile )` (the file name is the host's
    /// `wxFileName`).
    pub fn from_file<F: ?Sized>(_schema_file: &F) -> Result<Self> {
        // UNPORTED(common.application.ui.p024): JSON_SCHEMA_VALIDATOR::JSON_SCHEMA_VALIDATOR(const wxFileName&)
        unported(
            "JSON_SCHEMA_VALIDATOR::JSON_SCHEMA_VALIDATOR(const wxFileName&)",
            REALIGNMENT_JSON_UNIT,
        )
    }

    /// `JSON_SCHEMA_VALIDATOR( const nlohmann::json& aSchema )`.
    pub fn from_json(_schema: &J) -> Result<Self> {
        // UNPORTED(common.application.ui.p024): JSON_SCHEMA_VALIDATOR::JSON_SCHEMA_VALIDATOR(const nlohmann::json&)
        unported(
            "JSON_SCHEMA_VALIDATOR::JSON_SCHEMA_VALIDATOR(const nlohmann::json&)",
            REALIGNMENT_JSON_UNIT,
        )
    }

    /// `nlohmann::json Validate( const nlohmann::json& aJson,
    /// nlohmann::json_schema::error_handler& aErrorHandler,
    /// const nlohmann::json_uri& aInitialUri ) const`.
    pub fn validate(&self, _json: &J, _error_handler: &mut H, _initial_uri: &JsonUri) -> Result<J> {
        // UNPORTED(common.application.ui.p024): JSON_SCHEMA_VALIDATOR::Validate
        unported("JSON_SCHEMA_VALIDATOR::Validate", REALIGNMENT_JSON_UNIT)
    }

    /// `Validate( aJson, aErrorHandler )`: the default `aInitialUri = nlohmann::json_uri( "#" )`.
    pub fn validate_default(&self, json: &J, error_handler: &mut H) -> Result<J> {
        self.validate(
            json,
            error_handler,
            &JsonUri::new(VALIDATE_DEFAULT_INITIAL_URI),
        )
    }

    /// `void setRootSchema( const nlohmann::json& aSchema )` (private).
    #[allow(dead_code)]
    fn set_root_schema(&mut self, _schema: &J) -> Result<()> {
        // UNPORTED(common.application.ui.p024): JSON_SCHEMA_VALIDATOR::setRootSchema
        unported(
            "JSON_SCHEMA_VALIDATOR::setRootSchema",
            REALIGNMENT_JSON_UNIT,
        )
    }
}
