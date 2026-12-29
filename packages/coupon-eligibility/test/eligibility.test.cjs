// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { couponEligibility } = require('../dist/index.cjs');
const { cases, invalid } = require('../../../spec/coupon-eligibility/vectors/eligibility.json');
const refusal = expect.objectContaining({ code: 'COUPON_ELIGIBILITY_INVALID_INPUT' });
const terms = Object.freeze({ linked: true, active: true, usageCount: 0, perCustomerLimit: 1 });

test.each(cases)('$name', ({ coupon, at, customer, result }) => {
  expect(couponEligibility(Object.freeze(coupon), at, customer)).toBe(result);
});

test.each(invalid)('refuse out-of-range values %#', ({ coupon, at, customer }) => {
  expect(() => couponEligibility(coupon, at, customer)).toThrow(refusal);
});

test('reject malformed values instead of coercing or treating them as absent', () => {
  for (const coupon of [undefined, [], false, {}, { ...terms, active: 1 }, { ...terms, linked: null }]) {
    expect(() => couponEligibility(coupon, 0, 'pending')).toThrow(refusal);
  }
  for (const value of ['0', false, 1.1, NaN, Infinity, {}, 2n]) {
    for (const field of ['startsAt', 'endsAt', 'usageCount', 'usageLimit', 'perCustomerLimit']) {
      expect(() => couponEligibility({ ...terms, [field]: value }, 0, 'anonymous')).toThrow(refusal);
    }
    expect(() => couponEligibility(terms, value, 'pending')).toThrow(refusal);
    expect(() => couponEligibility(terms, 0, value)).toThrow(refusal);
  }
  for (const bad of [null, undefined, 'unknown']) {
    expect(() => couponEligibility(terms, 0, bad)).toThrow(refusal);
  }
});

test('read a count only when needed and decide again at the same instant', () => {
  const count = jest.fn(() => 1);
  function check(coupon, at) {
    const first = couponEligibility(coupon, at, 'pending');
    return first === 'NEEDS_CUSTOMER_COUNT' ? couponEligibility(coupon, at, count()) : first;
  }
  expect(check({ ...terms, endsAt: 20 }, 20)).toBe('COUPON_EXPIRED');
  expect(check({ ...terms, usageLimit: 0 }, 20)).toBe('COUPON_LIMIT_EXCEEDED');
  expect(check({ ...terms, perCustomerLimit: 0 }, 20)).toBe('ELIGIBLE');
  expect(count).not.toHaveBeenCalled();
  expect(check({ ...terms, endsAt: 20 }, 19)).toBe('COUPON_CUSTOMER_LIMIT_EXCEEDED');
  expect(count).toHaveBeenCalledTimes(1);
});
