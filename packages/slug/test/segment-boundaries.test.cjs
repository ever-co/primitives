// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { slugViolation, truncateSlug } = require('../dist/index.cjs');
test.each([
  [3,5,2],
  [12,1,12],
  [4,4,4,4],
  [1,1,1,1,1,1],
  [12,12,12,12,12,12],
  [2,3,4,5],
  [1,11,1,11],
  [6,6,6],
  [1,2,3,4,5,6],
  [12,1,1,12],
  [3,3,3,3,3],
  [12,12,12],
].map(row => [row]))('cut before and after each separator %#', lengths => {
  const source = lengths.map((n, i) => String.fromCharCode(97 + i).repeat(n)).join('-');
  for (let end = 1; end <= source.length; end++) {
    const prefix = truncateSlug(source, end);
    expect(slugViolation(prefix)).toBeNull();
    expect(source.startsWith(prefix)).toBe(true);
    expect(prefix.length).toBe(end - Number(source[end - 1] === '-'));
    expect(truncateSlug(prefix, end)).toBe(prefix);
  }
});
