//! The committed JSON Schema must match the Rust types.
//!
//! To regenerate it after changing the manifest types, run:
//! `UPDATE_SCHEMA=1 cargo test -p wtf-core --test pack_schema`

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use serde_json::Value;
use wtf_core::pack::manifest_json_schema;

fn schema_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../schemas/wtf.pack.v1.schema.json")
}

#[test]
fn committed_schema_matches_the_types() {
    let generated = format!("{}\n", manifest_json_schema().unwrap());

    if std::env::var_os("UPDATE_SCHEMA").is_some() {
        std::fs::create_dir_all(schema_path().parent().unwrap()).unwrap();
        std::fs::write(schema_path(), &generated).unwrap();
        return;
    }

    let committed = std::fs::read_to_string(schema_path()).expect(
        "schemas/wtf.pack.v1.schema.json is missing; run with UPDATE_SCHEMA=1 to create it",
    );
    assert_eq!(
        committed, generated,
        "the committed schema is out of date; run with UPDATE_SCHEMA=1 to regenerate it"
    );
}

#[test]
fn the_fixture_has_the_shape_the_schema_requires() {
    // A light structural check that does not need a schema validator: every required top-level
    // property in the schema is present in the fixture manifest.
    let schema: Value = serde_json::from_str(&manifest_json_schema().unwrap()).unwrap();
    let fixture: Value =
        serde_json::from_str(include_str!("../../../fixtures/pack-manifest.json")).unwrap();

    let required = schema["required"].as_array().unwrap();
    assert_ne!(required.len(), 0);
    for key in required {
        let key = key.as_str().unwrap();
        assert!(fixture.get(key).is_some(), "fixture is missing {key}");
    }
}
