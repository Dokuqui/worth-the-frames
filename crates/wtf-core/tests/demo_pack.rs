//! The committed demo pack must be a valid pack, and its files must match their hashes.
//!
//! The hash check reads the real files. The core itself does no file access, so the test does it
//! here, using a small SHA-256 written for the test.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::path::PathBuf;

use serde_json::Value;
use wtf_core::pack::read_pack;

fn demo_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../packs/demo")
}

fn manifest_text() -> String {
    std::fs::read_to_string(demo_dir().join("manifest.json")).unwrap()
}

fn media_paths(manifest: &Value) -> BTreeSet<String> {
    manifest["pairs"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|pair| pair["variants"].as_array().unwrap().iter())
        .map(|variant| variant["media"]["path"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_demo_pack_is_valid() {
    let text = manifest_text();
    let manifest: Value = serde_json::from_str(&text).unwrap();
    let pack = read_pack(&text, &media_paths(&manifest)).unwrap();

    assert_eq!(pack.id(), "demo");
    assert_eq!(pack.pairs().len(), 6);
    assert_eq!(
        pack.settings(),
        vec!["reflections", "shadows", "texture_filtering"]
    );
    assert!(pack.rights().redistributable);
    assert_eq!(pack.rights().media_license, "CC0-1.0");
}

#[test]
fn every_named_file_exists_and_matches_its_hash() {
    let manifest: Value = serde_json::from_str(&manifest_text()).unwrap();
    let mut checked = 0;
    for pair in manifest["pairs"].as_array().unwrap() {
        for variant in pair["variants"].as_array().unwrap() {
            let path = variant["media"]["path"].as_str().unwrap();
            let expected = variant["media"]["sha256"].as_str().unwrap();
            let bytes = std::fs::read(demo_dir().join(path))
                .unwrap_or_else(|error| panic!("{path} could not be read: {error}"));
            assert_eq!(sha256_hex(&bytes), expected, "{path} does not match");
            checked += 1;
        }
    }
    assert_eq!(checked, 12);
}

#[test]
fn the_folder_holds_only_what_the_manifest_names() {
    let manifest: Value = serde_json::from_str(&manifest_text()).unwrap();
    let named = media_paths(&manifest);
    let mut found = BTreeSet::new();
    for entry in std::fs::read_dir(demo_dir().join("media")).unwrap() {
        found.insert(format!(
            "media/{}",
            entry.unwrap().file_name().to_string_lossy()
        ));
    }
    assert_eq!(found, named);
}

// --- SHA-256 (FIPS 180-4), small and for tests only ------------------------------------------

const K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

// The names (a to h, w, s0, s1, ...) follow FIPS 180-4, so the code can be checked against the
// standard line by line. That is worth more here than the style lints.
#[allow(
    clippy::many_single_char_names,
    clippy::chunks_exact_to_as_chunks,
    clippy::format_collect
)]
fn sha256_hex(data: &[u8]) -> String {
    let mut state: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];

    let mut message = data.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());

    for block in message.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in block.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, value) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(value);
        }
    }

    state.iter().map(|word| format!("{word:08x}")).collect()
}

#[test]
fn the_test_sha256_matches_known_values() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    // A message longer than one block.
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}
