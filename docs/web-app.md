# Web app

Status: the loader screen is built. The blind comparison and the result screen are not.

## Try it

```sh
pnpm install
pnpm build:wasm
pnpm --filter @wtf/web dev
```

Open the address Vite prints and pick `packs/demo`. You should see "Valid, 12 files verified" and "6 comparisons are ready". To see the error screen, copy the pack, change one image or delete `manifest.json`, and pick the copy.

## What the loader does

1. Reads the picked folder and makes every path relative to it, like `media/a.png`.
2. Sends `manifest.json` and the list of files to the Rust core for validation (see [pack-format.md](pack-format.md)).
3. Hashes every media file with Web Crypto and compares it with the manifest. The core does no file access, so this step lives here.
4. Shows the pack summary, or every problem found.

Nothing is uploaded, although browsers call folder picking "uploading".

The summary is blind on purpose. It shows the game, build, license, provenance and the number of comparisons, never the settings, variant names, scene names or paths. A test fails if any of those appear.

## Errors

Core codes are in [bridge.md](bridge.md). The loader adds the ones only the browser can see:

| Code | Meaning |
|---|---|
| `no_manifest` | No `manifest.json` at the top of the folder. |
| `manifest_too_large` | The manifest is over 1 MB. |
| `media_too_large` | A media file is over 200 MB. |
| `too_many_files` | The folder holds more than 2000 files. |
| `unreadable_file` | A file could not be read. |
| `hash_mismatch` | A file does not match its SHA-256. |
| `hashing_unavailable` | Web Crypto is missing. Use `https` or `localhost`. |

The size limits are a guess for video and may change.

## Look and feel

Colours, spacing and type are custom properties at the top of `src/styles.css`. Dark is the default and light follows the system. `pnpm test:tools` checks every text colour against WCAG AA in both themes.
