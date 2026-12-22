export function encodePng(width: number, height: number, rgb: Uint8Array): Buffer;

export function decodePng(bytes: Uint8Array): {
  width: number;
  height: number;
  rgb: Uint8Array;
};
