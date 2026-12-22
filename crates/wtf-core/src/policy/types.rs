//! Types used by the policy module.

use std::collections::BTreeMap;
use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Opaque identifier of one variant of a pair, such as `high` or `ultra`.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct VariantId(String);

impl VariantId {
    /// Creates an identifier from any string-like value.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Returns the identifier as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for VariantId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Identifier of a pair, unique within a pack.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct PairId(String);

impl PairId {
    /// Creates an identifier from any string-like value.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Returns the identifier as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PairId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The two variants of a pair. Which is "first" and which is "second" is arbitrary but fixed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PairVariants {
    /// The variant shown on the left when the order is [`Order::Straight`].
    pub first: VariantId,
    /// The variant shown on the right when the order is [`Order::Straight`].
    pub second: VariantId,
}

impl PairVariants {
    /// Returns true when `id` is one of the two variants.
    #[must_use]
    pub fn contains(&self, id: &VariantId) -> bool {
        &self.first == id || &self.second == id
    }

    /// Returns true when both pairs hold the same two variants, in either order.
    #[must_use]
    pub fn same_set(&self, other: &Self) -> bool {
        (self.first == other.first && self.second == other.second)
            || (self.first == other.second && self.second == other.first)
    }
}

/// Which variant was shown on which side for one vote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    /// The first variant was on the left.
    Straight,
    /// The first variant was on the right.
    Swapped,
}

impl Order {
    /// Returns the opposite order.
    #[must_use]
    pub fn flipped(self) -> Self {
        match self {
            Self::Straight => Self::Swapped,
            Self::Swapped => Self::Straight,
        }
    }
}

/// What the player clicked, as a screen position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RawChoice {
    /// The left side looked better.
    Left,
    /// The right side looked better.
    Right,
    /// No preference.
    Tie,
}

/// A vote as the interface records it: a screen position and the order shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RawVote {
    /// Which variant was on which side.
    pub order: Order,
    /// What the player picked.
    pub choice: RawChoice,
    /// Index of this vote within its pair, starting at zero.
    pub repeat_index: u32,
}

/// A vote resolved to a variant, independent of screen position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Choice {
    /// The player preferred this variant.
    Variant(VariantId),
    /// The player had no preference.
    Tie,
}

/// A normalized vote.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vote {
    /// The order this vote was shown in. Kept so a reversed repeat can be checked.
    pub order: Order,
    /// The choice, resolved to a variant or a tie.
    pub choice: Choice,
    /// Index of this vote within its pair.
    pub repeat_index: u32,
}

impl RawVote {
    /// Resolves the screen position to a variant. The same underlying choice gives the same
    /// result whichever order the pair was shown in.
    #[must_use]
    pub fn normalize(&self, variants: &PairVariants) -> Vote {
        let choice = match (self.choice, self.order) {
            (RawChoice::Tie, _) => Choice::Tie,
            (RawChoice::Left, Order::Straight) | (RawChoice::Right, Order::Swapped) => {
                Choice::Variant(variants.first.clone())
            }
            (RawChoice::Right, Order::Straight) | (RawChoice::Left, Order::Swapped) => {
                Choice::Variant(variants.second.clone())
            }
        };
        Vote {
            order: self.order,
            choice,
            repeat_index: self.repeat_index,
        }
    }
}

/// All votes cast for one pair.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairVotes {
    /// The pair these votes belong to.
    pub pair_id: PairId,
    /// The two variants of the pair.
    pub variants: PairVariants,
    /// Normalized votes: the first plus at least one repeat in the opposite order.
    pub votes: Vec<Vote>,
}

/// Where timing numbers came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TimingScope {
    /// Measured on other hardware. Must not be presented as the player's own performance.
    Reference,
    /// Measured on the player's own hardware.
    Local,
}

/// Summary of presentation intervals for one variant, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct VariantCost {
    /// Median interval.
    pub median_ms: f64,
    /// Nearest-rank 99th percentile interval.
    pub p99_ms: f64,
}

