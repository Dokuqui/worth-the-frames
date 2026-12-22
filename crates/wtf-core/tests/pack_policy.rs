//! A validated pack feeds the policy module: manifest pairs, raw votes and timings in, a
//! recommendation out.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};

use wtf_core::pack::read_pack;
use wtf_core::policy::{
    Order, RawChoice, RawVote, Reason, SettingCosts, SettingInput, TimingScope, VariantCost,
    VariantId, resolve_setting,
};

const FIXTURE: &str = include_str!("../../../fixtures/pack-manifest.json");

fn raw(order: Order, choice: RawChoice, repeat_index: u32) -> RawVote {
    RawVote {
        order,
        choice,
        repeat_index,
    }
}

fn media(manifest: &str) -> BTreeSet<String> {
    let value: serde_json::Value = serde_json::from_str(manifest).unwrap();
    value["pairs"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|pair| pair["variants"].as_array().unwrap().iter())
        .map(|variant| variant["media"]["path"].as_str().unwrap().to_owned())
        .collect()
}

fn costs() -> SettingCosts {
    SettingCosts {
        scope: TimingScope::Reference,
        variants: BTreeMap::from([
            (
                VariantId::new("high"),
                VariantCost {
                    median_ms: 12.0,
                    p99_ms: 17.0,
                },
            ),
            (
                VariantId::new("ultra"),
                VariantCost {
                    median_ms: 15.0,
                    p99_ms: 20.0,
                },
            ),
        ]),
    }
}

#[test]
fn votes_on_pack_pairs_resolve_through_the_policy() {
    let pack = read_pack(FIXTURE, &media(FIXTURE)).unwrap();

    // Every vote is a tie, which is a tie in either order.
    let pairs = pack
        .pairs_for("shadows")
        .map(|pair| {
            pair.votes(&[
                raw(Order::Straight, RawChoice::Tie, 0),
                raw(Order::Swapped, RawChoice::Tie, 1),
            ])
        })
        .collect();

    let result = resolve_setting(&SettingInput {
        setting: "shadows".to_owned(),
        pairs,
        costs: Some(costs()),
    })
    .unwrap();

    assert_eq!(result.reason, Reason::TieLowerCost);
    assert_eq!(result.candidate, Some(VariantId::new("high")));
}

#[test]
fn the_same_choice_in_both_orders_is_a_consistent_preference() {
    let pack = read_pack(FIXTURE, &media(FIXTURE)).unwrap();

    // The first variant is on the left when straight and on the right when swapped, so picking
    // "left" then "right" means the player chose the same variant both times.
    let pairs = pack
        .pairs_for("shadows")
        .map(|pair| {
            pair.votes(&[
                raw(Order::Straight, RawChoice::Left, 0),
                raw(Order::Swapped, RawChoice::Right, 1),
            ])
        })
        .collect();

    let result = resolve_setting(&SettingInput {
        setting: "shadows".to_owned(),
        pairs,
        costs: None,
    })
    .unwrap();

    assert_eq!(result.reason, Reason::Preference);
    assert_eq!(result.candidate, Some(VariantId::new("high")));
}

#[test]
fn picking_the_same_screen_side_in_both_orders_is_a_conflict() {
    let pack = read_pack(FIXTURE, &media(FIXTURE)).unwrap();

    // "Left" both times means the player followed the screen position, not the variant.
    let pairs = pack
        .pairs_for("shadows")
        .map(|pair| {
            pair.votes(&[
                raw(Order::Straight, RawChoice::Left, 0),
                raw(Order::Swapped, RawChoice::Left, 1),
            ])
        })
        .collect();

    let result = resolve_setting(&SettingInput {
        setting: "shadows".to_owned(),
        pairs,
        costs: None,
    })
    .unwrap();

    assert_eq!(result.reason, Reason::Conflict);
    assert_eq!(result.candidate, None);
}
