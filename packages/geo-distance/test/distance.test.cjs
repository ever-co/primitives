// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { parsePoint, distanceMillimeters, withinRadius } = require('../dist/index.cjs');
const distances = require('../../../spec/geo-distance/vectors/distances.json');
const points = require('../../../spec/geo-distance/vectors/points.json');
const point = coordinates => ({ type: 'Point', coordinates });

test.each(points)('$id', ({ input, valid }) => {
  expect(parsePoint(input)).toEqual(valid ? point(input.coordinates) : null);
});

test.each(distances)('$id', ({ a, b, mm }) => {
  const x = point(a), y = point(b);
  expect(distanceMillimeters(x, y)).toBe(mm);
  expect(distanceMillimeters(y, x)).toBe(mm);
  expect(withinRadius(x, y, mm)).toBe(true);
  if (mm) expect(withinRadius(x, y, mm - 1)).toBe(false);
  expect(withinRadius(x, y, 50_000_000)).toBe(mm <= 50_000_000);
});

test('parsed positions do not keep references to input', () => {
  const source = point([15, 20]);
  const accepted = parsePoint(source);
  source.coordinates[0] = 90;
  expect(accepted.coordinates).toEqual([15, 20]);
  expect(Object.isFrozen(accepted)).toBe(true);
  expect(Object.isFrozen(accepted.coordinates)).toBe(true);
});

test('rejects invalid coordinates even when validation was skipped', () => {
  const origin = point([0, 0]);
  for (const bad of [NaN, Infinity, -Infinity, undefined]) {
    expect(parsePoint(point([bad, 0]))).toBeNull();
    expect(parsePoint(point([0, bad]))).toBeNull();
    expect(() => distanceMillimeters(origin, point([bad, 0]))).toThrow(RangeError);
    expect(() => withinRadius(point([0, bad]), origin, 100)).toThrow(RangeError);
  }
  expect(parsePoint(Object.create(origin))).toBeNull();
  expect(parsePoint(Object.assign([], origin))).toBeNull();
});

test('radius is a nonnegative safe integer in millimetres', () => {
  const p = point([0, 0]);
  for (const radius of [-1, 0.1, null, '1', false, Infinity, NaN, 2 ** 53]) {
    expect(() => withinRadius(p, p, radius)).toThrow(RangeError);
  }
  expect(withinRadius(p, p, Number.MAX_SAFE_INTEGER)).toBe(true);
});
