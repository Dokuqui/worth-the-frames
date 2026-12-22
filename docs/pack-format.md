# Pack format

Status: implemented in `crates/wtf-core/src/pack` as `wtf.pack/v1`. This is a proposal for the pilot and is open to revision.

A pack is a **folder** with a `manifest.json` next to its media. The loader does no file access. The caller passes the manifest text and the list of media paths it found, so the same code runs in the browser and in the CLI. Packaging a folder as a zip can be added later as a thin wrapper.

```
my-pack/
├─ manifest.json
└─ media/
   ├─ shadows-alley-high.png
   └─ shadows-alley-ultra.png
```

A complete example is [`fixtures/pack-manifest.json`](../fixtures/pack-manifest.json). The JSON Schema is [`schemas/wtf.pack.v1.schema.json`](../schemas/wtf.pack.v1.schema.json). Point your editor at it to get completion and validation while authoring.

## The central rule

Both variants of a pair were captured the same way, and they differ only in the one declared setting. A pair that breaks this is rejected before it can be shown, because otherwise a vote could be decided by compression, resolution or camera drift and not by the setting.

## Manifest

| Field | Meaning |
|---|---|
| `schema` | Must be `wtf.pack/v1`. |
| `id`, `title` | Identifier and title of the pack. |
| `game` | `name` and `build` that were captured. |
| `rights` | `media_license`, `provenance` and `redistributable`. See [ASSETS.md](../ASSETS.md). |
| `pairs` | The matched pairs. |

Each **pair** has an `id`, the single `setting` that differs, a `scene` name and exactly two **variants**. Each variant has an `id`, a `media` file (`path`, `kind` of `image` or `video`, and `sha256`), the `capture` configuration and the full `settings` map that was in effect.

Unknown fields are rejected so that typos are caught early.

## Rules

Validation reports every problem it finds, not just the first.

| Rule | Error |
|---|---|
| The manifest is valid JSON that matches the structure | `Parse` |
| `schema` is `wtf.pack/v1` | `UnsupportedSchema` |
| Title, game, build, license and provenance are not empty | `EmptyField` |
| Pack, pair, setting, scene and variant IDs use only lowercase letters, digits, `-` and `_` | `InvalidId` |
| There is at least one pair | `NoPairs` |
| Pair IDs are unique | `DuplicatePair` |
| Each pair has exactly two variants | `WrongVariantCount` |
| The two variant IDs differ | `DuplicateVariant` |
| Capture resolution is non-zero, codec, route and tool are not empty, frame rate is positive when given | `InvalidCapture` |
| A video has a frame rate | `InvalidCapture` |
| Both variants share resolution, frame rate, codec, route and tool | `CaptureMismatch` |
| Both variants are images, or both are videos | `MediaKindMismatch` |
| Both variants list the declared setting | `MissingSetting` |
| The declared setting has different values in the two variants | `SettingNotChanged` |
| No other setting differs, including one listed for only one variant | `UndeclaredDifference` |
| Media paths are relative, use `/`, and contain no `.`, `..`, empty segments, `:` or control characters | `InvalidMediaPath` |
| `sha256` is 64 lowercase hex digits | `InvalidHash` |
| No file is used by two variants | `DuplicateMedia` |
| Every named media file was provided | `MissingMedia` |
| Pairs of one setting use the same two variant IDs, in either order | `InconsistentVariants` |

Extra files that the manifest does not name are ignored.

## What the Rust loader leaves to the caller

The Rust core does no file access, so it checks that a hash is well formed but never computes one. The caller does that:

- **The web app** reads the picked folder and compares each file's SHA-256 with the manifest before showing anything. See [web-app.md](web-app.md).
- **The tests** check the demo pack's hashes against the real files.
- **`wtf lint`** will do the same from the command line. It is not built yet.

Still unchecked:

- **Image dimensions and video properties.** The manifest states the resolution, codec and frame rate. Checking that the files agree needs `ffprobe` and is planned for `wtf lint`.
- **Timing data.** Benchmark runs and PresentMon files are a separate format, added with the metrics module.

## Using a pack with the policy

A validated pair turns raw votes into the input of the policy module:

```rust
let pack = read_pack(&manifest_json, &available_media)?;
let pairs = pack.pairs_for("shadows").map(|pair| pair.votes(&raw_votes)).collect();
let result = resolve_setting(&SettingInput { setting: "shadows".into(), pairs, costs })?;
```

See [policy.md](policy.md) for how the votes are resolved.

## Changing the format

The committed schema is checked against the Rust types by a test. After changing the manifest types, regenerate it with:

```sh
UPDATE_SCHEMA=1 cargo test -p wtf-core --test pack_schema
```

A change that old packs cannot satisfy needs a new schema identifier (`wtf.pack/v2`), not an edit to `v1`.
