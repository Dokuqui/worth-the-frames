import type {
  ErrorItem,
  Failure,
  PackInfo,
  ResolveInput,
  SettingResolution,
  Versions,
} from "./generated/bridge-types";
import initWasm, * as wasm from "./wasm/wtf_wasm";

export type {
  ErrorItem,
  PackInfo,
  PairInfo,
  PairVariants,
  PairVotesInput,
  RawVote,
  ResolveInput,
  SettingCosts,
  SettingResolution,
  VariantId,
  VariantInfo,
  Versions,
} from "./generated/bridge-types";

export type Outcome<T> = { ok: true; value: T } | { ok: false; errors: ErrorItem[] };

export type WasmSource = Parameters<typeof initWasm>[0];

let ready: Promise<unknown> | undefined;

export function loadCore(source?: WasmSource): Promise<unknown> {
  ready ??= initWasm(source);
  return ready;
}

function isFailure(value: unknown): value is Failure {
  return (
    typeof value === "object" &&
    value !== null &&
    (value as { ok?: unknown }).ok === false &&
    Array.isArray((value as { errors?: unknown }).errors)
  );
}

function parse<T>(text: string): Outcome<T> {
  const value: unknown = JSON.parse(text);
  if (isFailure(value)) {
    return { ok: false, errors: value.errors };
  }
  if (typeof value === "object" && value !== null && (value as { ok?: unknown }).ok === true) {
    return { ok: true, value: (value as { value: T }).value };
  }
  return {
    ok: false,
    errors: [{ code: "internal", message: "The core returned an unexpected result." }],
  };
}

export function versions(): Outcome<Versions> {
  return parse<Versions>(wasm.versions());
}

export function readPack(manifestJson: string, availablePaths: string[]): Outcome<PackInfo> {
  return parse<PackInfo>(wasm.readPack(manifestJson, JSON.stringify(availablePaths)));
}

export function resolveSetting(input: ResolveInput): Outcome<SettingResolution> {
  return parse<SettingResolution>(wasm.resolveSetting(JSON.stringify(input)));
}
