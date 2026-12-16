// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { Money, RoundingMode, toUnitsAtScale } = require('../dist/index.cjs');

// Compare against the exact integer remainder, independently of the strategy's guard precision.
function expected(n, d, p, m) {
  const s = (n < 0n) !== (d < 0n) ? -1n : 1n;
  const a = n < 0n ? -n : n;
  const b = d < 0n ? -d : d;
  const scale = 10n ** BigInt(p);
  const num = a * scale;
  const q = num / b;
  const r = num % b;
  let res = q;
  if (r !== 0n) {
    if (m === 'NONE') return 'ROUNDING_REQUIRED';
    const twiceR = 2n * r;
    if (m === 'UP') res += 1n;
    else if (m === 'HALF_UP') { if (twiceR >= b) res += 1n; }
    else if (m === 'HALF_EVEN') {
      if (twiceR > b || (twiceR === b && q % 2n !== 0n)) res += 1n;
    }
  }
  return s * res;
}

test.each(Object.values(RoundingMode))('division keeps sub-guard remainders for %s', mode => {
  for (const n of [-150001n, -50001n, -1n, 0n, 1n, 49999n, 50000n, 50001n, 150001n]) {
    const value = Money.of(n.toString(), 'USD');
    for (const d of [-100000n, -7n, 2n, 7n, 100000n, 100000000000000000n]) {
      for (const places of [0, 2, 6, 12]) {
        const result = expected(n, d, places, mode);
        const run = () => value.divide(d.toString(), { scale: places, mode });
        if (result === 'ROUNDING_REQUIRED') {
          expect(run).toThrow(expect.objectContaining({ code: result }));
        } else {
          expect(toUnitsAtScale(run().amount, places)).toBe(result);
        }
      }
    }
  }
});
