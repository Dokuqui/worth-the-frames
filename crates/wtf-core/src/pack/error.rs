//! Errors found while reading or validating a pack.

use std::fmt;

use crate::policy::{PairId, VariantId};

/// A problem that makes a pack unusable. Validation reports all of them at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackError {
    /// The manifest is not valid JSON or does not match the manifest structure.
    Parse {
        /// The parser's message.
        message: String,
    },
    /// The manifest declares a format this build does not understand.
    UnsupportedSchema {
        /// The identifier found in the manifest.
        found: String,
    },
    /// A required text field is empty.
    EmptyField {
        /// Where the field is.
        what: String,
    },
    /// An identifier uses characters other than lowercase letters, digits, `-` and `_`.
    InvalidId {
        /// What kind of identifier it is.
        what: &'static str,
        /// The offending value.
        value: String,
    },
    /// The pack has no pairs.
    NoPairs,
    /// Two pairs share an identifier.
    DuplicatePair {
        /// The repeated identifier.
        pair_id: PairId,
    },
    /// A pair does not have exactly two variants.
    WrongVariantCount {
        /// The offending pair.
        pair_id: PairId,
        /// How many variants it has.
        found: usize,
    },
    /// Both variants of a pair have the same identifier.
    DuplicateVariant {
        /// The offending pair.
        pair_id: PairId,
        /// The repeated identifier.
        variant: VariantId,
    },
    /// A capture value is missing or not usable.
    InvalidCapture {
        /// The offending pair.
        pair_id: PairId,
        /// The offending variant.
        variant: VariantId,
        /// The capture field.
        field: &'static str,
    },
    /// The two variants were captured with different configurations.
    CaptureMismatch {
        /// The offending pair.
        pair_id: PairId,
        /// The capture field that differs.
        field: &'static str,
    },
    /// One variant is an image and the other a video.
    MediaKindMismatch {
        /// The offending pair.
        pair_id: PairId,
    },
    /// A variant does not list the pair's declared setting.
    MissingSetting {
        /// The offending pair.
        pair_id: PairId,
        /// The offending variant.
        variant: VariantId,
        /// The declared setting.
        setting: String,
    },
    /// The declared setting has the same value in both variants.
    SettingNotChanged {
        /// The offending pair.
        pair_id: PairId,
    },
    /// The variants differ in a setting other than the declared one.
    UndeclaredDifference {
        /// The offending pair.
        pair_id: PairId,
        /// The setting that differs without being declared.
        setting: String,
    },
    /// A media path is empty, absolute, contains `..` or is otherwise unsafe.
    InvalidMediaPath {
        /// The offending pair.
        pair_id: PairId,
        /// The offending variant.
        variant: VariantId,
        /// The path as written.
        path: String,
    },
    /// A media hash is not 64 lowercase hex digits.
    InvalidHash {
        /// The offending pair.
        pair_id: PairId,
        /// The offending variant.
        variant: VariantId,
    },
    /// Two variants refer to the same media file.
    DuplicateMedia {
        /// The repeated path.
        path: String,
    },
    /// A media file named by the manifest was not provided.
    MissingMedia {
        /// The offending pair.
        pair_id: PairId,
        /// The offending variant.
        variant: VariantId,
        /// The missing path.
        path: String,
    },
    /// Pairs of one setting do not all use the same two variant identifiers.
    InconsistentVariants {
        /// The setting.
        setting: String,
        /// The pair that differs from the first pair of the setting.
        pair_id: PairId,
    },
}

impl PackError {
    /// A stable, machine-readable code for this kind of error, in `snake_case`. The interface can
    /// match on it. The text from `Display` is for people and may change.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Parse { .. } => "parse",
            Self::UnsupportedSchema { .. } => "unsupported_schema",
            Self::EmptyField { .. } => "empty_field",
            Self::InvalidId { .. } => "invalid_id",
            Self::NoPairs => "no_pairs",
            Self::DuplicatePair { .. } => "duplicate_pair",
            Self::WrongVariantCount { .. } => "wrong_variant_count",
            Self::DuplicateVariant { .. } => "duplicate_variant",
            Self::InvalidCapture { .. } => "invalid_capture",
            Self::CaptureMismatch { .. } => "capture_mismatch",
            Self::MediaKindMismatch { .. } => "media_kind_mismatch",
            Self::MissingSetting { .. } => "missing_setting",
            Self::SettingNotChanged { .. } => "setting_not_changed",
            Self::UndeclaredDifference { .. } => "undeclared_difference",
            Self::InvalidMediaPath { .. } => "invalid_media_path",
            Self::InvalidHash { .. } => "invalid_hash",
            Self::DuplicateMedia { .. } => "duplicate_media",
            Self::MissingMedia { .. } => "missing_media",
            Self::InconsistentVariants { .. } => "inconsistent_variants",
        }
    }
}

impl fmt::Display for PackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse { message } => write!(f, "manifest could not be read: {message}"),
            Self::UnsupportedSchema { found } => {
                write!(
                    f,
                    "unsupported schema {found:?}, expected {}",
                    crate::PACK_SCHEMA
                )
            }
            Self::EmptyField { what } => write!(f, "{what} must not be empty"),
            Self::InvalidId { what, value } => write!(
                f,
                "{what} {value:?} must use only lowercase letters, digits, '-' and '_'"
            ),
            Self::NoPairs => f.write_str("the pack has no pairs"),
            Self::DuplicatePair { pair_id } => write!(f, "pair {pair_id} appears more than once"),
            Self::WrongVariantCount { pair_id, found } => {
                write!(f, "pair {pair_id} has {found} variants, expected exactly 2")
            }
            Self::DuplicateVariant { pair_id, variant } => {
                write!(f, "pair {pair_id} uses variant {variant} twice")
            }
            Self::InvalidCapture {
                pair_id,
                variant,
                field,
            } => write!(
                f,
                "pair {pair_id}, variant {variant}: capture {field} is not usable"
            ),
            Self::CaptureMismatch { pair_id, field } => {
                write!(
                    f,
                    "pair {pair_id}: variants were captured with a different {field}"
                )
            }
            Self::MediaKindMismatch { pair_id } => {
                write!(
                    f,
                    "pair {pair_id}: one variant is an image and the other a video"
                )
            }
            Self::MissingSetting {
                pair_id,
                variant,
                setting,
            } => write!(
                f,
                "pair {pair_id}, variant {variant}: the declared setting {setting} is not listed"
            ),
            Self::SettingNotChanged { pair_id } => {
                write!(
                    f,
                    "pair {pair_id}: the declared setting has the same value in both variants"
                )
            }
            Self::UndeclaredDifference { pair_id, setting } => write!(
                f,
                "pair {pair_id}: variants also differ in setting {setting}, which is not the declared one"
            ),
            Self::InvalidMediaPath {
                pair_id,
                variant,
                path,
            } => write!(
                f,
                "pair {pair_id}, variant {variant}: unsafe media path {path:?}"
            ),
            Self::InvalidHash { pair_id, variant } => write!(
                f,
                "pair {pair_id}, variant {variant}: sha256 must be 64 lowercase hex digits"
            ),
            Self::DuplicateMedia { path } => {
                write!(f, "media file {path:?} is used more than once")
            }
            Self::MissingMedia {
                pair_id,
                variant,
                path,
            } => write!(
                f,
                "pair {pair_id}, variant {variant}: media file {path:?} is missing"
            ),
            Self::InconsistentVariants { setting, pair_id } => write!(
                f,
                "pair {pair_id}: setting {setting} uses different variants than its first pair"
            ),
        }
    }
}

impl std::error::Error for PackError {}
