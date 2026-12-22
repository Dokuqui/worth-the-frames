// Checks that the text colours in apps/web/src/styles.css meet WCAG AA (4.5:1) on the
// backgrounds they are drawn on, in both the dark and the light theme.
// Run with: node tools/check-contrast.mjs

import { readFileSync } from "node:fs";

const css = readFileSync(new URL("../apps/web/src/styles.css", import.meta.url), "utf8");

function tokens(block) {
  const out = {};
  for (const [, name, value] of block.matchAll(/--([a-z-]+):\s*(#[0-9a-fA-F]{6})\s*;/g)) {
    out[name] = value;
  }
  return out;
}

const dark = tokens(css.match(/:root\s*\{([^}]*)\}/)[1]);
const light = {
  ...dark,
  ...tokens(css.match(/prefers-color-scheme: light\)\s*\{\s*:root\s*\{([^}]*)\}/)[1]),
};

function luminance(hex) {
  const channel = (i) => {
    const c = Number.parseInt(hex.slice(1 + 2 * i, 3 + 2 * i), 16) / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * channel(0) + 0.7152 * channel(1) + 0.0722 * channel(2);
}

export function ratio(a, b) {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

// [text token, background token]
const PAIRS = [
  ["text", "bg"],
  ["text", "surface"],
  ["muted", "bg"],
  ["muted", "surface"],
  ["accent", "bg"],
  ["on-accent", "accent"],
  ["ok", "surface"],
  ["error", "surface"],
];

let failed = false;
for (const [name, theme] of [
  ["dark", dark],
  ["light", light],
]) {
  for (const [fg, bg] of PAIRS) {
    const value = ratio(theme[fg], theme[bg]);
    const pass = value >= 4.5;
    failed ||= !pass;
    console.log(`${pass ? "ok  " : "FAIL"} ${name} ${fg} on ${bg}: ${value.toFixed(2)}`);
  }
}
if (failed) {
  process.exit(1);
}
