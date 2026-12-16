// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

export type AddressFamily = 4 | 6;

function ipv4(value: string): number[] | null {
  const octets = value.split('.');
  if (octets.length !== 4 || octets.some(part => !/^(?:0|[1-9]\d{0,2})$/.test(part) || Number(part) > 255)) {
    return null;
  }
  return octets.map(Number);
}

function words(part: string): number[] | null {
  if (!part) return [];
  const groups = part.split(':');
  if (groups.some(group => !/^[\da-f]{1,4}$/i.test(group))) return null;
  return groups.map(group => Number.parseInt(group, 16));
}

function ipv6(value: string): number[] | null {
  let text = value;
  if (text.includes('.')) {
    const start = text.lastIndexOf(':') + 1;
    const tail = ipv4(text.slice(start));
    if (!start || !tail) return null;
    text = text.slice(0, start) + (tail[0]! * 256 + tail[1]!).toString(16) + ':' +
      (tail[2]! * 256 + tail[3]!).toString(16);
  }
  const halves = text.split('::');
  if (halves.length > 2) return null;
  const left = words(halves[0]!);
  const right = words(halves[1] ?? '');
  if (!left || !right) return null;
  if (halves.length === 1) return left.length === 8 ? left : null;
  const missing = 8 - left.length - right.length;
  return missing > 0 ? [...left, ...new Array<number>(missing).fill(0), ...right] : null;
}

function publicV4(a: number, b: number, c: number): boolean {
  if (a === 0 || a === 10 || a === 127 || a >= 224) return false;
  if (a === 100 && b >= 64 && b < 128) return false;
  if (a === 169 && b === 254) return false;
  if (a === 172 && b >= 16 && b < 32) return false;
  if (a === 192 && (b === 168 || (b === 0 && (c === 0 || c === 2)) || (b === 88 && c === 99))) return false;
  if (a === 198 && (b === 18 || b === 19 || (b === 51 && c === 100))) return false;
  return !(a === 203 && b === 0 && c === 113);
}

function embedded(high: number, low: number): boolean {
  return publicV4(high >>> 8, high & 255, low >>> 8);
}

function publicV6(groups: number[]): boolean {
  const first = groups[0]!;
  const second = groups[1]!;
  if (groups.slice(0, 5).every(n => n === 0) && groups[5] === 0xffff) {
    return embedded(groups[6]!, groups[7]!);
  }
  if (first === 0x2002) return embedded(second, groups[2]!);
  // Only global unicast. Exclude protocol assignments and documentation ranges.
  if ((first & 0xe000) !== 0x2000) return false;
  if (first === 0x2001 && (second <= 0x01ff || second === 0x0db8)) return false;
  return !(first === 0x3fff && second < 0x1000);
}

/** Parse an unbracketed resolver answer without hostname or URL coercions. */
export function publicAddressFamily(input: string): AddressFamily | null {
  if (typeof input !== 'string' || input.length > 45 || /[^\da-f:.]/i.test(input)) return null;
  if (input.includes(':')) {
    const groups = ipv6(input);
    return groups && publicV6(groups) ? 6 : null;
  }
  const bytes = ipv4(input);
  return bytes && publicV4(bytes[0]!, bytes[1]!, bytes[2]!) ? 4 : null;
}

export function isPublicAddress(input: string): boolean {
  return publicAddressFamily(input) !== null;
}
