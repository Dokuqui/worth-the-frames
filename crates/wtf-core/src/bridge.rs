//! The JSON boundary used by the browser app.
//!
//! Every function takes JSON text and returns JSON text. That keeps the `WebAssembly` wrapper
//! free of rules: it only forwards strings. Because everything here is plain Rust, it is tested
//! natively and behaves the same in the browser.
//!
//! Results use one envelope so the caller never has to catch an exception:
//!
//! ```json
//! { "ok": true,  "value":  { } }
//! { "ok": false, "errors": [ { "code": "capture_mismatch", "message": "..." } ] }
//! ```
//!
//! The shapes are described by the JSON Schema in `schemas/wtf.bridge.v1.schema.json`, from which
//! the web app generates its TypeScript types.

use std::collections::BTreeSet;

use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, Serialize};

use crate::pack::{self, MediaKind, PackError, ValidatedPack, ValidatedPair};
use crate::policy::{
    self, PairId, PairVariants, RawVote, SettingCosts, SettingInput, SettingResolution, VariantId,
};
use crate::{PACK_SCHEMA, REPORT_SCHEMA};

/// One problem, as the interface receives it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ErrorItem {
    /// Stable machine-readable code, such as `capture_mismatch`.
    pub code: String,
    /// A message for people. It may change between versions.
    pub message: String,
}

impl From<&PackError> for ErrorItem {
    fn from(error: &PackError) -> Self {
        Self {
            code: error.code().to_owned(),
            message: error.to_string(),
        }
    }
}

impl From<&policy::PolicyError> for ErrorItem {
    fn from(error: &policy::PolicyError) -> Self {
        Self {
            code: error.code().to_owned(),
            message: error.to_string(),
        }
    }
}

/// The result envelope: a value, or a list of errors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum Envelope<T> {
    /// The call worked.
    Ok(Success<T>),
    /// The call failed.
    Err(Failure),
}

/// The success side of an envelope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Success<T> {
    /// Always true.
    pub ok: bool,
    /// The result.
    pub value: T,
}

/// The failure side of an envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Failure {
    /// Always false.
    pub ok: bool,
    /// Every problem found.
    pub errors: Vec<ErrorItem>,
}

fn success<T: Serialize>(value: T) -> String {
    to_json(&Success { ok: true, value })
}

fn failure(errors: Vec<ErrorItem>) -> String {
    to_json(&Failure { ok: false, errors })
}

fn to_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|error| {
        format!(
            r#"{{"ok":false,"errors":[{{"code":"internal","message":"could not serialize the result: {}"}}]}}"#,
            error.to_string().replace('"', "'")
        )
    })
}

fn single_error(code: &str, message: impl Into<String>) -> String {
    failure(vec![ErrorItem {
        code: code.to_owned(),
        message: message.into(),
    }])
}

/// Format identifiers supported by this build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Versions {
    /// Pack manifest format.
    pub pack_schema: String,
    /// Report format.
    pub report_schema: String,
    /// Version of this build of the core.
    pub core_version: String,
}

/// Returns the supported format identifiers and the core version.
#[must_use]
pub fn versions() -> String {
    success(Versions {
        pack_schema: PACK_SCHEMA.to_owned(),
        report_schema: REPORT_SCHEMA.to_owned(),
        core_version: env!("CARGO_PKG_VERSION").to_owned(),
    })
}

/// A media file as the interface needs it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MediaInfo {
    /// Relative path inside the pack folder.
    pub path: String,
    /// Image or video.
    pub kind: MediaKind,
    /// Expected SHA-256, 64 lowercase hex digits. The caller checks it against the file bytes.
    pub sha256: String,
}

/// One variant of a pair. The identifier is internal and must not be shown before voting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct VariantInfo {
    /// Opaque identifier, used when sending votes back.
    pub id: VariantId,
    /// The media to show.
    pub media: MediaInfo,
}

/// A pair as the interface needs it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PairInfo {
    /// Identifier of the pair.
    pub id: PairId,
    /// The setting being compared. Hide it until voting is complete.
    pub setting: String,
    /// The scene name.
    pub scene: String,
    /// The two variants. `first` is on the left in the straight order.
    pub variants: [VariantInfo; 2],
}

/// A validated pack, reduced to what the interface needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PackInfo {
    /// Identifier of the pack.
    pub id: String,
    /// Title of the pack.
    pub title: String,
    /// Name of the game or scene.
    pub game_name: String,
    /// Build that was captured.
    pub game_build: String,
    /// License of the media.
    pub media_license: String,
    /// Where the media came from.
    pub provenance: String,
    /// Whether the media may be redistributed.
    pub redistributable: bool,
    /// The distinct settings, sorted.
    pub settings: Vec<String>,
    /// All pairs, in manifest order.
    pub pairs: Vec<PairInfo>,
}

