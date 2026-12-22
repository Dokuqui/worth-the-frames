//! `WebAssembly` bindings for `wtf-core`.
//!
//! The boundary stays narrow: JSON text in, JSON text out. This crate holds no rules. Every
//! function forwards to `wtf_core::bridge`, which is tested natively. The shapes of the JSON are
//! described by `schemas/wtf.bridge.v1.schema.json`.

use wasm_bindgen::prelude::wasm_bindgen;

/// Returns the supported format identifiers and the core version.
#[wasm_bindgen]
#[must_use]
pub fn versions() -> String {
    wtf_core::bridge::versions()
}

/// Validates a pack. `available_media_json` is a JSON array of the relative paths of the files
/// that were provided next to the manifest.
#[wasm_bindgen(js_name = readPack)]
#[must_use]
pub fn read_pack(manifest_json: &str, available_media_json: &str) -> String {
    wtf_core::bridge::read_pack(manifest_json, available_media_json)
}

/// Normalizes raw votes and resolves one setting.
#[wasm_bindgen(js_name = resolveSetting)]
#[must_use]
pub fn resolve_setting(input_json: &str) -> String {
    wtf_core::bridge::resolve_setting(input_json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwards_to_the_core_bridge() {
        assert_eq!(versions(), wtf_core::bridge::versions());
        assert_eq!(
            read_pack("not json", "[]"),
            wtf_core::bridge::read_pack("not json", "[]")
        );
        assert_eq!(
            resolve_setting("not json"),
            wtf_core::bridge::resolve_setting("not json")
        );
    }
}
