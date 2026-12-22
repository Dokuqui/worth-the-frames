// Checks that the committed demo images differ the way the generator designed them to: two
// settings with a visible difference, and one setting that is deliberately invisible. That is
// what lets the voting flow be tested for both a preference and a tie.

import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { decodePng } from "../../../../tools/png.mjs";

const mediaDir = new URL("../../../../packs/demo/media/", import.meta.url);

function pixels(name: string) {
  return decodePng(readFileSync(new URL(name, mediaDir)));
}

function difference(a: string, b: string) {
  const first = pixels(a);
  const second = pixels(b);
  expect(first.width).toBe(second.width);
  expect(first.height).toBe(second.height);

  let differing = 0;
  let largest = 0;
  for (let i = 0; i < first.rgb.length; i += 3) {
    let biggest = 0;
    for (let channel = 0; channel < 3; channel += 1) {
      biggest = Math.max(
        biggest,
        Math.abs((first.rgb[i + channel] ?? 0) - (second.rgb[i + channel] ?? 0)),
      );
    }
    if (biggest > 0) differing += 1;
    largest = Math.max(largest, biggest);
  }
  return { differing, largest, total: first.width * first.height };
}

describe("demo images", () => {
  it.each(["shadows", "reflections"])("%s differ visibly between high and ultra", (setting) => {
    for (const scene of ["alley", "plaza"]) {
      const result = difference(`${setting}-${scene}-high.png`, `${setting}-${scene}-ultra.png`);
      expect(result.largest, `${setting} ${scene}`).toBeGreaterThanOrEqual(20);
      expect(result.differing / result.total, `${setting} ${scene}`).toBeGreaterThan(0.02);
    }
  });

  it("texture_filtering differs by at most one level, which nobody can see", () => {
    for (const scene of ["alley", "plaza"]) {
      const result = difference(
        `texture_filtering-${scene}-high.png`,
        `texture_filtering-${scene}-ultra.png`,
      );
      expect(result.largest, scene).toBe(1);
      expect(result.differing, scene).toBeGreaterThan(0);
    }
  });

  it("every other setting is identical across the pair's baseline", () => {
    // The high variant of every setting is the same baseline image for a given scene.
    for (const scene of ["alley", "plaza"]) {
      const baseline = readFileSync(new URL(`shadows-${scene}-high.png`, mediaDir));
      for (const setting of ["reflections", "texture_filtering"]) {
        const other = readFileSync(new URL(`${setting}-${scene}-high.png`, mediaDir));
        expect(other.equals(baseline), `${setting} ${scene}`).toBe(true);
      }
    }
  });

  it("decodes what the encoder wrote, with the sizes in the manifest", () => {
    const image = pixels("shadows-alley-high.png");
    expect(image.width).toBe(960);
    expect(image.height).toBe(540);
    expect(image.rgb.length).toBe(960 * 540 * 3);
  });
});
