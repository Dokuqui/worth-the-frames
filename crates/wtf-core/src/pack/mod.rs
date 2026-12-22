//! Comparison pack manifest, validation and JSON Schema.
//!
//! A pack is a folder with a `manifest.json` next to its media. This module does no file access:
//! callers pass the manifest text and the list of media paths they found, so the same code runs
//! in the browser and in the CLI. The rules are specified in `docs/pack-format.md`.
//!
//! The central rule is that both variants of a pair were captured the same way and differ only
//! in the one declared setting. A pair that breaks it is rejected before it can be shown.

mod error;
mod manifest;
mod schema;
mod validate;

pub use error::PackError;
pub use manifest::{Capture, Game, Manifest, Media, MediaKind, Pair, Resolution, Rights, Variant};
pub use schema::manifest_json_schema;
pub use validate::{ValidatedPack, ValidatedPair, parse_manifest, read_pack, validate};
