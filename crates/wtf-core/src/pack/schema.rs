//! JSON Schema export for the manifest, so pack authors can validate in their editor.

use schemars::schema_for;

use super::manifest::Manifest;

/// Returns the JSON Schema of the manifest as pretty-printed text.
///
/// The committed copy lives in `schemas/wtf.pack.v1.schema.json`. A test fails when it drifts
/// from the Rust types.
///
/// # Errors
///
/// Returns an error if the schema cannot be serialized, which is not expected in practice.
pub fn manifest_json_schema() -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(&schema_for!(Manifest))
}
