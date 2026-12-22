# Web app

Status: the loader screen is built. The blind comparison and the result screen are not.

## Try it

```sh
pnpm install
pnpm build:wasm
pnpm --filter @wtf/web dev
```

Open the address Vite prints, choose **Choose a pack folder** and pick `packs/demo`. You should see the pack's facts, a "Valid, 12 files verified" chip, and "6 comparisons are ready". The "Start comparing" button is visible but disabled until the comparison screen exists.

To see the error screen, copy `packs/demo` somewhere, change one image or delete `manifest.json`, and pick the copy.

## What the loader does

1. **Reads the folder.** The browser's folder picker gives every file with a path. The app removes the folder's own name so paths are relative, like `media/a.png`.
2. **Reads `manifest.json`** and asks the Rust core to validate it, passing the list of files it found. Every rule about packs lives in Rust (see [pack-format.md](pack-format.md)).
3. **Hashes every media file** with the browser's Web Crypto and compares it with the SHA-256 in the manifest. The core cannot do this because it does no file access.
4. **Shows the result:** the pack summary, or every problem found.

Nothing is uploaded. The files are read on your machine, which the picker's text says too, because browsers describe folder picking as "uploading".

## What the summary shows, and does not

The summary is blind on purpose. It shows the game, build, media license, provenance and the number of comparisons. It never shows the settings being compared, the variant names, the scene names or a file path, because those would reveal which side is which before you vote. A test renders the summary and fails if any of those words appear.

## Errors

The Rust core's codes (`capture_mismatch`, `missing_media` and so on) are described in [bridge.md](bridge.md). The loader adds codes for things only the browser can see:

| Code | Meaning |
|---|---|
| `no_manifest` | There is no `manifest.json` at the top of the picked folder. |
| `manifest_too_large` | The manifest is larger than 1 MB. |
| `media_too_large` | A media file is larger than 200 MB. |
| `too_many_files` | The folder holds more than 2000 files. |
| `unreadable_file` | A file could not be read. |
| `hash_mismatch` | A file does not match its SHA-256. It was changed, or it is not the file the pack was made with. |
| `hashing_unavailable` | Web Crypto is missing. Use `https` or `localhost`, or a newer browser. |

The size limits protect the browser from a folder that is not a pack. They are generous for stills and are a guess for video, so they may change.

## Code layout

| Path | Purpose |
|---|---|
| `src/bridge.ts` | The typed wrapper around the Rust core. |
| `src/pack/loadPack.ts` | Reads a folder, validates it, checks hashes. |
| `src/pack/files.ts` | Turns the picker's files into relative paths. |
| `src/components/` | The page frame with its step indicator and footer, the picker, summary and error list, and the screen that combines them. |
| `src/App.tsx` | Holds the state and ignores results from an earlier pick. |

## Look and feel

Colours, spacing and type live as custom properties at the top of `src/styles.css`. The theme is dark by default and follows the system setting when it is light. Cards sit in a frame with viewfinder crop marks, and errors use the same frame in the error colour. `node tools/check-contrast.mjs` checks every text colour against WCAG AA (4.5:1) in both themes, and `pnpm test:tools` runs it. Animation is limited to a short hover fade, and only when the system has not asked for reduced motion.
