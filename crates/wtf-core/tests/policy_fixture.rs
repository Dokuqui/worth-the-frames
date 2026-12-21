//! Regression test: the synthetic shadows-tie fixture from `fixtures/shadows-tie.json`.
//!
//! The fixture lists `normalized_votes` as a flat list. This test reads it as the votes of one
//! pair: the first vote in the straight order and the second as its reversed repeat.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;

use serde_json::Value;
use wtf_core::policy::{
    Choice, Order, PairId, PairVariants, PairVotes, Reason, SettingCosts, SettingInput,
    TimingScope, VariantCost, VariantId, Verification, Vote, resolve_setting,
};

const FIXTURE: &str = include_str!("../../../fixtures/shadows-tie.json");

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap()
}

fn number(value: &Value, key: &str) -> f64 {
    value[key].as_f64().unwrap()
}

fn choice(raw: &Value) -> Choice {
    match raw.as_str().unwrap() {
        "tie" => Choice::Tie,
        name => Choice::Variant(VariantId::new(name)),
    }
}

#[test]
fn shadows_tie_fixture_resolves_to_the_cheaper_variant() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let inputs = &fixture["inputs"];
    let expected = &fixture["expected_output"];

    let votes = inputs["normalized_votes"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(index, raw)| Vote {
            order: if index % 2 == 0 {
                Order::Straight
            } else {
                Order::Swapped
            },
            choice: choice(raw),
            repeat_index: u32::try_from(index).unwrap(),
        })
        .collect();

    let mut variants = BTreeMap::new();
    for name in ["high", "ultra"] {
        variants.insert(
            VariantId::new(name),
            VariantCost {
                median_ms: number(&inputs["median_ms"], name),
                p99_ms: number(&inputs["p99_ms"], name),
            },
        );
    }

    let scope = match text(inputs, "scope") {
        "reference" => TimingScope::Reference,
        "local" => TimingScope::Local,
        other => panic!("unknown scope {other}"),
    };

    let setting = SettingInput {
        setting: text(inputs, "setting").to_owned(),
        pairs: vec![PairVotes {
            pair_id: PairId::new("shadows-scene-1"),
            variants: PairVariants {
                first: VariantId::new("high"),
                second: VariantId::new("ultra"),
            },
            votes,
        }],
        costs: Some(SettingCosts { scope, variants }),
    };

    let result = resolve_setting(&setting).unwrap();

    assert_eq!(
        result.candidate,
        Some(VariantId::new(text(expected, "candidate")))
    );
    assert_eq!(result.reason, Reason::TieLowerCost);
    assert_eq!(text(expected, "reason"), "tie_lower_cost");

    // The fixture says the result is not verified locally. The policy output can only be
    // unverified, and it has no field that could hold a combined FPS.
    assert_eq!(expected["verified_locally"], Value::Bool(false));
    assert_eq!(result.verification, Verification::Unverified);
    assert_eq!(expected["combined_fps"], Value::Null);
    assert_eq!(inputs["full_preset_run"], Value::Null);
    assert_eq!(result.scope, Some(TimingScope::Reference));
}
