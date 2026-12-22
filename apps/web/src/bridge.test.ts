// Tests the typed bridge against the real WebAssembly build of the Rust core. Run
// `pnpm build:wasm` first, which generates src/wasm and src/generated.

import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import { loadCore, readPack, resolveSetting, versions } from "./bridge";

const wasmBytes = readFileSync(new URL("./wasm/wtf_wasm_bg.wasm", import.meta.url));
const fixture = readFileSync(
  new URL("../../../fixtures/pack-manifest.json", import.meta.url),
  "utf8",
);

function mediaPaths(manifest: string): string[] {
  const parsed = JSON.parse(manifest) as {
    pairs: { variants: { media: { path: string } }[] }[];
  };
  return parsed.pairs.flatMap((pair) => pair.variants.map((variant) => variant.media.path));
}

beforeAll(async () => {
  await loadCore({ module_or_path: wasmBytes });
});

describe("versions", () => {
  it("reports the supported formats", () => {
    const result = versions();
    expect(result.ok).toBe(true);
    if (result.ok) {
      expect(result.value.pack_schema).toBe("wtf.pack/v1");
      expect(result.value.report_schema).toBe("wtf.report/v1");
    }
  });
});

describe("readPack", () => {
  it("accepts the fixture pack", () => {
    const result = readPack(fixture, mediaPaths(fixture));
    expect(result.ok).toBe(true);
    if (result.ok) {
      expect(result.value.id).toBe("synthetic-demo");
      expect(result.value.pairs).toHaveLength(2);
      expect(result.value.pairs[0]?.variants[0].id).toBe("high");
    }
  });

  it("returns errors with codes instead of throwing", () => {
    const result = readPack(fixture, []);
    expect(result.ok).toBe(false);
    if (!result.ok) {
      expect(result.errors.map((error) => error.code)).toContain("missing_media");
      expect(result.errors[0]?.message).toBeTruthy();
    }
  });

  it("reports unreadable text as a parse error", () => {
    const result = readPack("not json", []);
    expect(result.ok).toBe(false);
    if (!result.ok) {
      expect(result.errors[0]?.code).toBe("parse");
    }
  });

  it("does not expose capture settings to the interface", () => {
    const result = readPack(fixture, mediaPaths(fixture));
    expect(JSON.stringify(result)).not.toContain("textures");
  });
});

describe("resolveSetting", () => {
  const variants = { first: "high", second: "ultra" } as const;

  it("keeps the same choice across a side swap", () => {
    const result = resolveSetting({
      setting: "shadows",
      pairs: [
        {
          pair_id: "shadows-alley",
          variants,
          votes: [
            { order: "straight", choice: "left", repeat_index: 0 },
            { order: "swapped", choice: "right", repeat_index: 1 },
          ],
        },
      ],
      costs: null,
    });
    expect(result.ok).toBe(true);
    if (result.ok) {
      expect(result.value.candidate).toBe("high");
      expect(result.value.reason).toBe("preference");
      expect(result.value.verification).toBe("unverified");
    }
  });

  it("leaves a conflicting repeat unresolved", () => {
    const result = resolveSetting({
      setting: "shadows",
      pairs: [
        {
          pair_id: "shadows-alley",
          variants,
          votes: [
            { order: "straight", choice: "left", repeat_index: 0 },
            { order: "swapped", choice: "left", repeat_index: 1 },
          ],
        },
      ],
      costs: null,
    });
    expect(result.ok).toBe(true);
    if (result.ok) {
      expect(result.value.candidate).toBeNull();
      expect(result.value.reason).toBe("conflict");
    }
  });

  it("applies the tie rule to supplied costs", () => {
    const result = resolveSetting({
      setting: "shadows",
      pairs: [
        {
          pair_id: "shadows-alley",
          variants,
          votes: [
            { order: "straight", choice: "tie", repeat_index: 0 },
            { order: "swapped", choice: "tie", repeat_index: 1 },
          ],
        },
      ],
      costs: {
        scope: "reference",
        variants: {
          high: { median_ms: 12, p99_ms: 17 },
          ultra: { median_ms: 15, p99_ms: 20 },
        },
      },
    });
    expect(result.ok).toBe(true);
    if (result.ok) {
      expect(result.value.candidate).toBe("high");
      expect(result.value.reason).toBe("tie_lower_cost");
      expect(result.value.scope).toBe("reference");
    }
  });

  it("returns an error code for invalid timings", () => {
    const result = resolveSetting({
      setting: "shadows",
      pairs: [
        {
          pair_id: "shadows-alley",
          variants,
          votes: [
            { order: "straight", choice: "tie", repeat_index: 0 },
            { order: "swapped", choice: "tie", repeat_index: 1 },
          ],
        },
      ],
      costs: {
        scope: "local",
        variants: {
          high: { median_ms: 0, p99_ms: 17 },
          ultra: { median_ms: 15, p99_ms: 20 },
        },
      },
    });
    expect(result.ok).toBe(false);
    if (!result.ok) {
      expect(result.errors[0]?.code).toBe("invalid_cost");
    }
  });
});
