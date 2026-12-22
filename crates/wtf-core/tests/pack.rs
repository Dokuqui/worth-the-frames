//! Behavior tests for the pack loader: one test per rule in `docs/pack-format.md`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use serde_json::{Value, json};
use wtf_core::pack::{PackError, ValidatedPack, read_pack};
use wtf_core::policy::{PairId, VariantId};

const FIXTURE: &str = include_str!("../../../fixtures/pack-manifest.json");

fn manifest() -> Value {
    serde_json::from_str(FIXTURE).unwrap()
}

fn media_for(manifest: &Value) -> BTreeSet<String> {
    manifest["pairs"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|pair| pair["variants"].as_array().unwrap().iter())
        .map(|variant| variant["media"]["path"].as_str().unwrap().to_owned())
        .collect()
}

fn load(manifest: &Value) -> Result<ValidatedPack, Vec<PackError>> {
    read_pack(&manifest.to_string(), &media_for(manifest))
}

fn errors_of(manifest: &Value) -> Vec<PackError> {
    load(manifest).unwrap_err()
}

/// Sets a value at a JSON pointer, such as `/pairs/0/variants/1/capture/codec`. The last key is
/// created when it does not exist yet, which is how optional fields are added.
fn set(manifest: &mut Value, pointer: &str, value: Value) {
    let (parent, key) = pointer.rsplit_once('/').unwrap();
    let parent = manifest.pointer_mut(parent).unwrap();
    match parent {
        Value::Object(map) => {
            map.insert(key.to_owned(), value);
        }
        Value::Array(items) => items[key.parse::<usize>().unwrap()] = value,
        other => panic!("cannot set {key} on {other}"),
    }
}

fn pair_id(name: &str) -> PairId {
    PairId::new(name)
}

fn variant_id(name: &str) -> VariantId {
    VariantId::new(name)
}

// --- A valid pack ----------------------------------------------------------------------------

#[test]
fn the_fixture_is_a_valid_pack() {
    let pack = load(&manifest()).unwrap();
    assert_eq!(pack.id(), "synthetic-demo");
    assert_eq!(pack.pairs().len(), 2);
    assert_eq!(pack.settings(), vec!["shadows"]);
    assert_eq!(pack.pairs_for("shadows").count(), 2);
    assert_eq!(pack.pairs_for("textures").count(), 0);
}

#[test]
fn a_validated_pair_exposes_its_variants_and_media() {
    let pack = load(&manifest()).unwrap();
    let pair = &pack.pairs()[0];
    assert_eq!(pair.id(), &pair_id("shadows-alley"));
    assert_eq!(pair.setting(), "shadows");
    assert_eq!(pair.scene(), "alley");
    assert_eq!(pair.variants().first, variant_id("high"));
    assert_eq!(pair.variants().second, variant_id("ultra"));
    assert_eq!(
        pair.media(&variant_id("ultra")).unwrap().path,
        "media/shadows-alley-ultra.png"
    );
    assert!(pair.media(&variant_id("medium")).is_none());
}

#[test]
fn an_image_pair_does_not_need_a_frame_rate() {
    // The first pair of the fixture is two images without a frame rate.
    assert!(manifest()["pairs"][0]["variants"][0]["capture"]["frame_rate"].is_null());
    assert!(load(&manifest()).is_ok());
}

// --- Reading ---------------------------------------------------------------------------------

#[test]
fn text_that_is_not_json_is_a_parse_error() {
    let errors = read_pack("not json", &BTreeSet::new()).unwrap_err();
    assert!(matches!(errors.as_slice(), [PackError::Parse { .. }]));
}

#[test]
fn an_unsupported_schema_is_reported_by_name() {
    let mut value = manifest();
    set(&mut value, "/schema", json!("wtf.pack/v2"));
    assert_eq!(
        errors_of(&value),
        vec![PackError::UnsupportedSchema {
            found: "wtf.pack/v2".to_owned()
        }]
    );
}

#[test]
fn a_missing_schema_is_a_parse_error() {
    let mut value = manifest();
    value.as_object_mut().unwrap().remove("schema");
    assert!(matches!(
        errors_of(&value).as_slice(),
        [PackError::Parse { .. }]
    ));
}

