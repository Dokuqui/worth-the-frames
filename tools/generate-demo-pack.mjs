// Writes the demo pack to a folder: manifest.json and media/*.png.
//
//   node tools/generate-demo-pack.mjs [outDir]
//
// The default folder is packs/demo. The pixels are the same on every machine. The PNG bytes, and
// so the hashes in the manifest, can change when the zlib version changes, so regenerate the
// whole folder together and commit it as one.

import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { buildDemoPack } from "./demo-pack.mjs";

const repoDir = join(dirname(fileURLToPath(import.meta.url)), "..");
const outDir = resolve(process.argv[2] ?? join(repoDir, "packs", "demo"));

const { manifest, files } = buildDemoPack();

rmSync(join(outDir, "media"), { recursive: true, force: true });
mkdirSync(join(outDir, "media"), { recursive: true });
for (const [path, bytes] of files) {
  writeFileSync(join(outDir, path), bytes);
}
writeFileSync(join(outDir, "manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);

const kilobytes = [...files.values()].reduce((sum, bytes) => sum + bytes.length, 0) / 1024;
console.log(
  `Wrote ${files.size} images (${kilobytes.toFixed(0)} KB) and manifest.json to ${outDir}`,
);
