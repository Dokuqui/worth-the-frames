// Tests of the PNG encoder and decoder, using the Node test runner:
//   node --test tools/png.test.mjs

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { test } from "node:test";
import { buildDemoPack } from "./demo-pack.mjs";
import { decodePng, encodePng } from "./png.mjs";

function gradient(width, height) {
  const rgb = new Uint8Array(width * height * 3);
  for (let y = 0; y < height; y += 1) {
    for (let x = 0; x < width; x += 1) {
      const i = (y * width + x) * 3;
      rgb[i] = (x * 7) & 0xff;
      rgb[i + 1] = (y * 13) & 0xff;
      rgb[i + 2] = ((x + y) * 3) & 0xff;
    }
  }
  return rgb;
}

test("decoding what was encoded gives the same pixels", () => {
  for (const [width, height] of [
    [1, 1],
    [2, 3],
    [17, 5],
    [64, 64],
  ]) {
    const rgb = gradient(width, height);
    const decoded = decodePng(encodePng(width, height, rgb));
    assert.equal(decoded.width, width);
    assert.equal(decoded.height, height);
    assert.deepEqual(decoded.rgb, rgb);
  }
});

test("random pixels survive a round trip", () => {
  let seed = 12345;
  const rgb = new Uint8Array(40 * 30 * 3).map(() => {
    seed = (Math.imul(seed, 1103515245) + 12345) >>> 0;
    return seed >>> 24;
  });
  assert.deepEqual(decodePng(encodePng(40, 30, rgb)).rgb, rgb);
});

test("a wrong pixel count is rejected", () => {
  assert.throws(() => encodePng(4, 4, new Uint8Array(10)), /does not match/);
});

test("a file that is not a PNG is rejected", () => {
  assert.throws(() => decodePng(new Uint8Array([1, 2, 3, 4, 5, 6, 7, 8, 9])), /not a PNG/);
});

test("a damaged file is rejected", () => {
  const png = Buffer.from(encodePng(8, 8, gradient(8, 8)));
  png[40] ^= 0xff;
  assert.throws(() => decodePng(png), /checksum|inflate|unexpected|incorrect/i);
});

test("the demo pack is built the same way twice", () => {
  const first = buildDemoPack();
  const second = buildDemoPack();
  assert.deepEqual(first.manifest, second.manifest);
  for (const [path, bytes] of first.files) {
    assert.ok(bytes.equals(second.files.get(path)), path);
  }
});

test("every hash in the manifest matches its image", () => {
  const { manifest, files } = buildDemoPack();
  let checked = 0;
  for (const pair of manifest.pairs) {
    for (const variant of pair.variants) {
      const bytes = files.get(variant.media.path);
      assert.ok(bytes, variant.media.path);
      assert.equal(createHash("sha256").update(bytes).digest("hex"), variant.media.sha256);
      checked += 1;
    }
  }
  assert.equal(checked, 12);
});