#[test]
fn unknown_fields_are_rejected() {
    let mut value = manifest();
    value["extra"] = json!(true);
    assert!(matches!(
        errors_of(&value).as_slice(),
        [PackError::Parse { .. }]
    ));
}

// --- Header ----------------------------------------------------------------------------------

#[test]
fn empty_header_text_is_rejected() {
    let mut value = manifest();
    set(&mut value, "/title", json!("  "));
    set(&mut value, "/rights/provenance", json!(""));
    let errors = errors_of(&value);
    assert!(errors.contains(&PackError::EmptyField {
        what: "title".to_owned()
    }));
    assert!(errors.contains(&PackError::EmptyField {
        what: "rights provenance".to_owned()
    }));
}

#[test]
fn identifiers_must_use_the_allowed_characters() {
    let mut value = manifest();
    set(&mut value, "/id", json!("Bad Id"));
    assert_eq!(
        errors_of(&value),
        vec![PackError::InvalidId {
            what: "pack id",
            value: "Bad Id".to_owned()
        }]
    );
}

#[test]
fn a_pack_without_pairs_is_rejected() {
    let mut value = manifest();
    set(&mut value, "/pairs", json!([]));
    assert_eq!(errors_of(&value), vec![PackError::NoPairs]);
}

// --- Pairs and variants ----------------------------------------------------------------------

#[test]
fn duplicate_pair_ids_are_rejected() {
    let mut value = manifest();
    set(&mut value, "/pairs/1/id", json!("shadows-alley"));
    // The second pair is skipped, so its own media are not checked twice.
    assert!(errors_of(&value).contains(&PackError::DuplicatePair {
        pair_id: pair_id("shadows-alley")
    }));
}

#[test]
fn a_pair_needs_exactly_two_variants() {
    let mut value = manifest();
    value["pairs"][0]["variants"].as_array_mut().unwrap().pop();
    assert_eq!(
        errors_of(&value),
        vec![PackError::WrongVariantCount {
            pair_id: pair_id("shadows-alley"),
            found: 1
        }]
    );
}

#[test]
fn a_pair_with_three_variants_is_rejected() {
    let mut value = manifest();
    // The third variant has its own id and file, so the count is the only problem.
    let mut extra = value["pairs"][0]["variants"][1].clone();
    extra["id"] = json!("medium");
    extra["media"]["path"] = json!("media/shadows-alley-medium.png");
    value["pairs"][0]["variants"]
        .as_array_mut()
        .unwrap()
        .push(extra);
    assert_eq!(
        errors_of(&value),
        vec![PackError::WrongVariantCount {
            pair_id: pair_id("shadows-alley"),
            found: 3
        }]
    );
}

#[test]
fn both_variants_must_have_different_ids() {
    let mut value = manifest();
    set(&mut value, "/pairs/0/variants/1/id", json!("high"));
    assert!(errors_of(&value).contains(&PackError::DuplicateVariant {
        pair_id: pair_id("shadows-alley"),
        variant: variant_id("high")
    }));
}

#[test]
fn pairs_of_one_setting_must_use_the_same_variant_ids() {
    let mut value = manifest();
    set(&mut value, "/pairs/1/variants/1/id", json!("extreme"));
    assert_eq!(
        errors_of(&value),
        vec![PackError::InconsistentVariants {
            setting: "shadows".to_owned(),
            pair_id: pair_id("shadows-plaza")
        }]
    );
}

#[test]
fn the_same_variants_listed_in_the_other_order_are_accepted() {
    let mut value = manifest();
    value["pairs"][1]["variants"]
        .as_array_mut()
        .unwrap()
        .reverse();
    assert!(load(&value).is_ok());
}

// --- One declared difference (acceptance case 3) ---------------------------------------------

#[test]
fn a_pair_that_changes_shadows_and_resolution_is_rejected() {
    let mut value = manifest();
    set(
        &mut value,
        "/pairs/0/variants/1/capture/resolution",
        json!({ "width": 1920, "height": 1080 }),
    );
    assert_eq!(
        errors_of(&value),
        vec![PackError::CaptureMismatch {
            pair_id: pair_id("shadows-alley"),
            field: "resolution"
        }]
    );
}

