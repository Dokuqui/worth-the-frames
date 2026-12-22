// Builds the Rust core for the browser and generates the TypeScript types.
//
// Steps:
//   1. cargo build wtf-wasm for wasm32-unknown-unknown (release)
//   2. wasm-bindgen CLI, whose version must match the crate version in Cargo.toml exactly
//   3. json-schema-to-typescript, from schemas/wtf.bridge.v1.schema.json
//
// Output goes to src/wasm and src/generated, both ignored by git.

import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { compile } from "json-schema-to-typescript";

const webDir = join(dirname(fileURLToPath(import.meta.url)), "..");
const repoDir = join(webDir, "..", "..");

function run(command, args, options = {}) {
  execFileSync(command, args, { stdio: "inherit", cwd: repoDir, ...options });
}

function capture(command, args) {
  return execFileSync(command, args, { cwd: repoDir, encoding: "utf8" }).trim();
}

// The version pinned in Cargo.toml, such as "=0.2.130".
const cargoToml = readFileSync(join(repoDir, "Cargo.toml"), "utf8");
const pinned = /^wasm-bindgen\s*=\s*"=([^"]+)"/m.exec(cargoToml)?.[1];
if (!pinned) {
  throw new Error('Cargo.toml must pin wasm-bindgen exactly, like wasm-bindgen = "=0.2.130".');
}

let installed;
try {
  installed = /(\d+\.\d+\.\d+)/.exec(capture("wasm-bindgen", ["--version"]))?.[1];
} catch {
  throw new Error(
    `wasm-bindgen CLI not found. Install the exact version with:\n  cargo install wasm-bindgen-cli --version ${pinned} --locked`,
  );
}
if (installed !== pinned) {
  throw new Error(
    `wasm-bindgen CLI is ${installed} but Cargo.toml pins ${pinned}. Install the matching one:\n  cargo install wasm-bindgen-cli --version ${pinned} --locked`,
  );
}

console.log("Building wtf-wasm...");
run("cargo", [
  "build",
  "-p",
  "wtf-wasm",
  "--target",
  "wasm32-unknown-unknown",
  "--release",
  "--locked",
]);

const wasmOut = join(webDir, "src", "wasm");
rmSync(wasmOut, { recursive: true, force: true });
mkdirSync(wasmOut, { recursive: true });
const targetDir = process.env.CARGO_TARGET_DIR ?? join(repoDir, "target");
run("wasm-bindgen", [
  join(targetDir, "wasm32-unknown-unknown", "release", "wtf_wasm.wasm"),
  "--target",
  "web",
  "--out-dir",
  wasmOut,
]);

console.log("Generating TypeScript types...");
const schemaPath = join(repoDir, "schemas", "wtf.bridge.v1.schema.json");
const schema = JSON.parse(readFileSync(schemaPath, "utf8"));
const types = await compile(schema, "BridgeTypes", {
  bannerComment:
    "/* Generated from schemas/wtf.bridge.v1.schema.json by scripts/build-wasm.mjs. Do not edit. */",
  additionalProperties: false,
  format: false,
});
const generatedOut = join(webDir, "src", "generated");
mkdirSync(generatedOut, { recursive: true });
writeFileSync(join(generatedOut, "bridge-types.ts"), types);

console.log("Done.");
