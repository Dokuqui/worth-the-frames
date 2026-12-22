//! Validation of a manifest against the pack rules.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::error::PackError;
use super::manifest::{Capture, Game, Manifest, Media, MediaKind, Pair, Rights, Variant};
use crate::PACK_SCHEMA;
use crate::policy::{PairId, PairVariants, PairVotes, RawVote, VariantId};

/// A pack that passed every rule. It can only be produced by [`validate`] or [`read_pack`].
#[derive(Debug, Clone, PartialEq)]
pub struct ValidatedPack {
    id: String,
    title: String,
    game: Game,
    rights: Rights,
    pairs: Vec<ValidatedPair>,
}

impl ValidatedPack {
    /// Identifier of the pack.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Human-readable title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The captured game or scene.
    #[must_use]
    pub fn game(&self) -> &Game {
        &self.game
    }

    /// Rights and provenance of the media.
    #[must_use]
    pub fn rights(&self) -> &Rights {
        &self.rights
    }

    /// All pairs, in manifest order.
    #[must_use]
    pub fn pairs(&self) -> &[ValidatedPair] {
        &self.pairs
    }

    /// The distinct settings the pack compares, sorted.
    #[must_use]
    pub fn settings(&self) -> Vec<&str> {
        self.pairs
            .iter()
            .map(|pair| pair.setting.as_str())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    /// The pairs of one setting, in manifest order. Each is a different scene.
    pub fn pairs_for<'a>(&'a self, setting: &'a str) -> impl Iterator<Item = &'a ValidatedPair> {
        self.pairs
            .iter()
            .filter(move |pair| pair.setting == setting)
    }
}

/// A pair that passed every rule.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidatedPair {
    id: PairId,
    setting: String,
    scene: String,
    variants: PairVariants,
    media: BTreeMap<VariantId, Media>,
}

impl ValidatedPair {
    /// Identifier of the pair.
    #[must_use]
    pub fn id(&self) -> &PairId {
        &self.id
    }

    /// The single setting that differs between the variants.
    #[must_use]
    pub fn setting(&self) -> &str {
        &self.setting
    }

    /// The scene name.
    #[must_use]
    pub fn scene(&self) -> &str {
        &self.scene
    }

    /// The two variants, in the pack's fixed order.
    #[must_use]
    pub fn variants(&self) -> &PairVariants {
        &self.variants
    }

    /// The media file of a variant, if the variant belongs to this pair.
    #[must_use]
    pub fn media(&self, variant: &VariantId) -> Option<&Media> {
        self.media.get(variant)
    }

    /// Normalizes raw votes for this pair so they can be passed to the policy module.
    #[must_use]
    pub fn votes(&self, raw: &[RawVote]) -> PairVotes {
        PairVotes {
            pair_id: self.id.clone(),
            variants: self.variants.clone(),
            votes: raw
                .iter()
                .map(|vote| vote.normalize(&self.variants))
                .collect(),
        }
    }
}

/// Parses manifest text and checks its format identifier.
///
/// # Errors
///
/// Returns [`PackError::Parse`] for text that is not a valid manifest and
/// [`PackError::UnsupportedSchema`] for a different format identifier.
pub fn parse_manifest(json: &str) -> Result<Manifest, PackError> {
    let value: Value = serde_json::from_str(json).map_err(|error| parse_error(&error))?;
    match value.get("schema").and_then(Value::as_str) {
        Some(PACK_SCHEMA) => {}
        Some(other) => {
            return Err(PackError::UnsupportedSchema {
                found: other.to_owned(),
            });
        }
        None => {
            return Err(PackError::Parse {
                message: "missing field `schema`".to_owned(),
            });
        }
    }
    serde_json::from_value(value).map_err(|error| parse_error(&error))
}

fn parse_error(error: &serde_json::Error) -> PackError {
    PackError::Parse {
        message: error.to_string(),
    }
}

/// Parses and validates a manifest in one step.
///
/// `available_media` lists the relative paths of the files that were provided next to the
/// manifest. The function does no file access itself.
///
/// # Errors
///
/// Returns every problem found, not just the first.
pub fn read_pack(
    json: &str,
    available_media: &BTreeSet<String>,
) -> Result<ValidatedPack, Vec<PackError>> {
    let manifest = parse_manifest(json).map_err(|error| vec![error])?;
    validate(&manifest, available_media)
}

