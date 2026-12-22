//! Vote normalization and setting resolution.
//!
//! The rules are specified in `docs/policy.md`. In short:
//!
//! - A vote is stored against a variant, never against a screen side.
//! - A pair counts only with at least two votes that were shown in both orders.
//! - A stated preference is never overridden by cost.
//! - Consistent ties choose the cheaper variant, and only when its p99 is no worse.
//! - A result is never verified locally and never carries a combined FPS. Those can only come
//!   from a real measurement of a whole preset, which is outside this module (ADR 0002).

mod resolve;
mod types;

pub use resolve::resolve_setting;
pub use types::{
    Choice, Order, PairId, PairVariants, PairVotes, PolicyError, RawChoice, RawVote, Reason,
    SettingCosts, SettingInput, SettingResolution, TimingScope, VariantCost, VariantId,
    Verification, Vote,
};
