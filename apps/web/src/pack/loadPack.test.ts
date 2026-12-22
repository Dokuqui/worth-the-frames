// Tests the folder loader against the real WebAssembly core and the committed demo pack.
// Run `pnpm build:wasm` first.

import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import { loadCore } from "../bridge";
import { entriesFromFileList, MAX_FILES, MAX_MANIFEST_BYTES } from "./files";
import { loadPack } from "./loadPack";
import { memoryFile, readFolder, unreadableFile, withEntry } from "./testing";

const demoDir = new URL("../../../../packs/demo", import.meta.url).pathname;
const wasmBytes = readFileSync(new URL("../wasm/wtf_wasm_bg.wasm", import.meta.url));

const demo = readFolder(demoDir);

function codes(result: Awaited<ReturnType<typeof loadPack>>): string[] {
  return result.ok ? [] : result.errors.map((error) => error.code);
}

beforeAll(async () => {
  await loadCore({ module_or_path: wasmBytes });
});

describe("loadPack with the demo pack", () => {
  it("loads the committed demo pack", async () => {
    const result = await loadPack(demo);
    expect(result.ok).toBe(true);
    if (result.ok) {
      expect(result.pack.info.id).toBe("demo");
      expect(result.pack.info.pairs).toHaveLength(6);
      expect(result.pack.info.settings).toEqual(["reflections", "shadows", "texture_filtering"]);
      expect(result.pack.info.redistributable).toBe(true);
      expect(result.pack.files.has("media/shadows-alley-high.png")).toBe(true);
    }
  });

  it("reports progress for every file", async () => {
    const seen: number[] = [];
    await loadPack(demo, { onProgress: ({ done }) => seen.push(done) });
    expect(seen[0]).toBe(0);
    expect(seen.at(-1)).toBe(12);
    expect(seen).toHaveLength(13);
  });

  it("ignores extra files that the manifest does not name", async () => {
    const result = await loadPack(withEntry(demo, "notes.txt", memoryFile(new Uint8Array([1]))));
    expect(result.ok).toBe(true);
  });
});

describe("loadPack problems", () => {
  it("asks for the right folder when there is no manifest", async () => {
    const result = await loadPack(withEntry(demo, "manifest.json", null));
    expect(codes(result)).toEqual(["no_manifest"]);
  });

  it("refuses an empty folder", async () => {
    expect(codes(await loadPack([]))).toEqual(["no_manifest"]);
  });

  it("refuses an oversized manifest without reading it", async () => {
    const huge = unreadableFile(MAX_MANIFEST_BYTES + 1);
    expect(codes(await loadPack(withEntry(demo, "manifest.json", huge)))).toEqual([
      "manifest_too_large",
    ]);
  });

  it("reports an unreadable manifest", async () => {
    const result = await loadPack(withEntry(demo, "manifest.json", unreadableFile(10)));
    expect(codes(result)).toEqual(["unreadable_file"]);
  });

  it("passes manifest errors from the core through unchanged", async () => {
    const result = await loadPack(
      withEntry(demo, "manifest.json", memoryFile(new TextEncoder().encode("not json"))),
    );
    expect(codes(result)).toEqual(["parse"]);
  });

  it("reports a missing media file with the core's code", async () => {
    const result = await loadPack(withEntry(demo, "media/shadows-alley-ultra.png", null));
    expect(codes(result)).toContain("missing_media");
  });

  it("detects a media file that was changed", async () => {
    const original = demo.find((entry) => entry.path === "media/reflections-plaza-ultra.png");
    if (!original) {
      throw new Error("the demo pack is missing reflections-plaza-ultra.png");
    }
    const bytes = new Uint8Array(await original.file.arrayBuffer());
    bytes[bytes.length - 20] = (bytes[bytes.length - 20] ?? 0) ^ 0xff;
    const result = await loadPack(
      withEntry(demo, "media/reflections-plaza-ultra.png", memoryFile(bytes)),
    );
    expect(codes(result)).toEqual(["hash_mismatch"]);
    if (!result.ok) {
      expect(result.errors[0]?.message).toContain("reflections-plaza-ultra.png");
    }
  });

  it("reports every changed file, not just the first", async () => {
    const swapped = (path: string) =>
      withEntry(demo, path, memoryFile(new TextEncoder().encode("different")));
    const entries = withEntry(
      swapped("media/shadows-alley-high.png"),
      "media/shadows-plaza-high.png",
      memoryFile(new TextEncoder().encode("also different")),
    );
    const result = await loadPack(entries);
    expect(codes(result)).toEqual(["hash_mismatch", "hash_mismatch"]);
  });

  it("refuses a folder with too many files", async () => {
    const many = Array.from({ length: MAX_FILES + 1 }, (_, index) => ({
      path: `f${index}.txt`,
      file: memoryFile(new Uint8Array(1)),
    }));
    expect(codes(await loadPack(many))).toEqual(["too_many_files"]);
  });

  it("reports a media file that cannot be read", async () => {
    const result = await loadPack(
      withEntry(demo, "media/shadows-alley-high.png", unreadableFile(5)),
    );
    expect(codes(result)).toEqual(["unreadable_file"]);
  });

  it("refuses an oversized media file without reading it", async () => {
    const huge = unreadableFile(200 * 1024 * 1024 + 1);
    const result = await loadPack(withEntry(demo, "media/shadows-alley-high.png", huge));
    expect(codes(result)).toEqual(["media_too_large"]);
  });
});

describe("entriesFromFileList", () => {
  function fakeFile(name: string, webkitRelativePath: string): File {
    return { name, webkitRelativePath, size: 0 } as File;
  }

  it("removes the picked folder's own name from each path", () => {
    const entries = entriesFromFileList([
      fakeFile("manifest.json", "my-pack/manifest.json"),
      fakeFile("a.png", "my-pack/media/a.png"),
    ]);
    expect(entries.map((entry) => entry.path)).toEqual(["manifest.json", "media/a.png"]);
  });

  it("keeps the name when the browser gives no relative path", () => {
    const entries = entriesFromFileList([fakeFile("manifest.json", "")]);
    expect(entries.map((entry) => entry.path)).toEqual(["manifest.json"]);
  });
});