/// Validates a parsed manifest.
///
/// # Errors
///
/// Returns every problem found, not just the first.
pub fn validate(
    manifest: &Manifest,
    available_media: &BTreeSet<String>,
) -> Result<ValidatedPack, Vec<PackError>> {
    let mut errors = Vec::new();

    check_header(manifest, &mut errors);
    if manifest.pairs.is_empty() {
        errors.push(PackError::NoPairs);
    }

    let mut seen = BTreeSet::new();
    let mut pairs = Vec::new();
    for pair in &manifest.pairs {
        if !seen.insert(pair.id.clone()) {
            errors.push(PackError::DuplicatePair {
                pair_id: pair.id.clone(),
            });
            continue;
        }
        if let Some(valid) = check_pair(pair, available_media, &mut errors) {
            pairs.push(valid);
        }
    }

    check_unique_media(manifest, &mut errors);
    check_consistent_variants(&pairs, &mut errors);

    if errors.is_empty() {
        Ok(ValidatedPack {
            id: manifest.id.clone(),
            title: manifest.title.clone(),
            game: manifest.game.clone(),
            rights: manifest.rights.clone(),
            pairs,
        })
    } else {
        Err(errors)
    }
}

fn check_header(manifest: &Manifest, errors: &mut Vec<PackError>) {
    check_id("pack id", &manifest.id, errors);
    check_text("title", &manifest.title, errors);
    check_text("game name", &manifest.game.name, errors);
    check_text("game build", &manifest.game.build, errors);
    check_text(
        "rights media_license",
        &manifest.rights.media_license,
        errors,
    );
    check_text("rights provenance", &manifest.rights.provenance, errors);
}

fn check_text(what: &str, value: &str, errors: &mut Vec<PackError>) {
    if value.trim().is_empty() {
        errors.push(PackError::EmptyField {
            what: what.to_owned(),
        });
    }
}

fn check_id(what: &'static str, value: &str, errors: &mut Vec<PackError>) {
    let valid = !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if !valid {
        errors.push(PackError::InvalidId {
            what,
            value: value.to_owned(),
        });
    }
}

fn check_pair(
    pair: &Pair,
    available_media: &BTreeSet<String>,
    errors: &mut Vec<PackError>,
) -> Option<ValidatedPair> {
    let before = errors.len();

    check_id("pair id", pair.id.as_str(), errors);
    check_id("setting", &pair.setting, errors);
    check_id("scene", &pair.scene, errors);

    let [first, second] = pair.variants.as_slice() else {
        errors.push(PackError::WrongVariantCount {
            pair_id: pair.id.clone(),
            found: pair.variants.len(),
        });
        return None;
    };

    if first.id == second.id {
        errors.push(PackError::DuplicateVariant {
            pair_id: pair.id.clone(),
            variant: first.id.clone(),
        });
    }
    for variant in [first, second] {
        check_id("variant id", variant.id.as_str(), errors);
        check_variant(pair, variant, available_media, errors);
    }
    compare_variants(pair, first, second, errors);

    if errors.len() > before {
        return None;
    }
    Some(ValidatedPair {
        id: pair.id.clone(),
        setting: pair.setting.clone(),
        scene: pair.scene.clone(),
        variants: PairVariants {
            first: first.id.clone(),
            second: second.id.clone(),
        },
        media: BTreeMap::from([
            (first.id.clone(), first.media.clone()),
            (second.id.clone(), second.media.clone()),
        ]),
    })
}

fn check_variant(
    pair: &Pair,
    variant: &Variant,
    available_media: &BTreeSet<String>,
    errors: &mut Vec<PackError>,
) {
    if is_safe_path(&variant.media.path) {
        if !available_media.contains(&variant.media.path) {
            errors.push(PackError::MissingMedia {
                pair_id: pair.id.clone(),
                variant: variant.id.clone(),
                path: variant.media.path.clone(),
            });
        }
    } else {
        errors.push(PackError::InvalidMediaPath {
            pair_id: pair.id.clone(),
            variant: variant.id.clone(),
            path: variant.media.path.clone(),
        });
    }

    if !is_sha256(&variant.media.sha256) {
        errors.push(PackError::InvalidHash {
            pair_id: pair.id.clone(),
            variant: variant.id.clone(),
        });
    }

    for field in invalid_capture_fields(&variant.capture, variant.media.kind) {
        errors.push(PackError::InvalidCapture {
            pair_id: pair.id.clone(),
            variant: variant.id.clone(),
            field,
        });
    }
}

