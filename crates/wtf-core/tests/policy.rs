//! Behavior tests for the policy module: one test per rule row in `docs/policy.md`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;

use wtf_core::policy::{
    Choice, Order, PairId, PairVariants, PairVotes, PolicyError, RawChoice, RawVote, Reason,
    SettingCosts, SettingInput, TimingScope, VariantCost, VariantId, Verification, Vote,
    resolve_setting,
};

fn id(name: &str) -> VariantId {
    VariantId::new(name)
}

fn variants() -> PairVariants {
    PairVariants {
        first: id("high"),
        second: id("ultra"),
    }
}

fn vote(order: Order, choice: &Choice, repeat_index: u32) -> Vote {
    Vote {
        order,
        choice: choice.clone(),
        repeat_index,
    }
}

fn prefer(name: &str) -> Choice {
    Choice::Variant(id(name))
}

/// A pair with the given choices, alternating the shown order so a reversed repeat exists.
fn pair(pair_id: &str, choices: &[Choice]) -> PairVotes {
    let votes = choices
        .iter()
        .enumerate()
        .map(|(index, choice)| {
            let order = if index % 2 == 0 {
                Order::Straight
            } else {
                Order::Swapped
            };
            vote(order, choice, u32::try_from(index).unwrap())
        })
        .collect();
    PairVotes {
        pair_id: PairId::new(pair_id),
        variants: variants(),
        votes,
    }
}

fn cost(median_ms: f64, p99_ms: f64) -> VariantCost {
    VariantCost { median_ms, p99_ms }
}

fn costs(scope: TimingScope, high: VariantCost, ultra: VariantCost) -> SettingCosts {
    SettingCosts {
        scope,
        variants: BTreeMap::from([(id("high"), high), (id("ultra"), ultra)]),
    }
}

fn input(pairs: Vec<PairVotes>, costs: Option<SettingCosts>) -> SettingInput {
    SettingInput {
        setting: "shadows".to_owned(),
        pairs,
        costs,
    }
}

fn standard_costs() -> SettingCosts {
    costs(TimingScope::Reference, cost(12.0, 17.0), cost(15.0, 20.0))
}

// --- Normalization ---------------------------------------------------------------------------

#[test]
fn same_underlying_choice_survives_a_side_swap() {
    let pair_variants = variants();
    let left_when_straight = RawVote {
        order: Order::Straight,
        choice: RawChoice::Left,
        repeat_index: 0,
    };
    let right_when_swapped = RawVote {
        order: Order::Swapped,
        choice: RawChoice::Right,
        repeat_index: 1,
    };
    assert_eq!(
        left_when_straight.normalize(&pair_variants).choice,
        right_when_swapped.normalize(&pair_variants).choice
    );
    assert_eq!(
        left_when_straight.normalize(&pair_variants).choice,
        prefer("high")
    );
}

#[test]
fn opposite_screen_positions_in_swapped_orders_pick_the_other_variant() {
    let pair_variants = variants();
    let right_when_straight = RawVote {
        order: Order::Straight,
        choice: RawChoice::Right,
        repeat_index: 0,
    };
    let left_when_swapped = RawVote {
        order: Order::Swapped,
        choice: RawChoice::Left,
        repeat_index: 1,
    };
    assert_eq!(
        right_when_straight.normalize(&pair_variants).choice,
        prefer("ultra")
    );
    assert_eq!(
        left_when_swapped.normalize(&pair_variants).choice,
        prefer("ultra")
    );
}

#[test]
fn a_tie_stays_a_tie_in_either_order() {
    let pair_variants = variants();
    for order in [Order::Straight, Order::Swapped] {
        let raw = RawVote {
            order,
            choice: RawChoice::Tie,
            repeat_index: 0,
        };
        assert_eq!(raw.normalize(&pair_variants).choice, Choice::Tie);
    }
}

// --- Per pair --------------------------------------------------------------------------------

#[test]
fn a_single_vote_is_insufficient() {
    let result = resolve_setting(&input(vec![pair("p1", &[prefer("ultra")])], None)).unwrap();
    assert_eq!(result.reason, Reason::InsufficientVotes);
    assert_eq!(result.candidate, None);
}

