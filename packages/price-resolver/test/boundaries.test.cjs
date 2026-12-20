// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

/**
 * The boundaries the vectors cannot express in JSON: a value that arrived as something other than
 * price data, and the scale every amount the resolution returns is carried at.
 */

const api = require('../dist/index.cjs');

const AT = '2026-06-15T12:00:00.000Z';

test('UTC traces preserve significant sub-millisecond digits and equivalent offsets', () => {
  const offset = '2026-06-15T14:00:00.001020000+02:00';
  const instant = '2026-06-15T12:00:00.00102Z';
  expect(api.canonicalInstant(offset)).toBe(instant);
  expect(api.canonicalInstant(instant)).toBe(instant);
  expect(api.canonicalInstant('2026-06-15T12:00:00.001000000Z')).toBe('2026-06-15T12:00:00.001Z');
  expect(api.instantMillis('1969-12-31T23:59:59.999999999Z', 'at')).toBe(-1);

  const price = api.resolvePrice({
    currency: 'USD',
    at: offset,
    lists: [],
    candidates: [{ id: 'item', currency: 'USD', amount: '9' }],
  });
  expect(price.matchedRules).toContain(`context:USD@${instant}`);
});

/** @param call The call under test. @returns The code it refuses with, or `undefined`. */
function codeOf(call) {
  try {
    call();
    return undefined;
  } catch (error) {
    return error && error.code;
  }
}

/** A row as a framework would hand it over: a DTO instance with methods of its own. */
class PriceRowDto {
  constructor(id) {
    this.id = id;
    this.currency = 'USD';
    this.amount = '10.00';
  }

  toEntity() {
    return this;
  }
}

test("a request that is a class instance is refused: the primitive reads price data, not an object of someone else's making", () => {
  class ResolutionRequest {
    constructor() {
      this.currency = 'USD';
      this.at = AT;
      this.lists = [];
      this.candidates = [{ id: 'R1', currency: 'USD', amount: '10.00' }];
    }
  }

  expect(codeOf(() => api.resolvePrice(new ResolutionRequest()))).toBe('PRICE_REQUEST_INVALID');
});

test('a candidate row that is a DTO instance is refused rather than duck-typed', () => {
  expect(
    codeOf(() =>
      api.resolvePrice({
        currency: 'USD',
        at: AT,
        lists: [],
        candidates: [new PriceRowDto('R1')],
      }),
    ),
  ).toBe('PRICE_REQUEST_INVALID');
});

test('an amount that arrived as a float is refused: a price is decimal text, never a binary number', () => {
  expect(
    codeOf(() =>
      api.resolvePrice({
        currency: 'USD',
        at: AT,
        lists: [],
        candidates: [{ id: 'R1', currency: 'USD', amount: 0.1 + 0.2 }],
      }),
    ),
  ).toBe('PRICE_INVALID_DECIMAL');
});

test('a moment that arrived as a Date object is refused: the primitive states instants as text', () => {
  expect(
    codeOf(() =>
      api.resolvePrice({
        currency: 'USD',
        at: new Date('2026-06-15T12:00:00Z'),
        lists: [],
        candidates: [{ id: 'R1', currency: 'USD', amount: '10.00' }],
      }),
    ),
  ).toBe('PRICE_INVALID_DATE');
});

test('a currency that arrived as something other than text is refused', () => {
  expect(
    codeOf(() =>
      api.resolvePrice({
        currency: 840,
        at: AT,
        lists: [],
        candidates: [{ id: 'R1', currency: 'USD', amount: '10.00' }],
      }),
    ),
  ).toBe('PRICE_INVALID_CURRENCY');
});

