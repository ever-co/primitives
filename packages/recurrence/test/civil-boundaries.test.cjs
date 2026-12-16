// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { addMonthsToDay, addDaysToDay, daysBetween } = require('../dist/index.cjs');
const iso = ms => new Date(ms).toISOString().slice(0, 10);

test.each([
  [1700,2,28,-120],
  [1900,3,31,-60],
  [2000,2,29,0],
  [2100,4,30,120],
  [2200,5,31,-120],
  [2300,6,30,60],
  [2400,2,29,0],
  [1700,12,31,-120],
  [1800,1,31,120],
  [1900,2,28,-60],
  [2000,12,31,0],
  [2100,1,31,120],
  [2200,2,28,-120],
  [2300,12,31,60],
  [2400,1,31,0],
  [1750,3,31,-120],
])('clamp month from %i-%i-%i by %i', (year, month, day, offset) => {
  const start = iso(Date.UTC(year, month - 1, day));
  const end = new Date(Date.UTC(year, month + offset, 0)).getUTCDate();
  const expected = iso(Date.UTC(year, month - 1 + offset, Math.min(day, end)));
  expect(addMonthsToDay(start, offset)).toBe(expected);
});

test.each([
  [1800,3,1,-730],
  [1900,2,28,-500],
  [2000,2,29,0],
  [2100,3,1,100],
  [2400,2,29,730],
  [1999,12,31,-1],
  [2000,1,1,1],
  [1899,12,31,-100],
  [1900,1,1,100],
  [2004,2,29,50],
  [2004,3,1,51],
  [1904,2,29,-400],
  [1904,3,1,-399],
  [2000,1,1,0],
  [2000,12,31,365],
])('invert day distance from %i-%i-%i by %i', (year, month, day, offset) => {
  const start = iso(Date.UTC(year, month - 1, day));
  const end = iso(Date.UTC(year, month - 1, day + offset));
  expect(addDaysToDay(start, offset)).toBe(end);
  expect(daysBetween(start, end)).toBe(offset);
  expect(addDaysToDay(end, -offset)).toBe(start);
});
