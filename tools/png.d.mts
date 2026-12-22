/** Types for png.mjs, so the web tests can import it under strict TypeScript. */

/** Encodes 8-bit RGB pixels (`width * height * 3` bytes) as a PNG. */
export function encodePng(width: number, height: number, rgb: Uint8Array): Buffer;

/** Decodes a non-interlaced 8-bit RGB PNG. */
export function decodePng(bytes: Uint8Array): {
  width: number;
  height: number;
  rgb: Uint8Array;
};