test('nothing in the request is read that the specification does not name, whatever the host hung on it', () => {
  const request = {
    currency: 'USD',
    at: AT,
    lists: [],
    candidates: [{ id: 'R1', currency: 'USD', amount: '10.00' }],
  };

  // A host that hands over an object still wired to its request context, its ORM or its tenant.
  for (const field of ['tenantId', 'organizationId', 'repository', 'entityManager', 'RequestContext']) {
    Object.defineProperty(request, field, {
      enumerable: true,
      get() {
        throw new Error(`the resolution read the ambient ${field}`);
      },
    });
  }

  const result = api.resolvePrice(request);

  expect(result.kind).toBe('RESOLVED');
  expect(result.amount).toBe('10.000000');
});

test('the same data answered twice is the same answer: no clock, no context, no cache', () => {
  const first = api.resolvePrice(
    {
      currency: 'USD',
      at: AT,
      lists: [{ id: 'L1', code: 'SALE', type: 'SALE' }],
      candidates: [{ id: 'R1', currency: 'USD', amount: '10.00', priceListId: 'L1' }],
    },
    { bases: { base: () => null } },
  );
  const second = api.resolvePrice({
    currency: 'USD',
    at: AT,
    lists: [{ id: 'L1', code: 'SALE', type: 'SALE' }],
    candidates: [{ id: 'R1', currency: 'USD', amount: '10.00', priceListId: 'L1' }],
  });

  expect(second).toEqual(first);
});

test('every amount the resolution returns is carried at the storage scale and never wider', () => {
  const cases = [
    { currency: 'USD', amount: '10.00', roundTo: undefined },
    { currency: 'USD', amount: '10.00', roundTo: '0.50' },
    { currency: 'USD', amount: '10.00', roundTo: '0.005' },
    { currency: 'USD', amount: '10.00', roundTo: '3' },
    { currency: 'JPY', amount: '1234.5678', roundTo: undefined },
    { currency: 'JPY', amount: '1234', roundTo: '10' },
    { currency: 'BHD', amount: '1.234567', roundTo: '0.02' },
  ];

  for (const { currency, amount, roundTo } of cases) {
    const result = api.resolvePrice(
      {
        currency,
        at: AT,
        lists: [],
        candidates: [
          {
            id: 'R1',
            currency,
            amount,
            roundTo,
            computeMode: 'PERCENT_OFF',
            percent: '0',
            baseSource: 'LIST',
          },
        ],
      },
      { bases: { base: () => ({ amount, currency }) } },
    );

    const [, fraction = ''] = result.amount.split('.');

    // The resolution reports the storage scale whatever the currency's own decimals are: the currency
    // boundary is the caller's, so a wider answer would be a price the caller never asked to store.
    expect(fraction.length).toBe(api.AMOUNT_SCALE);

    if (roundTo) {
      expect(multipleOfStep(result.amount, roundTo)).toBe(true);
    }
  }
});

test('a derived amount is a whole multiple of the step it was given, at the scale that step needs', () => {
  const steps = ['0.01', '0.05', '0.5', '1', '5', '10', '0.005', '0.000001', '0.125'];

  for (const step of steps) {
    for (const base of ['10', '10.5', '1234', '0.7', '999999.999999']) {
      const result = api.resolvePrice(
        {
          currency: 'USD',
          at: AT,
          lists: [],
          candidates: [
            {
              id: 'R1',
              currency: 'USD',
              computeMode: 'PERCENT_OFF',
              percent: '0.16',
              roundTo: step,
              baseSource: 'LIST',
            },
          ],
        },
        { bases: { base: () => ({ amount: base, currency: 'USD' }) } },
      );

      expect(multipleOfStep(result.amount, step)).toBe(true);
    }
  }
});

/**
 * @param amount The amount the resolution returned.
 * @param step The price ending the row stated.
 * @returns Whether the amount is an exact whole multiple of the step, on integers rather than floats.
 */
function multipleOfStep(amount, step) {
  const scale = Math.max(amount.split('.')[1]?.length ?? 0, step.split('.')[1]?.length ?? 0);
  const units = (value) => BigInt(value.replace('.', '').padEnd(scale, '0').replace(/^-0/, '0'));

  return units(amount) % units(step) === 0n;
}