#[test]
fn a_different_codec_is_rejected() {
    let mut value = manifest();
    set(
        &mut value,
        "/pairs/0/variants/1/capture/codec",
        json!("jpeg"),
    );
    assert!(errors_of(&value).contains(&PackError::CaptureMismatch {
        pair_id: pair_id("shadows-alley"),
        field: "codec"
    }));
}

#[test]
fn a_different_frame_rate_is_rejected() {
    let mut value = manifest();
    set(
        &mut value,
        "/pairs/1/variants/1/capture/frame_rate",
        json!(30),
    );
    assert!(errors_of(&value).contains(&PackError::CaptureMismatch {
        pair_id: pair_id("shadows-plaza"),
        field: "frame_rate"
    }));
}

#[test]
fn a_different_route_is_rejected() {
    let mut value = manifest();
    set(
        &mut value,
        "/pairs/0/variants/1/capture/route",
        json!("alley-route-2"),
    );
    assert!(errors_of(&value).contains(&PackError::CaptureMismatch {
        pair_id: pair_id("shadows-alley"),
        field: "route"
    }));
}

#[test]
fn a_different_capture_tool_is_rejected() {
    let mut value = manifest();
    set(
        &mut value,
        "/pairs/0/variants/1/capture/tool",
        json!("other 2.0"),
    );
    assert!(errors_of(&value).contains(&PackError::CaptureMismatch {
        pair_id: pair_id("shadows-alley"),
        field: "tool"
    }));
}

#[test]
fn an_image_against_a_video_is_rejected() {
    let mut value = manifest();
    set(&mut value, "/pairs/0/variants/1/media/kind", json!("video"));
    set(
        &mut value,
        "/pairs/0/variants/1/capture/frame_rate",
        json!(60),
    );
    assert!(errors_of(&value).contains(&PackError::MediaKindMismatch {
        pair_id: pair_id("shadows-alley")
    }));
}

#[test]
fn another_setting_that_differs_is_rejected() {
    let mut value = manifest();
    set(
        &mut value,
        "/pairs/0/variants/1/settings/textures",
        json!("ultra"),
    );
    assert_eq!(
        errors_of(&value),
        vec![PackError::UndeclaredDifference {
            pair_id: pair_id("shadows-alley"),
            setting: "textures".to_owned()
        }]
    );
}

#[test]
fn a_setting_listed_for_only_one_variant_is_rejected() {
    let mut value = manifest();
    value["pairs"][0]["variants"][1]["settings"]
        .as_object_mut()
        .unwrap()
        .remove("textures");
    assert!(
        errors_of(&value).contains(&PackError::UndeclaredDifference {
            pair_id: pair_id("shadows-alley"),
            setting: "textures".to_owned()
        })
    );
}

#[test]
fn the_declared_setting_must_be_listed_for_both_variants() {
    let mut value = manifest();
    value["pairs"][0]["variants"][0]["settings"]
        .as_object_mut()
        .unwrap()
        .remove("shadows");
    let errors = errors_of(&value);
    assert!(errors.contains(&PackError::MissingSetting {
        pair_id: pair_id("shadows-alley"),
        variant: variant_id("high"),
        setting: "shadows".to_owned()
    }));
}

#[test]
fn the_declared_setting_must_actually_change() {
    let mut value = manifest();
    set(
        &mut value,
        "/pairs/0/variants/1/settings/shadows",
        json!("high"),
    );
    assert_eq!(
        errors_of(&value),
        vec![PackError::SettingNotChanged {
            pair_id: pair_id("shadows-alley")
        }]
    );
}

// --- Capture values --------------------------------------------------------------------------

#[test]
fn a_video_needs_a_frame_rate() {
    let mut value = manifest();
    for index in 0..2 {
        value["pairs"][1]["variants"][index]["capture"]
            .as_object_mut()
            .unwrap()
            .remove("frame_rate");
    }
    let errors = errors_of(&value);
    assert!(errors.contains(&PackError::InvalidCapture {
        pair_id: pair_id("shadows-plaza"),
        variant: variant_id("high"),
        field: "frame_rate"
    }));
}

