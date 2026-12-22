//! Behavior tests for the JSON bridge used by the browser app.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use serde_json::{Value, json};
use wtf_core::bridge;

const FIXTURE: &str = include_str!("../../../fixtures/pack-manifest.json");

fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn media_json() -> String {
    let manifest: Value = serde_json::from_str(FIXTURE).unwrap();
    let paths: Vec<&str> = manifest["pairs"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|pair| pair["variants"].as_array().unwrap().iter())
        .map(|variant| variant["media"]["path"].as_str().unwrap())
        .collect();
    serde_json::to_string(&paths).unwrap()
}

fn codes(result: &Value) -> Vec<&str> {
    result["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|error| error["code"].as_str().unwrap())
        .collect()
}

// --- versions --------------------------------------------------------------------------------

#[test]
fn versions_reports_the_supported_formats() {
    let result = parse(&bridge::versions());
    assert_eq!(result["ok"], json!(true));
    assert_eq!(result["value"]["pack_schema"], json!("wtf.pack/v1"));
    assert_eq!(result["value"]["report_schema"], json!("wtf.report/v1"));
    assert!(result["value"]["core_version"].is_string());
}

// --- read_pack -------------------------------------------------------------------------------

#[test]
fn a_valid_pack_comes_back_as_pack_info() {
    let result = parse(&bridge::read_pack(FIXTURE, &media_json()));
    assert_eq!(result["ok"], json!(true));

    let pack = &result["value"];
    assert_eq!(pack["id"], json!("synthetic-demo"));
    assert_eq!(pack["settings"], json!(["shadows"]));
    assert_eq!(pack["redistributable"], json!(true));

    let pairs = pack["pairs"].as_array().unwrap();
    assert_eq!(pairs.len(), 2);
    assert_eq!(pairs[0]["id"], json!("shadows-alley"));
    assert_eq!(pairs[0]["variants"][0]["id"], json!("high"));
    assert_eq!(pairs[0]["variants"][1]["id"], json!("ultra"));
    assert_eq!(
        pairs[0]["variants"][1]["media"]["path"],
        json!("media/shadows-alley-ultra.png")
    );
    assert_eq!(pairs[0]["variants"][0]["media"]["kind"], json!("image"));
    assert_eq!(pairs[1]["variants"][0]["media"]["kind"], json!("video"));
}

#[test]
fn pack_info_does_not_leak_the_capture_settings() {
    // The settings map names the compared setting's value for each variant, which would reveal
    // which side is which. It must not reach the interface.
    let text = bridge::read_pack(FIXTURE, &media_json());
    assert!(!text.contains("\"textures\""));
    assert!(!text.contains("alley-route-1"));
}

#[test]
fn problems_come_back_with_codes_and_messages() {
    let mut manifest = parse(FIXTURE);
    manifest["pairs"][0]["variants"][1]["capture"]["codec"] = json!("jpeg");
    let result = parse(&bridge::read_pack(&manifest.to_string(), &media_json()));

    assert_eq!(result["ok"], json!(false));
    assert_eq!(codes(&result), vec!["capture_mismatch"]);
    let message = result["errors"][0]["message"].as_str().unwrap();
    assert!(message.contains("shadows-alley"));
    assert!(message.contains("codec"));
}

#[test]
fn every_problem_is_reported_in_one_call() {
    let mut manifest = parse(FIXTURE);
    manifest["pairs"][0]["variants"][1]["capture"]["codec"] = json!("jpeg");
    manifest["pairs"][1]["variants"][1]["settings"]["textures"] = json!("ultra");
    let result = parse(&bridge::read_pack(&manifest.to_string(), &media_json()));
    let found = codes(&result);
    assert!(found.contains(&"capture_mismatch"));
    assert!(found.contains(&"undeclared_difference"));
}

#[test]
fn a_missing_file_is_reported() {
    let result = parse(&bridge::read_pack(FIXTURE, "[]"));
    assert_eq!(result["ok"], json!(false));
    assert!(codes(&result).contains(&"missing_media"));
}

#[test]
fn unreadable_manifest_text_is_a_parse_error() {
    let result = parse(&bridge::read_pack("not json", "[]"));
    assert_eq!(codes(&result), vec!["parse"]);
}

#[test]
fn a_bad_media_list_is_an_invalid_input_error() {
    for bad in ["not json", "{}", "[1, 2]", "\"media/x.png\""] {
        let result = parse(&bridge::read_pack(FIXTURE, bad));
        assert_eq!(result["ok"], json!(false), "{bad}");
        assert_eq!(codes(&result), vec!["invalid_input"], "{bad}");
    }
}

// --- resolve_setting -------------------------------------------------------------------------

fn resolve_input(votes: &Value, costs: &Value) -> String {
    json!({
        "setting": "shadows",
        "pairs": [{
            "pair_id": "shadows-alley",
            "variants": { "first": "high", "second": "ultra" },
            "votes": votes
        }],
        "costs": costs
    })
    .to_string()
}

fn standard_costs() -> Value {
    json!({
        "scope": "reference",
        "variants": {
            "high": { "median_ms": 12.0, "p99_ms": 17.0 },
            "ultra": { "median_ms": 15.0, "p99_ms": 20.0 }
        }
    })
}

#[test]
fn raw_votes_are_normalized_before_resolving() {
    // Left when straight and right when swapped is the same variant both times.
    let votes = json!([
        { "order": "straight", "choice": "left", "repeat_index": 0 },
        { "order": "swapped", "choice": "right", "repeat_index": 1 }
    ]);
    let result = parse(&bridge::resolve_setting(&resolve_input(
        &votes,
        &Value::Null,
    )));
    assert_eq!(result["ok"], json!(true));
    assert_eq!(result["value"]["candidate"], json!("high"));
    assert_eq!(result["value"]["reason"], json!("preference"));
    assert_eq!(result["value"]["verification"], json!("unverified"));
}

#[test]
fn picking_the_same_screen_side_twice_is_a_conflict() {
    let votes = json!([
        { "order": "straight", "choice": "left", "repeat_index": 0 },
        { "order": "swapped", "choice": "left", "repeat_index": 1 }
    ]);
    let result = parse(&bridge::resolve_setting(&resolve_input(
        &votes,
        &Value::Null,
    )));
    assert_eq!(result["value"]["candidate"], Value::Null);
    assert_eq!(result["value"]["reason"], json!("conflict"));
}

#[test]
fn ties_use_the_supplied_costs_and_keep_their_scope() {
    let votes = json!([
        { "order": "straight", "choice": "tie", "repeat_index": 0 },
        { "order": "swapped", "choice": "tie", "repeat_index": 1 }
    ]);
    let result = parse(&bridge::resolve_setting(&resolve_input(
        &votes,
        &standard_costs(),
    )));
    assert_eq!(result["value"]["candidate"], json!("high"));
    assert_eq!(result["value"]["reason"], json!("tie_lower_cost"));
    assert_eq!(result["value"]["scope"], json!("reference"));
}

#[test]
fn ties_without_costs_are_unresolved() {
    let votes = json!([
        { "order": "straight", "choice": "tie", "repeat_index": 0 },
        { "order": "swapped", "choice": "tie", "repeat_index": 1 }
    ]);
    let result = parse(&bridge::resolve_setting(&resolve_input(
        &votes,
        &Value::Null,
    )));
    assert_eq!(result["value"]["reason"], json!("no_timing"));
    assert_eq!(result["value"]["candidate"], Value::Null);
}

#[test]
fn the_result_has_no_field_for_a_combined_fps() {
    let votes = json!([
        { "order": "straight", "choice": "tie", "repeat_index": 0 },
        { "order": "swapped", "choice": "tie", "repeat_index": 1 }
    ]);
    let text = bridge::resolve_setting(&resolve_input(&votes, &standard_costs()));
    assert!(!text.contains("fps"));
}

#[test]
fn policy_errors_come_back_with_codes() {
    // A timing of zero is invalid input, not an unresolved setting.
    let votes = json!([
        { "order": "straight", "choice": "tie", "repeat_index": 0 },
        { "order": "swapped", "choice": "tie", "repeat_index": 1 }
    ]);
    let mut costs = standard_costs();
    costs["variants"]["high"]["median_ms"] = json!(0.0);
    let result = parse(&bridge::resolve_setting(&resolve_input(&votes, &costs)));
    assert_eq!(result["ok"], json!(false));
    assert_eq!(codes(&result), vec!["invalid_cost"]);
}

#[test]
fn a_vote_for_an_unknown_variant_is_an_error() {
    let mut input = parse(&resolve_input(&json!([]), &Value::Null));
    input["variants"] = Value::Null;
    input["pairs"][0]["variants"] = json!({ "first": "high", "second": "high" });
    let result = parse(&bridge::resolve_setting(&input.to_string()));
    assert_eq!(codes(&result), vec!["identical_variants"]);
}

#[test]
fn malformed_resolve_input_is_an_invalid_input_error() {
    for bad in ["not json", "{}", "[]", r#"{"setting": 3}"#] {
        let result = parse(&bridge::resolve_setting(bad));
        assert_eq!(result["ok"], json!(false), "{bad}");
        assert_eq!(codes(&result), vec!["invalid_input"], "{bad}");
    }
}

#[test]
fn an_unknown_choice_is_an_invalid_input_error() {
    let votes = json!([{ "order": "straight", "choice": "middle", "repeat_index": 0 }]);
    let result = parse(&bridge::resolve_setting(&resolve_input(
        &votes,
        &Value::Null,
    )));
    assert_eq!(codes(&result), vec!["invalid_input"]);
}

// --- Error codes -----------------------------------------------------------------------------

#[test]
fn every_pack_error_has_a_distinct_snake_case_code() {
    use std::collections::BTreeSet;
    use wtf_core::pack::PackError;
    use wtf_core::policy::{PairId, VariantId};

    let pair_id = PairId::new("p");
    let variant = VariantId::new("v");
    let all = vec![
        PackError::Parse {
            message: String::new(),
        },
        PackError::UnsupportedSchema {
            found: String::new(),
        },
        PackError::EmptyField {
            what: String::new(),
        },
        PackError::InvalidId {
            what: "x",
            value: String::new(),
        },
        PackError::NoPairs,
        PackError::DuplicatePair {
            pair_id: pair_id.clone(),
        },
        PackError::WrongVariantCount {
            pair_id: pair_id.clone(),
            found: 0,
        },
        PackError::DuplicateVariant {
            pair_id: pair_id.clone(),
            variant: variant.clone(),
        },
        PackError::InvalidCapture {
            pair_id: pair_id.clone(),
            variant: variant.clone(),
            field: "x",
        },
        PackError::CaptureMismatch {
            pair_id: pair_id.clone(),
            field: "x",
        },
        PackError::MediaKindMismatch {
            pair_id: pair_id.clone(),
        },
        PackError::MissingSetting {
            pair_id: pair_id.clone(),
            variant: variant.clone(),
            setting: String::new(),
        },
        PackError::SettingNotChanged {
            pair_id: pair_id.clone(),
        },
        PackError::UndeclaredDifference {
            pair_id: pair_id.clone(),
            setting: String::new(),
        },
        PackError::InvalidMediaPath {
            pair_id: pair_id.clone(),
            variant: variant.clone(),
            path: String::new(),
        },
        PackError::InvalidHash {
            pair_id: pair_id.clone(),
            variant: variant.clone(),
        },
        PackError::DuplicateMedia {
            path: String::new(),
        },
        PackError::MissingMedia {
            pair_id: pair_id.clone(),
            variant: variant.clone(),
            path: String::new(),
        },
        PackError::InconsistentVariants {
            setting: String::new(),
            pair_id,
        },
    ];
    let codes: BTreeSet<&str> = all.iter().map(PackError::code).collect();
    assert_eq!(codes.len(), all.len(), "codes must be distinct");
    for code in codes {
        assert!(
            !code.is_empty() && code.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
            "{code} is not snake_case"
        );
    }
}

// --- Schema ----------------------------------------------------------------------------------

fn schema_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../schemas/wtf.bridge.v1.schema.json")
}

/// To regenerate after changing a bridge type:
/// `UPDATE_SCHEMA=1 cargo test -p wtf-core --test bridge committed_bridge_schema`
#[test]
fn committed_bridge_schema_matches_the_types() {
    let generated = format!("{}\n", bridge::bridge_json_schema().unwrap());

    if std::env::var_os("UPDATE_SCHEMA").is_some() {
        std::fs::create_dir_all(schema_path().parent().unwrap()).unwrap();
        std::fs::write(schema_path(), &generated).unwrap();
        return;
    }

    let committed = std::fs::read_to_string(schema_path()).expect(
        "schemas/wtf.bridge.v1.schema.json is missing; run with UPDATE_SCHEMA=1 to create it",
    );
    assert_eq!(
        committed, generated,
        "the committed schema is out of date; run with UPDATE_SCHEMA=1 to regenerate it"
    );
}