#[test]
fn two_votes_in_the_same_order_are_insufficient() {
    let same_order = PairVotes {
        pair_id: PairId::new("p1"),
        variants: variants(),
        votes: vec![
            vote(Order::Straight, &prefer("ultra"), 0),
            vote(Order::Straight, &prefer("ultra"), 1),
        ],
    };
    let result = resolve_setting(&input(vec![same_order], None)).unwrap();
    assert_eq!(result.reason, Reason::InsufficientVotes);
}

#[test]
fn a_pair_without_votes_is_insufficient() {
    let result = resolve_setting(&input(vec![pair("p1", &[])], None)).unwrap();
    assert_eq!(result.reason, Reason::InsufficientVotes);
}

#[test]
fn a_setting_without_pairs_is_insufficient() {
    let result = resolve_setting(&input(vec![], None)).unwrap();
    assert_eq!(result.reason, Reason::InsufficientVotes);
    assert_eq!(result.candidate, None);
}

#[test]
fn opposite_preferences_on_a_repeat_stay_unresolved() {
    let pairs = vec![pair("p1", &[prefer("high"), prefer("ultra")])];
    let result = resolve_setting(&input(pairs, Some(standard_costs()))).unwrap();
    assert_eq!(result.reason, Reason::Conflict);
    assert_eq!(result.candidate, None);
}

#[test]
fn a_preference_followed_by_a_tie_is_inconsistent() {
    let pairs = vec![pair("p1", &[prefer("ultra"), Choice::Tie])];
    let result = resolve_setting(&input(pairs, Some(standard_costs()))).unwrap();
    assert_eq!(result.reason, Reason::Inconsistent);
    assert_eq!(result.candidate, None);
}

#[test]
fn a_tie_followed_by_a_preference_is_inconsistent() {
    let pairs = vec![pair("p1", &[Choice::Tie, prefer("high")])];
    let result = resolve_setting(&input(pairs, None)).unwrap();
    assert_eq!(result.reason, Reason::Inconsistent);
}

#[test]
fn a_conflict_is_reported_even_when_a_tie_is_also_present() {
    let pairs = vec![pair(
        "p1",
        &[
            prefer("high"),
            Choice::Tie,
            prefer("ultra"),
            prefer("ultra"),
        ],
    )];
    let result = resolve_setting(&input(pairs, None)).unwrap();
    assert_eq!(result.reason, Reason::Conflict);
}

// --- Per setting -----------------------------------------------------------------------------

#[test]
fn both_scenes_preferring_the_same_variant_is_a_preference() {
    let pairs = vec![
        pair("scene1", &[prefer("ultra"), prefer("ultra")]),
        pair("scene2", &[prefer("ultra"), prefer("ultra")]),
    ];
    let result = resolve_setting(&input(pairs, Some(standard_costs()))).unwrap();
    assert_eq!(result.reason, Reason::Preference);
    assert_eq!(result.candidate, Some(id("ultra")));
}

#[test]
fn a_preference_is_not_overridden_by_cost() {
    // Ultra costs more in both median and p99, and is still chosen because it was preferred.
    let pairs = vec![pair("scene1", &[prefer("ultra"), prefer("ultra")])];
    let result = resolve_setting(&input(pairs, Some(standard_costs()))).unwrap();
    assert_eq!(result.candidate, Some(id("ultra")));
}

#[test]
fn a_preference_in_one_scene_and_a_tie_in_the_other_is_kept() {
    let pairs = vec![
        pair("scene1", &[prefer("ultra"), prefer("ultra")]),
        pair("scene2", &[Choice::Tie, Choice::Tie]),
    ];
    let result = resolve_setting(&input(pairs, Some(standard_costs()))).unwrap();
    assert_eq!(result.reason, Reason::PreferenceOneScene);
    assert_eq!(result.candidate, Some(id("ultra")));
}

#[test]
fn scenes_preferring_different_variants_conflict() {
    let pairs = vec![
        pair("scene1", &[prefer("high"), prefer("high")]),
        pair("scene2", &[prefer("ultra"), prefer("ultra")]),
    ];
    let result = resolve_setting(&input(pairs, Some(standard_costs()))).unwrap();
    assert_eq!(result.reason, Reason::SceneConflict);
    assert_eq!(result.candidate, None);
}

