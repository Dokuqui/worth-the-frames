//! The pack manifest (`wtf.pack/v1`) as it appears on disk.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::policy::{PairId, VariantId};

/// A comparison pack manifest. Unknown fields are rejected so that typos are caught early.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Format identifier. Must be `wtf.pack/v1`.
    pub schema: String,
    /// Identifier of the pack.
    pub id: String,
    /// Human-readable title.
    pub title: String,
    /// The game, or demo scene, the pack was captured from.
    pub game: Game,
    /// Who may do what with the media.
    pub rights: Rights,
    /// The matched pairs.
    pub pairs: Vec<Pair>,
}

impl Manifest {
    /// Returns every media path named by the manifest.
    #[must_use]
    pub fn media_paths(&self) -> BTreeSet<String> {
        self.pairs
            .iter()
            .flat_map(|pair| pair.variants.iter())
            .map(|variant| variant.media.path.clone())
            .collect()
    }
}

/// The game or scene that was captured.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Game {
    /// Name of the game or demo scene.
    pub name: String,
    /// Build or version that was captured.
    pub build: String,
}

/// Rights and provenance of the media. See `ASSETS.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rights {
    /// License of the media, such as `CC0-1.0`, or `local-only` for a pack that must not be shared.
    pub media_license: String,
    /// Who captured the media and how.
    pub provenance: String,
    /// Whether the media may be redistributed with the pack.
    pub redistributable: bool,
}

/// Two variants of one setting in one matched scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    /// Identifier of the pair, unique within the pack.
    pub id: PairId,
    /// The single setting that differs between the variants.
    pub setting: String,
    /// Name of the scene, such as `alley`.
    pub scene: String,
    /// Exactly two variants.
    pub variants: Vec<Variant>,
}

/// One side of a pair.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    /// Identifier of the variant. Must not be shown to the player before voting.
    pub id: VariantId,
    /// The captured media.
    pub media: Media,
    /// How the media was captured.
    pub capture: Capture,
    /// Every game setting that was in effect, by key. Must differ between the variants only in
    /// the pair's declared setting.
    pub settings: BTreeMap<String, String>,
}

/// Whether a variant is a still image or a video clip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    /// A lossless still image.
    Image,
    /// A short video clip.
    Video,
}

/// A media file inside the pack folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Media {
    /// Relative path inside the pack folder, using forward slashes.
    pub path: String,
    /// Image or video.
    pub kind: MediaKind,
    /// SHA-256 of the file as 64 lowercase hex digits.
    pub sha256: String,
}

/// Capture configuration. Both variants of a pair must use the same one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Capture {
    /// Capture resolution in pixels.
    pub resolution: Resolution,
    /// Frames per second. Required for video, optional for images.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_rate: Option<f64>,
    /// Codec or image format, such as `png` or `h264`.
    pub codec: String,
    /// Identifier of the camera route that was followed.
    pub route: String,
    /// The capture tool and its version.
    pub tool: String,
}

/// A resolution in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Resolution {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}
