//! `WebAssembly` bindings for `wtf-core`.
//!
//! The boundary stays narrow: JSON strings in, JSON strings out. All rules live in `wtf-core`.

use wasm_bindgen::prelude::wasm_bindgen;

/// Returns the pack manifest schema identifier supported by this build.
#[wasm_bindgen]
#[must_use]
pub fn pack_schema() -> String {
    wtf_core::PACK_SCHEMA.to_owned()
}

/// Returns the report schema identifier supported by this build.
#[wasm_bindgen]
#[must_use]
pub fn report_schema() -> String {
    wtf_core::REPORT_SCHEMA.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_core_schema_identifiers() {
        assert_eq!(pack_schema(), wtf_core::PACK_SCHEMA);
        assert_eq!(report_schema(), wtf_core::REPORT_SCHEMA);
    }
}
