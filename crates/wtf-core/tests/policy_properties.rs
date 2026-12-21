//! Property tests for the policy module.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;

use proptest::prelude::*;
use wtf_core::policy::{
    Choice, Order, PairId, PairVariants, PairVotes, RawChoice, RawVote, SettingCosts, SettingInput,
    TimingScope, VariantCost, VariantId, Verification, resolve_setting,
};

/// A preference stated in terms of variants, before any screen position is involved.
#[derive(Debug, Clone, Copy)]
enum Underlying {
    First,
    Second,
    Tie,
}

fn variants() -> PairVariants {
    PairVariants {
        first: VariantId::new("high"),
        second: VariantId::new("ultra"),
    }
}

/// What a player clicks to express `underlying` when the pair is shown in `order`.
fn encode(underlying: Underlying, order: Order) -> RawChoice {
    match (underlying, order) {
        (Underlying::Tie, _) => RawChoice::Tie,
        (Underlying::First, Order::Straight) | (Underlying::Second, Order::Swapped) => {
            RawChoice::Left
        }
        (Underlying::First, Order::Swapped) | (Underlying::Second, Order::Straight) => {
            RawChoice::Right
        }
    }
}

fn decode(underlying: Underlying) -> Choice {
    match underlying {
        Underlying::First => Choice::Variant(variants().first),
        Underlying::Second => Choice::Variant(variants().second),
        Underlying::Tie => Choice::Tie,
    }
}

fn underlying() -> impl Strategy<Value = Underlying> {
    prop_oneof![
        Just(Underlying::First),
        Just(Underlying::Second),
        Just(Underlying::Tie)
    ]
}

fn order() -> impl Strategy<Value = Order> {
    prop_oneof![Just(Order::Straight), Just(Order::Swapped)]
}

/// One pair's votes: a list of (underlying choice, order shown).
fn pair_votes() -> impl Strategy<Value = Vec<(Underlying, Order)>> {
    prop::collection::vec((underlying(), order()), 0..5)
}

fn costs() -> impl Strategy<Value = Option<SettingCosts>> {
    let timing = (1.0f64..50.0, 1.0f64..80.0, 1.0f64..50.0, 1.0f64..80.0);
    let scope = prop_oneof![Just(TimingScope::Reference), Just(TimingScope::Local)];
    prop::option::of(
        (scope, timing).prop_map(|(scope, (m1, p1, m2, p2))| SettingCosts {
            scope,
            variants: BTreeMap::from([
                (
                    VariantId::new("high"),
                    VariantCost {
                        median_ms: m1,
                        p99_ms: p1,
                    },
                ),
                (
                    VariantId::new("ultra"),
                    VariantCost {
                        median_ms: m2,
                        p99_ms: p2,
                    },
                ),
            ]),
        }),
    )
}

fn build(
    pairs: &[Vec<(Underlying, Order)>],
    flip: bool,
    costs: Option<SettingCosts>,
) -> SettingInput {
    let pairs = pairs
        .iter()
        .enumerate()
        .map(|(pair_index, votes)| PairVotes {
            pair_id: PairId::new(format!("pair-{pair_index}")),
            variants: variants(),
            votes: votes
                .iter()
                .enumerate()
                .map(|(index, (choice, shown))| {
                    let shown = if flip { shown.flipped() } else { *shown };
                    RawVote {
                        order: shown,
                        choice: encode(*choice, shown),
                        repeat_index: u32::try_from(index).unwrap(),
                    }
                    .normalize(&variants())
                })
                .collect(),
        })
        .collect();
    SettingInput {
        setting: "shadows".to_owned(),
        pairs,
        costs,
    }
}

proptest! {
    /// Normalizing a vote gives the underlying choice, whatever order the pair was shown in.
    #[test]
    fn normalization_ignores_screen_position(choice in underlying(), shown in order()) {
        let raw = RawVote {
            order: shown,
            choice: encode(choice, shown),
            repeat_index: 0,
        };
        prop_assert_eq!(raw.normalize(&variants()).choice, decode(choice));
    }

    /// Showing every pair in the opposite orders never changes the resolved setting.
    #[test]
    fn swapping_every_side_never_changes_the_result(
        pairs in prop::collection::vec(pair_votes(), 0..4),
        costs in costs(),
    ) {
        let straight = resolve_setting(&build(&pairs, false, costs.clone())).unwrap();
        let swapped = resolve_setting(&build(&pairs, true, costs)).unwrap();
        prop_assert_eq!(straight, swapped);
    }

    /// The order in which pairs are listed never changes the resolved setting.
    #[test]
    fn pair_order_never_changes_the_result(
        pairs in prop::collection::vec(pair_votes(), 0..4),
        costs in costs(),
    ) {
        let forward = resolve_setting(&build(&pairs, false, costs.clone())).unwrap();
        let mut reversed_pairs = pairs.clone();
        reversed_pairs.reverse();
        let reversed = resolve_setting(&build(&reversed_pairs, false, costs)).unwrap();
        prop_assert_eq!(forward.candidate, reversed.candidate);
        prop_assert_eq!(forward.reason, reversed.reason);
    }

    /// A candidate exists exactly when the reason is a resolved one, and a result is never
    /// verified.
    #[test]
    fn candidate_matches_reason_and_is_never_verified(
        pairs in prop::collection::vec(pair_votes(), 0..4),
        costs in costs(),
    ) {
        let result = resolve_setting(&build(&pairs, false, costs)).unwrap();
        prop_assert_eq!(result.candidate.is_some(), result.reason.is_resolved());
        prop_assert_eq!(result.verification, Verification::Unverified);
    }
}