fn pair_info(pair: &ValidatedPair) -> Option<PairInfo> {
    let info = |id: &VariantId| {
        pair.media(id).map(|media| VariantInfo {
            id: id.clone(),
            media: MediaInfo {
                path: media.path.clone(),
                kind: media.kind,
                sha256: media.sha256.clone(),
            },
        })
    };
    let variants = pair.variants();
    Some(PairInfo {
        id: pair.id().clone(),
        setting: pair.setting().to_owned(),
        scene: pair.scene().to_owned(),
        variants: [info(&variants.first)?, info(&variants.second)?],
    })
}

fn pack_info(pack: &ValidatedPack) -> PackInfo {
    PackInfo {
        id: pack.id().to_owned(),
        title: pack.title().to_owned(),
        game_name: pack.game().name.clone(),
        game_build: pack.game().build.clone(),
        media_license: pack.rights().media_license.clone(),
        provenance: pack.rights().provenance.clone(),
        redistributable: pack.rights().redistributable,
        settings: pack.settings().into_iter().map(str::to_owned).collect(),
        pairs: pack.pairs().iter().filter_map(pair_info).collect(),
    }
}

/// Validates a pack. `available_media_json` is a JSON array of the relative paths of the files
/// that were provided next to the manifest.
///
/// Returns the envelope as JSON text.
#[must_use]
pub fn read_pack(manifest_json: &str, available_media_json: &str) -> String {
    let available: BTreeSet<String> = match serde_json::from_str(available_media_json) {
        Ok(paths) => paths,
        Err(error) => {
            return single_error(
                "invalid_input",
                format!("the list of media paths is not a JSON array of strings: {error}"),
            );
        }
    };
    match pack::read_pack(manifest_json, &available) {
        Ok(pack) => success(pack_info(&pack)),
        Err(errors) => failure(errors.iter().map(ErrorItem::from).collect()),
    }
}

/// The votes of one pair as the interface records them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PairVotesInput {
    /// The pair these votes belong to.
    pub pair_id: PairId,
    /// The two variants of the pair, in the pack's order.
    pub variants: PairVariants,
    /// Raw votes: screen position and the order shown.
    pub votes: Vec<RawVote>,
}

/// Input for resolving one setting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ResolveInput {
    /// Key of the setting.
    pub setting: String,
    /// One entry per pair of this setting.
    pub pairs: Vec<PairVotesInput>,
    /// Timing summaries, when available.
    pub costs: Option<SettingCosts>,
}

/// Normalizes raw votes and resolves one setting. Input is a [`ResolveInput`] as JSON text.
///
/// Returns the envelope as JSON text with a [`SettingResolution`] value.
#[must_use]
pub fn resolve_setting(input_json: &str) -> String {
    let input: ResolveInput = match serde_json::from_str(input_json) {
        Ok(input) => input,
        Err(error) => return single_error("invalid_input", error.to_string()),
    };

    let setting_input = SettingInput {
        setting: input.setting,
        pairs: input
            .pairs
            .into_iter()
            .map(|pair| policy::PairVotes {
                votes: pair
                    .votes
                    .iter()
                    .map(|vote| vote.normalize(&pair.variants))
                    .collect(),
                pair_id: pair.pair_id,
                variants: pair.variants,
            })
            .collect(),
        costs: input.costs,
    };

    match policy::resolve_setting(&setting_input) {
        Ok(resolution) => success(resolution),
        Err(error) => failure(vec![ErrorItem::from(&error)]),
    }
}

/// Everything the bridge can return or accept, gathered so one JSON Schema describes it.
///
/// This type exists only to generate the schema and the TypeScript types. It is never built.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct BridgeTypes {
    /// Result of [`versions`].
    pub versions: Success<Versions>,
    /// Result of [`read_pack`].
    pub read_pack: Envelope<PackInfo>,
    /// Input of [`resolve_setting`].
    pub resolve_input: ResolveInput,
    /// Result of [`resolve_setting`].
    pub resolve_result: Envelope<SettingResolution>,
}

/// Returns the JSON Schema of the bridge types as pretty-printed text.
///
/// The committed copy lives in `schemas/wtf.bridge.v1.schema.json`. A test fails when it drifts
/// from the Rust types.
///
/// # Errors
///
/// Returns an error if the schema cannot be serialized, which is not expected in practice.
pub fn bridge_json_schema() -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(&schema_for!(BridgeTypes))
}
