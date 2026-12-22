// Tests of the loader screen's components. They render to static HTML, which needs no browser
// DOM, and check what the player is shown, above all that nothing reveals which side is which.

import { readFileSync } from "node:fs";
import { renderToStaticMarkup } from "react-dom/server";
import { beforeAll, describe, expect, it } from "vitest";
import { loadCore, type PackInfo } from "../bridge";
import { loadPack } from "../pack/loadPack";
import { readFolder } from "../pack/testing";
import { ErrorList } from "./ErrorList";
import { LoaderScreen } from "./LoaderScreen";
import { PackSummary } from "./PackSummary";

const demoDir = new URL("../../../../packs/demo", import.meta.url).pathname;
const wasmBytes = readFileSync(new URL("../wasm/wtf_wasm_bg.wasm", import.meta.url));

let info: PackInfo;

beforeAll(async () => {
  await loadCore({ module_or_path: wasmBytes });
  const result = await loadPack(readFolder(demoDir));
  if (!result.ok) {
    throw new Error("the demo pack must load for these tests");
  }
  info = result.pack.info;
});

/** Words that would tell the player what a comparison changes or which side is which. */
function revealingWords(pack: PackInfo): string[] {
  const settings = pack.settings;
  const scenes = pack.pairs.map((pair) => pair.scene);
  const variants = pack.pairs.flatMap((pair) => pair.variants.map((variant) => variant.id));
  const paths = pack.pairs.flatMap((pair) => pair.variants.map((variant) => variant.media.path));
  return [...new Set([...settings, ...scenes, ...variants, ...paths])];
}

describe("PackSummary", () => {
  it("shows the pack's facts and the number of comparisons", () => {
    const html = renderToStaticMarkup(<PackSummary info={info} onReset={() => {}} />);
    expect(html).toContain("Demo pack");
    expect(html).toContain("CC0-1.0");
    expect(html).toContain("6 comparisons");
    expect(html).toContain("All 12 files match their checksums");
  });

  it("does not reveal settings, scenes, variant names or file paths", () => {
    const html = renderToStaticMarkup(<PackSummary info={info} onReset={() => {}} />);
    const words = revealingWords(info);
    expect(words.length).toBeGreaterThan(5);
    for (const word of words) {
      expect(html, `the summary must not contain "${word}"`).not.toContain(word);
    }
  });

  it("says when media may not be shared", () => {
    const html = renderToStaticMarkup(
      <PackSummary info={{ ...info, redistributable: false }} onReset={() => {}} />,
    );
    expect(html).toContain("No, local use only");
  });

  it("uses the singular for one comparison", () => {
    const html = renderToStaticMarkup(
      <PackSummary info={{ ...info, pairs: info.pairs.slice(0, 1) }} onReset={() => {}} />,
    );
    expect(html).toContain("is 1 comparison");
    expect(html).not.toContain("are 1 comparisons");
  });
});

describe("ErrorList", () => {
  it("lists each problem with its code", () => {
    const html = renderToStaticMarkup(
      <ErrorList
        errors={[
          { code: "capture_mismatch", message: "pair x: codec differs" },
          { code: "hash_mismatch", message: "media/a.png changed" },
        ]}
      />,
    );
    expect(html).toContain("2 problems were");
    expect(html).toContain("capture_mismatch");
    expect(html).toContain("media/a.png changed");
    expect(html).toContain('role="alert"');
  });

  it("uses the singular for one problem", () => {
    const html = renderToStaticMarkup(
      <ErrorList errors={[{ code: "no_manifest", message: "m" }]} />,
    );
    expect(html).toContain("One problem was");
  });

  it("escapes text from the manifest", () => {
    const html = renderToStaticMarkup(
      <ErrorList errors={[{ code: "parse", message: '<img src=x onerror="alert(1)">' }]} />,
    );
    expect(html).not.toContain("<img");
    expect(html).toContain("&lt;img");
  });
});

describe("LoaderScreen", () => {
  const ready = { state: "ready", packSchema: "wtf.pack/v1", coreVersion: "0.0.0" } as const;
  const noop = () => {};

  it("offers the folder picker and says nothing is uploaded", () => {
    const html = renderToStaticMarkup(
      <LoaderScreen core={ready} screen={{ kind: "idle" }} onPick={noop} onReset={noop} />,
    );
    expect(html).toContain("Choose a pack folder");
    expect(html).toContain("nothing is sent anywhere");
    expect(html).toContain("Core 0.0.0 ready");
    expect(html).not.toContain("disabled");
  });

  it("disables the picker until the core has loaded", () => {
    const html = renderToStaticMarkup(
      <LoaderScreen
        core={{ state: "loading" }}
        screen={{ kind: "idle" }}
        onPick={noop}
        onReset={noop}
      />,
    );
    expect(html).toContain("disabled");
    expect(html).toContain("Loading the core...");
  });

  it("disables the picker and shows progress while checking files", () => {
    const html = renderToStaticMarkup(
      <LoaderScreen
        core={ready}
        screen={{ kind: "loading", progress: { done: 3, total: 12 } }}
        onPick={noop}
        onReset={noop}
      />,
    );
    expect(html).toContain("Checking files, 3 of 12");
    expect(html).toContain("disabled");
  });

  it("shows the errors and keeps the picker for another try", () => {
    const html = renderToStaticMarkup(
      <LoaderScreen
        core={ready}
        screen={{ kind: "failed", errors: [{ code: "no_manifest", message: "No manifest" }] }}
        onPick={noop}
        onReset={noop}
      />,
    );
    expect(html).toContain("This folder cannot be used as a pack");
    expect(html).toContain("Choose a pack folder");
  });

  it("shows a core failure", () => {
    const html = renderToStaticMarkup(
      <LoaderScreen
        core={{ state: "failed", message: "wasm blocked" }}
        screen={{ kind: "idle" }}
        onPick={noop}
        onReset={noop}
      />,
    );
    expect(html).toContain("The core could not be loaded: wasm blocked");
  });
});
