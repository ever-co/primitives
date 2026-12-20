// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

/** An explicit speed, route length multiplier and inclusive duration bounds. */
export interface TravelPolicy {
  /** Positive whole metres per hour. */
  readonly speedMetersPerHour: number;
  /** Positive thousandths of the input distance. Use 1000 for the original distance. */
  readonly detourPermille: number;
  readonly minSeconds: number;
  readonly maxSeconds: number;
}

function unsigned32(value: number): boolean {
  return Number.isInteger(value) && value >= 0 && value <= 0xffff_ffff;
}

/** Round travel time up once and clamp to whole seconds. Invalid input throws RangeError. */
export function estimateTravelSeconds(distanceMm: number, policy: TravelPolicy): number {
  if (!Number.isSafeInteger(distanceMm) || distanceMm < 0) {
    throw new RangeError('Distance must be a nonnegative safe integer in millimetres');
  }
  if (
    !policy || typeof policy !== 'object' || Array.isArray(policy) ||
    !Object.hasOwn(policy, 'speedMetersPerHour') || !Object.hasOwn(policy, 'detourPermille') ||
    !Object.hasOwn(policy, 'minSeconds') || !Object.hasOwn(policy, 'maxSeconds')
  ) throw new RangeError('Missing travel policy');
  const { speedMetersPerHour, detourPermille, minSeconds, maxSeconds } = policy;
  if (
    !unsigned32(speedMetersPerHour) || !speedMetersPerHour ||
    !unsigned32(detourPermille) || !detourPermille ||
    !unsigned32(minSeconds) || !unsigned32(maxSeconds) || minSeconds > maxSeconds
  ) throw new RangeError('Invalid travel policy');

  // The numerator can exceed 64 bits. Clamp before the conversion back to number.
  const numerator = BigInt(distanceMm) * BigInt(detourPermille) * 3600n;
  const denominator = BigInt(speedMetersPerHour) * 1_000_000n;
  const seconds = (numerator + denominator - 1n) / denominator;
  const capped = seconds > BigInt(maxSeconds) ? BigInt(maxSeconds) : seconds;
  return Math.max(minSeconds, Number(capped));
}
