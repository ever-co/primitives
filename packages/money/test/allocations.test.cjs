// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
const { Money, RoundingMode } = require('../dist/index.cjs');

describe('Money.allocate', () => {
  const sumMinor = (parts) => parts.reduce((s, p) => s + p.toMinorUnits(), 0n);

  it('conserves minor units for positive, negative, and zero amounts', () => {
    const amounts = [
      '0',
      '1',
      '10',
      '100',
      '-1',
      '-10',
      '-100',
      '0.01',
      '-0.01',
      '0.00',
      '1.00',
      '-1.00',
    ];
    const weights = [
      [1, 1, 1],
      [1, 2, 3],
      [10, 20, 30],
      [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
      [0, 1, 2],
    ];

    for (const amt of amounts) {
      for (const w of weights) {
        const m = Money.of(amt, 'USD');
        const parts = m.allocate(w);
        expect(sumMinor(parts)).toBe(m.toMinorUnits());
      }
    }
  });

  it('conserves minor units across different currency precisions', () => {
    const cases = [
      { cur: 'USD', dec: 2, amt: '10.00', w: [1, 1, 1] },
      { cur: 'JPY', dec: 0, amt: '100', w: [1, 1, 1] },
      { cur: 'KWD', dec: 3, amt: '1.000', w: [1, 1, 1] },
      { cur: 'USD', dec: 2, amt: '-10.00', w: [1, 2, 3] },
      { cur: 'JPY', dec: 0, amt: '-100', w: [1, 2, 3] },
      { cur: 'KWD', dec: 3, amt: '-1.000', w: [1, 2, 3] },
      { cur: 'USD', dec: 2, amt: '0.00', w: [1, 2, 3] },
      { cur: 'JPY', dec: 0, amt: '0', w: [1, 2, 3] },
      { cur: 'KWD', dec: 3, amt: '0.000', w: [1, 2, 3] },
    ];

    for (const c of cases) {
      const m = Money.of(c.amt, c.cur, c.dec);
      const parts = m.allocate(c.w);
      expect(sumMinor(parts)).toBe(m.toMinorUnits());
    }
  });

  it('handles small fractions and many weights', () => {
    const m = Money.of('0.01', 'USD');
    const parts = m.allocate([1, 1, 1]);
    expect(sumMinor(parts)).toBe(1n);
    expect(parts.map((p) => p.toMinorUnits())).toEqual([1n, 0n, 0n]);

    const many = Money.of('1.00', 'USD');
    const w = Array(100).fill(1);
    const p = many.allocate(w);
    expect(sumMinor(p)).toBe(100n);
    expect(p.filter((x) => x.toMinorUnits() === 1n).length).toBe(100);
  });

  it('resolves ties deterministically', () => {
    const m = Money.of('1.00', 'USD');
    const parts = m.allocate([1, 1, 1]);
    expect(parts.map((p) => p.toMinorUnits())).toEqual([34n, 33n, 33n]);

    const neg = Money.of('-1.00', 'USD');
    const nParts = neg.allocate([1, 1, 1]);
    expect(nParts.map((p) => p.toMinorUnits())).toEqual([-34n, -33n, -33n]);
  });

  it('matches exact default division 5/7 and HALF_EVEN tie', () => {
    const d = Money.of('5', 'USD').divide('7');
    expect(d.amount).toBe('0.714285714286');

    const tie = Money.of('0.125', 'USD').round(RoundingMode.HALF_EVEN, 2);
    expect(tie.amount).toBe('0.12');
  });
});
