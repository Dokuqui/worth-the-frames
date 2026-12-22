// SHA-256 of a file, as 64 lowercase hex digits, using the browser's Web Crypto.

/** Returns the SHA-256 of the bytes as lowercase hex. */
export async function sha256Hex(bytes: ArrayBuffer): Promise<string> {
  const subtle = globalThis.crypto?.subtle;
  if (!subtle) {
    throw new Error("Web Crypto is not available. Use https or localhost, or a newer browser.");
  }
  const digest = new Uint8Array(await subtle.digest("SHA-256", bytes));
  return Array.from(digest, (byte) => byte.toString(16).padStart(2, "0")).join("");
}