#[test]
fn an_unresolved_pair_blocks_the_whole_setting() {
    let pairs = vec![
        pair("scene1", &[prefer("ultra"), prefer("ultra")]),
        pair("scene2", &[prefer("ultra")]),
    ];
    let result = resolve_setting(&input(pairs, None)).unwrap();
    assert_eq!(result.reason, Reason::InsufficientVotes);
    assert_eq!(result.candidate, None);
}

#[test]
fn the_most_severe_unresolved_reason_is_reported() {
    let pairs = vec![
        pair("scene1", &[prefer("ultra")]),
        pair("scene2", &[prefer("high"), prefer("ultra")]),
    ];
    let result = resolve_setting(&input(pairs, None)).unwrap();
    assert_eq!(result.reason, Reason::Conflict);
}

#[test]
fn consistent_ties_choose_the_cheaper_variant_when_p99_is_no_worse() {
    let pairs = vec![pair("scene1", &[Choice::Tie, Choice::Tie])];
    let result = resolve_setting(&input(pairs, Some(standard_costs()))).unwrap();
    assert_eq!(result.reason, Reason::TieLowerCost);
    assert_eq!(result.candidate, Some(id("high")));
}

#[test]
fn the_cheaper_variant_may_be_the_second_one() {
    let pairs = vec![pair("scene1", &[Choice::Tie, Choice::Tie])];
    let flipped = costs(TimingScope::Local, cost(15.0, 20.0), cost(12.0, 17.0));
    let result = resolve_setting(&input(pairs, Some(flipped))).unwrap();
    assert_eq!(result.reason, Reason::TieLowerCost);
    assert_eq!(result.candidate, Some(id("ultra")));
}

#[test]
fn equal_p99_still_allows_the_cheaper_variant() {
    let pairs = vec![pair("scene1", &[Choice::Tie, Choice::Tie])];
    let equal_p99 = costs(TimingScope::Reference, cost(12.0, 20.0), cost(15.0, 20.0));
    let result = resolve_setting(&input(pairs, Some(equal_p99))).unwrap();
    assert_eq!(result.reason, Reason::TieLowerCost);
    assert_eq!(result.candidate, Some(id("high")));
}

#[test]
fn ties_with_a_worse_p99_on_the_cheaper_variant_are_a_mixed_tradeoff() {
    let pairs = vec![pair("scene1", &[Choice::Tie, Choice::Tie])];
    let mixed = costs(TimingScope::Reference, cost(12.0, 25.0), cost(15.0, 20.0));
    let result = resolve_setting(&input(pairs, Some(mixed))).unwrap();
    assert_eq!(result.reason, Reason::MixedTradeoff);
    assert_eq!(result.candidate, None);
}

#[test]
fn ties_without_timing_data_are_unresolved() {
    let pairs = vec![pair("scene1", &[Choice::Tie, Choice::Tie])];
    let result = resolve_setting(&input(pairs, None)).unwrap();
    assert_eq!(result.reason, Reason::NoTiming);
    assert_eq!(result.candidate, None);
}

#[test]
fn ties_with_timing_for_only_one_variant_are_unresolved() {
    let pairs = vec![pair("scene1", &[Choice::Tie, Choice::Tie])];
    let partial = SettingCosts {
        scope: TimingScope::Local,
        variants: BTreeMap::from([(id("high"), cost(12.0, 17.0))]),
    };
    let result = resolve_setting(&input(pairs, Some(partial))).unwrap();
    assert_eq!(result.reason, Reason::NoTiming);
}

#[test]
fn ties_with_equal_medians_have_no_cost_difference() {
    let pairs = vec![pair("scene1", &[Choice::Tie, Choice::Tie])];
    let equal = costs(TimingScope::Reference, cost(12.0, 17.0), cost(12.0, 20.0));
    let result = resolve_setting(&input(pairs, Some(equal))).unwrap();
    assert_eq!(result.reason, Reason::NoCostDifference);
    assert_eq!(result.candidate, None);
}

// --- Invariants ------------------------------------------------------------------------------