/// Timing summaries for the variants of one setting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SettingCosts {
    /// Where the numbers came from.
    pub scope: TimingScope,
    /// Cost per variant.
    pub variants: BTreeMap<VariantId, VariantCost>,
}

/// Everything needed to resolve one setting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettingInput {
    /// Key of the setting, such as `shadows`.
    pub setting: String,
    /// One entry per matched pair (for example one per scene) of this setting.
    pub pairs: Vec<PairVotes>,
    /// Timing summaries, when available.
    pub costs: Option<SettingCosts>,
}

/// Why a setting resolved the way it did.
///
/// The declaration order is meaningful: resolved reasons come first, then unresolved reasons
/// from most to least severe. When several pairs are unresolved, the lowest reason is reported.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    /// Every pair preferred the same variant.
    Preference,
    /// Some pairs preferred one variant and the rest tied.
    PreferenceOneScene,
    /// Every pair tied and the cheaper variant is not worse at p99.
    TieLowerCost,
    /// A pair received different variants across its votes.
    Conflict,
    /// A pair received a variant preference once and a tie another time.
    Inconsistent,
    /// A pair has fewer than two votes, or no vote in the opposite order.
    InsufficientVotes,
    /// Different pairs preferred different variants.
    SceneConflict,
    /// Every pair tied, but the cheaper variant has a worse p99.
    MixedTradeoff,
    /// Every pair tied and timing data is missing.
    NoTiming,
    /// Every pair tied and the medians are equal.
    NoCostDifference,
}

impl Reason {
    /// Returns true for reasons that come with a candidate variant.
    #[must_use]
    pub fn is_resolved(self) -> bool {
        matches!(
            self,
            Self::Preference | Self::PreferenceOneScene | Self::TieLowerCost
        )
    }
}

/// Verification state of a result.
///
/// The policy module can only produce [`Verification::Unverified`]. Verification requires a
/// measured full-preset run, which belongs to the report module. There is deliberately no
/// predicted combined FPS anywhere in this module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Verification {
    /// Not verified on local hardware.
    Unverified,
}

/// The outcome for one setting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SettingResolution {
    /// Key of the setting.
    pub setting: String,
    /// The suggested variant, present exactly when the reason is a resolved one.
    pub candidate: Option<VariantId>,
    /// Why the setting resolved this way.
    pub reason: Reason,
    /// Scope of the timing data that was supplied, if any.
    pub scope: Option<TimingScope>,
    /// Always unverified at this stage.
    pub verification: Verification,
}

/// Invalid input to the policy module. These are caller errors, not unresolved settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyError {
    /// The two variants of a pair are the same.
    IdenticalVariants {
        /// The offending pair.
        pair_id: PairId,
    },
    /// A vote names a variant that is not part of its pair.
    UnknownVariant {
        /// The offending pair.
        pair_id: PairId,
        /// The unexpected variant.
        variant: VariantId,
    },
    /// Pairs of one setting do not share the same two variants.
    MismatchedVariants {
        /// The offending pair.
        pair_id: PairId,
    },
    /// A timing value is not a finite number greater than zero.
    InvalidCost {
        /// The variant with the invalid timing.
        variant: VariantId,
    },
}

impl PolicyError {
    /// A stable, machine-readable code for this kind of error, in `snake_case`.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::IdenticalVariants { .. } => "identical_variants",
            Self::UnknownVariant { .. } => "unknown_variant",
            Self::MismatchedVariants { .. } => "mismatched_variants",
            Self::InvalidCost { .. } => "invalid_cost",
        }
    }
}

impl fmt::Display for PolicyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IdenticalVariants { pair_id } => {
                write!(f, "pair {pair_id} has identical variants")
            }
            Self::UnknownVariant { pair_id, variant } => {
                write!(f, "pair {pair_id} has a vote for unknown variant {variant}")
            }
            Self::MismatchedVariants { pair_id } => {
                write!(
                    f,
                    "pair {pair_id} does not use the same variants as the setting"
                )
            }
            Self::InvalidCost { variant } => {
                write!(
                    f,
                    "variant {variant} has a timing that is not a positive number"
                )
            }
        }
    }
}

impl std::error::Error for PolicyError {}
