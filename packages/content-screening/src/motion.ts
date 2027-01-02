// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

/** Whether a picture shows one image, several in turn, or cannot be told. */
export type Motion = 'still' | 'animated' | 'unknown';

const PNG = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
const JPEG = [0xff, 0xd8, 0xff];
const GIF_HEADER = 13;
const GIF_EXTENSION = 0x21;
const GIF_IMAGE = 0x2c;
const GIF_END = 0x3b;
const WEBP_ANIMATION_FLAG = 0x02;

function startsWith(bytes: Uint8Array, start: readonly number[]): boolean {
  return start.every((byte, at) => bytes[at] === byte);
}

function word(bytes: Uint8Array, at: number): string {
  return String.fromCharCode(...bytes.subarray(at, at + 4));
}

function view(bytes: Uint8Array): DataView {
  return new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
}

function pngMotion(bytes: Uint8Array): Motion {
  const numbers = view(bytes);
  let at = PNG.length;
  while (at + 12 <= bytes.length) {
    const kind = word(bytes, at + 4);
    if (kind === 'acTL') return 'animated';
    if (kind === 'IEND') return 'still';
    at += 12 + numbers.getUint32(at);
  }
  return 'unknown';
}

/** The bytes of a GIF colour table, or 0 when `flags` announce none. */
function colourTable(flags: number): number {
  const announced = (flags & 0x80) !== 0;
  return announced ? 3 * 2 ** ((flags & 0x07) + 1) : 0;
}

/** Where the blocks of data starting at `at` end. */
function afterBlocks(bytes: Uint8Array, at: number): number {
  let next = at;
  let size = bytes[next];
  while (size !== undefined && size !== 0) {
    next += 1 + size;
    size = bytes[next];
  }
  return next + 1;
}

function gifMotion(bytes: Uint8Array): Motion {
  let at = GIF_HEADER + colourTable(bytes[10] ?? 0);
  let images = 0;
  while (at < bytes.length) {
    const block = bytes[at];
    if (block === GIF_END) return images === 1 ? 'still' : 'unknown';
    if (block === GIF_EXTENSION) {
      at = afterBlocks(bytes, at + 2);
    } else if (block === GIF_IMAGE) {
      images += 1;
      if (images > 1) return 'animated';
      at = afterBlocks(bytes, at + 11 + colourTable(bytes[at + 9] ?? 0));
    } else {
      return 'unknown';
    }
  }
  return 'unknown';
}

function webpMotion(bytes: Uint8Array): Motion {
  const numbers = view(bytes);
  const end = 8 + numbers.getUint32(4, true);
  if (end > bytes.length) return 'unknown';
  let at = 12;
  let images = 0;
  while (at + 8 <= end) {
    const kind = word(bytes, at);
    const flags = bytes[at + 8] ?? 0;
    const announced = kind === 'VP8X' && (flags & WEBP_ANIMATION_FLAG) !== 0;
    if (announced || kind === 'ANIM' || kind === 'ANMF') return 'animated';
    if (kind === 'VP8 ' || kind === 'VP8L') images += 1;
    const size = numbers.getUint32(at + 4, true);
    at += 8 + size + (size % 2);
  }
  return images === 1 && at === end ? 'still' : 'unknown';
}

/**
 * Reads whether a PNG, JPEG, GIF or WebP picture moves. A checker that is shown a moving picture
 * usually judges its first image only: take nothing but `still` when what is shown has to be what
 * was checked.
 */
export function readMotion(bytes: Uint8Array): Motion {
  if (startsWith(bytes, JPEG)) return 'still';
  if (startsWith(bytes, PNG)) return pngMotion(bytes);
  const name = word(bytes, 0);
  if (name === 'GIF8') return gifMotion(bytes);
  const webp = name === 'RIFF' && word(bytes, 8) === 'WEBP';
  return webp ? webpMotion(bytes) : 'unknown';
}
