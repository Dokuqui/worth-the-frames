// A small PNG encoder and decoder for 8-bit RGB images, using only Node built-ins.
//
// It exists so the demo pack generator needs no dependencies. The decoder reads what the encoder
// writes, and also standard non-interlaced 8-bit RGB files.

import { crc32, deflateSync, inflateSync } from "node:zlib";

const SIGNATURE = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
const BYTES_PER_PIXEL = 3;

function chunk(type, data) {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(type, "ascii"), data]);
  const checksum = Buffer.alloc(4);
  checksum.writeUInt32BE(crc32(body));
  return Buffer.concat([length, body, checksum]);
}

/** Cost of a filtered row: the sum of the bytes read as signed numbers. Lower compresses better. */
function rowCost(row) {
  let cost = 0;
  for (const value of row) {
    cost += value < 128 ? value : 256 - value;
  }
  return cost;
}

/**
 * Encodes 8-bit RGB pixels as a PNG. The row filter is chosen per row, so the output is smaller
 * but the same on every machine for the same input and the same zlib.
 *
 * @param {number} width
 * @param {number} height
 * @param {Uint8Array} rgb `width * height * 3` bytes
 * @returns {Buffer}
 */
export function encodePng(width, height, rgb) {
  const stride = width * BYTES_PER_PIXEL;
  if (rgb.length !== stride * height) {
    throw new Error("pixel data does not match the image size");
  }

  const raw = Buffer.alloc(height * (stride + 1));
  for (let y = 0; y < height; y += 1) {
    const row = rgb.subarray(y * stride, (y + 1) * stride);
    const up = y > 0 ? rgb.subarray((y - 1) * stride, y * stride) : null;

    const none = Buffer.from(row);
    const sub = Buffer.alloc(stride);
    const upFiltered = Buffer.alloc(stride);
    for (let i = 0; i < stride; i += 1) {
      const left = i >= BYTES_PER_PIXEL ? row[i - BYTES_PER_PIXEL] : 0;
      sub[i] = (row[i] - left) & 0xff;
      upFiltered[i] = (row[i] - (up ? up[i] : 0)) & 0xff;
    }

    const candidates = [none, sub, upFiltered];
    let best = 0;
    for (let type = 1; type < candidates.length; type += 1) {
      if (rowCost(candidates[type]) < rowCost(candidates[best])) {
        best = type;
      }
    }
    raw[y * (stride + 1)] = best;
    candidates[best].copy(raw, y * (stride + 1) + 1);
  }

  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header[8] = 8; // bit depth
  header[9] = 2; // colour type: RGB
  header[10] = 0; // compression
  header[11] = 0; // filter method
  header[12] = 0; // no interlacing

  return Buffer.concat([
    SIGNATURE,
    chunk("IHDR", header),
    chunk("IDAT", deflateSync(raw, { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

function paeth(a, b, c) {
  const p = a + b - c;
  const pa = Math.abs(p - a);
  const pb = Math.abs(p - b);
  const pc = Math.abs(p - c);
  if (pa <= pb && pa <= pc) return a;
  return pb <= pc ? b : c;
}

/**
 * Decodes a non-interlaced 8-bit RGB PNG.
 *
 * @param {Uint8Array} bytes
 * @returns {{ width: number, height: number, rgb: Uint8Array }}
 */
export function decodePng(bytes) {
  const data = Buffer.from(bytes);
  if (!data.subarray(0, 8).equals(SIGNATURE)) {
    throw new Error("not a PNG file");
  }

  let width = 0;
  let height = 0;
  const parts = [];
  let offset = 8;
  while (offset < data.length) {
    const length = data.readUInt32BE(offset);
    const type = data.toString("ascii", offset + 4, offset + 8);
    const body = data.subarray(offset + 8, offset + 8 + length);
    const expected = data.readUInt32BE(offset + 8 + length);
    if (crc32(data.subarray(offset + 4, offset + 8 + length)) !== expected) {
      throw new Error(`bad checksum in ${type} chunk`);
    }
    if (type === "IHDR") {
      width = body.readUInt32BE(0);
      height = body.readUInt32BE(4);
      if (body[8] !== 8 || body[9] !== 2 || body[12] !== 0) {
        throw new Error("only non-interlaced 8-bit RGB PNG files are supported");
      }
    } else if (type === "IDAT") {
      parts.push(body);
    } else if (type === "IEND") {
      break;
    }
    offset += 12 + length;
  }

  const raw = inflateSync(Buffer.concat(parts));
  const stride = width * BYTES_PER_PIXEL;
  if (raw.length !== height * (stride + 1)) {
    throw new Error("pixel data does not match the image size");
  }

  const rgb = new Uint8Array(height * stride);
  for (let y = 0; y < height; y += 1) {
    const filter = raw[y * (stride + 1)];
    for (let i = 0; i < stride; i += 1) {
      const value = raw[y * (stride + 1) + 1 + i];
      const left = i >= BYTES_PER_PIXEL ? rgb[y * stride + i - BYTES_PER_PIXEL] : 0;
      const up = y > 0 ? rgb[(y - 1) * stride + i] : 0;
      const upLeft =
        y > 0 && i >= BYTES_PER_PIXEL ? rgb[(y - 1) * stride + i - BYTES_PER_PIXEL] : 0;
      let predicted;
      switch (filter) {
        case 0:
          predicted = 0;
          break;
        case 1:
          predicted = left;
          break;
        case 2:
          predicted = up;
          break;
        case 3:
          predicted = (left + up) >> 1;
          break;
        case 4:
          predicted = paeth(left, up, upLeft);
          break;
        default:
          throw new Error(`unknown row filter ${filter}`);
      }
      rgb[y * stride + i] = (value + predicted) & 0xff;
    }
  }
  return { width, height, rgb };
}