#[test]
fn results_are_never_verified() {
    let pairs = vec![pair("scene1", &[Choice::Tie, Choice::Tie])];
    let result = resolve_setting(&input(pairs, Some(standard_costs()))).unwrap();
    assert_eq!(result.verification, Verification::Unverified);
}

#[test]
fn the_timing_scope_is_kept_on_the_result() {
    let pairs = vec![pair("scene1", &[Choice::Tie, Choice::Tie])];
    let local = costs(TimingScope::Local, cost(12.0, 17.0), cost(15.0, 20.0));
    let result = resolve_setting(&input(pairs, Some(local))).unwrap();
    assert_eq!(result.scope, Some(TimingScope::Local));

    let reference = resolve_setting(&input(
        vec![pair("scene1", &[Choice::Tie, Choice::Tie])],
        Some(standard_costs()),
    ))
    .unwrap();
    assert_eq!(reference.scope, Some(TimingScope::Reference));

    let none = resolve_setting(&input(vec![pair("scene1", &[Choice::Tie])], None)).unwrap();
    assert_eq!(none.scope, None);
}

// --- Invalid input ---------------------------------------------------------------------------

#[test]
fn identical_variants_are_rejected() {
    let mut bad = pair("p1", &[Choice::Tie, Choice::Tie]);
    bad.variants = PairVariants {
        first: id("high"),
        second: id("high"),
    };
    let error = resolve_setting(&input(vec![bad], None)).unwrap_err();
    assert_eq!(
        error,
        PolicyError::IdenticalVariants {
            pair_id: PairId::new("p1")
        }
    );
}

#[test]
fn a_vote_for_an_unknown_variant_is_rejected() {
    let bad = pair("p1", &[prefer("medium"), prefer("medium")]);
    let error = resolve_setting(&input(vec![bad], None)).unwrap_err();
    assert_eq!(
        error,
        PolicyError::UnknownVariant {
            pair_id: PairId::new("p1"),
            variant: id("medium"),
        }
    );
}

#[test]
fn pairs_with_different_variants_in_one_setting_are_rejected() {
    let mut other = pair("scene2", &[Choice::Tie, Choice::Tie]);
    other.variants = PairVariants {
        first: id("medium"),
        second: id("ultra"),
    };
    let pairs = vec![pair("scene1", &[Choice::Tie, Choice::Tie]), other];
    let error = resolve_setting(&input(pairs, None)).unwrap_err();
    assert_eq!(
        error,
        PolicyError::MismatchedVariants {
            pair_id: PairId::new("scene2")
        }
    );
}

#[test]
fn the_same_variants_in_a_different_order_are_accepted() {
    let mut other = pair("scene2", &[Choice::Tie, Choice::Tie]);
    other.variants = PairVariants {
        first: id("ultra"),
        second: id("high"),
    };
    let pairs = vec![pair("scene1", &[Choice::Tie, Choice::Tie]), other];
    let result = resolve_setting(&input(pairs, Some(standard_costs()))).unwrap();
    assert_eq!(result.reason, Reason::TieLowerCost);
}

#[test]
fn non_positive_or_non_finite_timings_are_rejected() {
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let pairs = vec![pair("scene1", &[Choice::Tie, Choice::Tie])];
        let broken = costs(TimingScope::Reference, cost(bad, 17.0), cost(15.0, 20.0));
        let error = resolve_setting(&input(pairs, Some(broken))).unwrap_err();
        assert_eq!(
            error,
            PolicyError::InvalidCost {
                variant: id("high")
            }
        );
    }
}

#[test]
fn a_p99_that_is_not_positive_is_rejected() {
    let pairs = vec![pair("scene1", &[Choice::Tie, Choice::Tie])];
    let broken = costs(TimingScope::Reference, cost(12.0, 17.0), cost(15.0, -3.0));
    let error = resolve_setting(&input(pairs, Some(broken))).unwrap_err();
    assert_eq!(
        error,
        PolicyError::InvalidCost {
            variant: id("ultra")
        }
    );
}

#[test]
fn error_messages_name_the_pair_and_variant() {
    let error = PolicyError::UnknownVariant {
        pair_id: PairId::new("p1"),
        variant: id("medium"),
    };
    let message = error.to_string();
    assert!(message.contains("p1"));
    assert!(message.contains("medium"));
}