#[test]
fn unusable_capture_values_are_rejected() {
    let mut value = manifest();
    set(
        &mut value,
        "/pairs/0/variants/0/capture/resolution",
        json!({ "width": 0, "height": 1440 }),
    );
    set(&mut value, "/pairs/0/variants/0/capture/codec", json!(" "));
    set(
        &mut value,
        "/pairs/1/variants/0/capture/frame_rate",
        json!(-5.0),
    );
    let errors = errors_of(&value);
    for (pair, field) in [
        ("shadows-alley", "resolution"),
        ("shadows-alley", "codec"),
        ("shadows-plaza", "frame_rate"),
    ] {
        assert!(
            errors.iter().any(|error| matches!(
                error,
                PackError::InvalidCapture { pair_id: p, field: f, .. }
                    if p.as_str() == pair && *f == field
            )),
            "missing error for {pair} {field}: {errors:?}"
        );
    }
}

// --- Media -----------------------------------------------------------------------------------

#[test]
fn unsafe_media_paths_are_rejected() {
    for bad in [
        "../secret.png",
        "/etc/passwd",
        "media/../x.png",
        "media\\x.png",
        "C:/x.png",
        "",
        "media//x.png",
        "./x.png",
    ] {
        let mut value = manifest();
        set(&mut value, "/pairs/0/variants/0/media/path", json!(bad));
        let errors = load(&value).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|error| matches!(error, PackError::InvalidMediaPath { .. })),
            "path {bad:?} was not rejected: {errors:?}"
        );
    }
}

#[test]
fn a_missing_media_file_is_reported() {
    let value = manifest();
    let mut available = media_for(&value);
    available.remove("media/shadows-alley-ultra.png");
    let errors = read_pack(&value.to_string(), &available).unwrap_err();
    assert_eq!(
        errors,
        vec![PackError::MissingMedia {
            pair_id: pair_id("shadows-alley"),
            variant: variant_id("ultra"),
            path: "media/shadows-alley-ultra.png".to_owned()
        }]
    );
}

#[test]
fn extra_files_that_the_manifest_does_not_name_are_ignored() {
    let value = manifest();
    let mut available = media_for(&value);
    available.insert("media/unused.png".to_owned());
    assert!(read_pack(&value.to_string(), &available).is_ok());
}

#[test]
fn a_malformed_hash_is_rejected() {
    for bad in ["abc", &"A".repeat(64), &"g".repeat(64), &"1".repeat(65)] {
        let mut value = manifest();
        set(&mut value, "/pairs/0/variants/0/media/sha256", json!(bad));
        assert!(
            errors_of(&value).contains(&PackError::InvalidHash {
                pair_id: pair_id("shadows-alley"),
                variant: variant_id("high")
            }),
            "hash {bad:?} was not rejected"
        );
    }
}

#[test]
fn two_variants_sharing_one_file_are_rejected() {
    let mut value = manifest();
    set(
        &mut value,
        "/pairs/0/variants/1/media/path",
        json!("media/shadows-alley-high.png"),
    );
    assert!(errors_of(&value).contains(&PackError::DuplicateMedia {
        path: "media/shadows-alley-high.png".to_owned()
    }));
}

// --- Reporting -------------------------------------------------------------------------------

#[test]
fn all_problems_are_reported_together() {
    let mut value = manifest();
    set(
        &mut value,
        "/pairs/0/variants/1/capture/codec",
        json!("jpeg"),
    );
    set(
        &mut value,
        "/pairs/1/variants/1/settings/textures",
        json!("ultra"),
    );
    let errors = errors_of(&value);
    assert!(errors.len() >= 2, "{errors:?}");
}

#[test]
fn error_messages_name_the_pair_and_the_problem() {
    let mut value = manifest();
    set(
        &mut value,
        "/pairs/0/variants/1/capture/codec",
        json!("jpeg"),
    );
    let message = errors_of(&value)[0].to_string();
    assert!(message.contains("shadows-alley"));
    assert!(message.contains("codec"));
}