fn invalid_capture_fields(capture: &Capture, kind: MediaKind) -> Vec<&'static str> {
    let mut fields = Vec::new();
    if capture.resolution.width == 0 || capture.resolution.height == 0 {
        fields.push("resolution");
    }
    match capture.frame_rate {
        Some(rate) if !(rate.is_finite() && rate > 0.0) => fields.push("frame_rate"),
        None if kind == MediaKind::Video => fields.push("frame_rate"),
        _ => {}
    }
    if capture.codec.trim().is_empty() {
        fields.push("codec");
    }
    if capture.route.trim().is_empty() {
        fields.push("route");
    }
    if capture.tool.trim().is_empty() {
        fields.push("tool");
    }
    fields
}

/// Both variants must share everything except the declared setting.
fn compare_variants(pair: &Pair, first: &Variant, second: &Variant, errors: &mut Vec<PackError>) {
    if first.media.kind != second.media.kind {
        errors.push(PackError::MediaKindMismatch {
            pair_id: pair.id.clone(),
        });
    }

    let (a, b) = (&first.capture, &second.capture);
    let differences = [
        ("resolution", a.resolution != b.resolution),
        ("frame_rate", !same_rate(a.frame_rate, b.frame_rate)),
        ("codec", a.codec != b.codec),
        ("route", a.route != b.route),
        ("tool", a.tool != b.tool),
    ];
    for (field, differs) in differences {
        if differs {
            errors.push(PackError::CaptureMismatch {
                pair_id: pair.id.clone(),
                field,
            });
        }
    }

    check_declared_setting(pair, first, second, errors);
}

fn check_declared_setting(
    pair: &Pair,
    first: &Variant,
    second: &Variant,
    errors: &mut Vec<PackError>,
) {
    let declared = pair.setting.as_str();
    let mut both_listed = true;
    for variant in [first, second] {
        if !variant.settings.contains_key(declared) {
            both_listed = false;
            errors.push(PackError::MissingSetting {
                pair_id: pair.id.clone(),
                variant: variant.id.clone(),
                setting: pair.setting.clone(),
            });
        }
    }
    if both_listed && first.settings.get(declared) == second.settings.get(declared) {
        errors.push(PackError::SettingNotChanged {
            pair_id: pair.id.clone(),
        });
    }

    let keys: BTreeSet<&String> = first
        .settings
        .keys()
        .chain(second.settings.keys())
        .collect();
    for key in keys {
        if key != declared && first.settings.get(key) != second.settings.get(key) {
            errors.push(PackError::UndeclaredDifference {
                pair_id: pair.id.clone(),
                setting: key.clone(),
            });
        }
    }
}

fn same_rate(a: Option<f64>, b: Option<f64>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(x), Some(y)) => x.total_cmp(&y).is_eq(),
        _ => false,
    }
}

fn is_safe_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path
            .chars()
            .any(|c| c == '\\' || c == ':' || c.is_control())
        && path
            .split('/')
            .all(|segment| !segment.is_empty() && segment != "." && segment != "..")
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

fn check_unique_media(manifest: &Manifest, errors: &mut Vec<PackError>) {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for variant in manifest.pairs.iter().flat_map(|pair| pair.variants.iter()) {
        *counts.entry(variant.media.path.as_str()).or_default() += 1;
    }
    for (path, count) in counts {
        if count > 1 {
            errors.push(PackError::DuplicateMedia {
                path: path.to_owned(),
            });
        }
    }
}

/// Pairs of one setting must use the same two variant identifiers, so that votes from several
/// scenes can be combined.
fn check_consistent_variants(pairs: &[ValidatedPair], errors: &mut Vec<PackError>) {
    let mut first_seen: BTreeMap<&str, &PairVariants> = BTreeMap::new();
    for pair in pairs {
        match first_seen.get(pair.setting.as_str()) {
            None => {
                first_seen.insert(pair.setting.as_str(), &pair.variants);
            }
            Some(expected) if !expected.same_set(&pair.variants) => {
                errors.push(PackError::InconsistentVariants {
                    setting: pair.setting.clone(),
                    pair_id: pair.id.clone(),
                });
            }
            Some(_) => {}
        }
    }
}
