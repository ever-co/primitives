// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

/** A two-dimensional GeoJSON point, in degrees. Longitude comes first. */
export interface GeoPoint {
  readonly type: 'Point';
  readonly coordinates: readonly [longitude: number, latitude: number];
}

/** Validate an unknown point and copy just its geometry. Invalid values return null. */
export function parsePoint(value: unknown): GeoPoint | null {
  if (
    !value || typeof value !== 'object' || Array.isArray(value) ||
    !Object.hasOwn(value, 'type') || !Object.hasOwn(value, 'coordinates') ||
    !('type' in value) || value.type !== 'Point' || !('coordinates' in value)
  ) return null;
  const pair: unknown = value.coordinates;
  if (!Array.isArray(pair) || pair.length !== 2 || !Object.hasOwn(pair, 0) || !Object.hasOwn(pair, 1)) return null;
  const lon: unknown = pair[0];
  const lat: unknown = pair[1];
  if (
    typeof lon !== 'number' || !Number.isFinite(lon) || Math.abs(lon) > 180 ||
    typeof lat !== 'number' || !Number.isFinite(lat) || Math.abs(lat) > 90
  ) return null;
  return Object.freeze({ type: 'Point', coordinates: Object.freeze([lon, lat] as const) });
}

const diameterMm = 12_742_000_000;
const halfDegree = Math.PI / 360;

// Keep the same binary64 operations in both implementations. Platform trigonometric
// functions can put the same point on different sides of a rounding boundary.
function sinHalf(degrees: number): number {
  const x = degrees * halfDegree;
  const square = x * x;
  // Sine through degree 23 on [0, pi/2], evaluated from the smallest term.
  let p = 1;
  for (let n = 23; n >= 3; n -= 2) p = 1 - (square * p) / (n * (n - 1));
  return x * p;
}

function atanUnit(ratio: number): number {
  // Two half-angle reductions take [0, 1] to [0, tan(pi/16)].
  const half = ratio / (1 + Math.sqrt(1 + ratio * ratio));
  const x = half / (1 + Math.sqrt(1 + half * half));
  const square = x * x;
  let p = 0;
  for (let n = 23; n >= 3; n -= 2) p = 1 / n - square * p;
  return 4 * x * (1 - square * p);
}

function squaredSin(degrees: number): number {
  const sine = sinHalf(degrees);
  return sine * sine;
}

/** Shortest spherical arc in whole millimetres. Throws RangeError for invalid points. */
export function distanceMillimeters(from: GeoPoint, to: GeoPoint): number {
  const a = parsePoint(from);
  const b = parsePoint(to);
  if (!a || !b) throw new RangeError('Invalid geographic point');
  const [lonA, latA] = a.coordinates;
  const [lonB, latB] = b.coordinates;
  const delta = Math.abs(lonA - lonB);
  const span = delta <= 180 ? delta : (180 - Math.abs(lonA)) + (180 - Math.abs(lonB));
  const weight = sinHalf(180 - 2 * Math.abs(latA)) * sinHalf(180 - 2 * Math.abs(latB));
  // Compute both squared half-chords directly. Subtracting either from one
  // would discard the short arc near coincident or antipodal points.
  const near = squaredSin(Math.abs(latA - latB)) + weight * squaredSin(span);
  const far = squaredSin(Math.abs(latA + latB)) + weight * squaredSin(180 - span);
  const halfAngle = near <= far
    ? atanUnit(Math.sqrt(near / far))
    : Math.PI / 2 - atanUnit(Math.sqrt(far / near));
  return Math.round(diameterMm * halfAngle);
}

/** Inclusive boundary on the same integer distance returned to the caller. */
export function withinRadius(from: GeoPoint, to: GeoPoint, radiusMillimeters: number): boolean {
  if (!Number.isSafeInteger(radiusMillimeters) || radiusMillimeters < 0) {
    throw new RangeError('Radius must be a nonnegative safe integer in millimetres');
  }
  return distanceMillimeters(from, to) <= radiusMillimeters;
}
