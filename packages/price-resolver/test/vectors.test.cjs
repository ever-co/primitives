// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

/**
 * Replays every shared vector in `spec/price-resolver/vectors/`.
 *
 * The expectations were written from the pinned product behaviour (the `path:line` each row cites) and
 * from the specification, never from this implementation: a row that this package disagrees with is a
 * bug in one of the two, and the row is what decides.
 */

const api = require('../dist/index.cjs');

const VECTOR_DIRECTORY = '../../../spec/price-resolver/vectors';

/** Every vector file and how many rows the specification says it holds. */
const FILES = [
  ['functions.json', 44],
  ['edges.json', 14],
  ['eligibility.json', 26],
  ['windows.json', 12],
  ['bands.json', 14],
  ['percent.json', 15],
  ['rounding.json', 15],
  ['chains.json', 8],
  ['bases.json', 12],
  ['precedence.json', 18],
  ['references.json', 12],
  ['tax.json', 18],
  ['margin.json', 11],
  ['validation.json', 22],
];

const PURE = {
  windowContains: ([startsAt, endsAt, at]) => api.windowContains(startsAt, endsAt, at),
  periodsOverlap: ([leftStart, leftEnd, rightStart, rightEnd]) =>
    api.periodsOverlap(leftStart, leftEnd, rightStart, rightEnd),
  tierOverlaps: ([leftMin, leftMax, rightMin, rightMax]) =>
    api.tierOverlaps(leftMin, leftMax, rightMin, rightMax),
  tierContains: ([quantity, minQuantity, maxQuantity]) =>
    api.tierContains(quantity, minQuantity, maxQuantity),
  minimumPriceForMargin: ([cost, minMarginPercent, currency]) =>
    api.minimumPriceForMargin(cost, minMarginPercent, currency).amount,
};

/** @param row One vector row. @returns The message of the refusal the row expects, or `undefined`. */
function refusalCodeOf(row) {
  try {
    if (row.input.call) {
      const value = PURE[row.input.call](row.input.args);
      return `no refusal, answered ${String(value)}`;
    }

    const result = api.resolvePrice(row.input.request, portsOf(row.input));
    return `no refusal, resolved ${result.kind} ${JSON.stringify(result)}`;
  } catch (error) {
    return error && error.code;
  }
}

/**
 * Turns the vector's data blocks into the ports a host would supply. The primitive itself never sees
 * these blocks; it only ever sees the ports built here.
 *
 * @param input The row's input. @returns The second argument of `resolvePrice`.
 */
function portsOf(input) {
  const ports = {};

  if (input.bases) {
    const bases = input.bases;
    ports.bases = { base: ({ candidate }) => (candidate.id in bases ? bases[candidate.id] : null) };
  }

  if (input.rules) {
    const rules = input.rules;
    ports.rules = { applicability: (candidate) => (candidate.id in rules ? rules[candidate.id] : null) };
  }

  if (input.taxPreferences) {
    const preferences = input.taxPreferences;
    ports.taxPreferences = {
      preference: (attribute, value) => {
        const match = preferences.find((row) => row.attribute === attribute && row.value === value);

        return match ? match.answer : null;
      },
    };
  }

  return ports;
}

/**
 * Asserts only the fields the row names; a field it does not name is not part of the contract of that
 * row. A notice is matched by the candidate it names and its code: its `detail` is prose for the
 * operator, and a portable vector must not depend on wording.
 */
function assertExpected(actual, wanted, id) {
  for (const [field, want] of Object.entries(wanted)) {
    if (field === 'eliminated' || field === 'notices') {
      const reported = (actual[field] ?? []).map(({ candidateId, code }) => ({ candidateId, code }));

      expect({ [field]: reported }).toEqual({ [field]: want });
      continue;
    }

    expect({ [field]: actual[field] }).toEqual({ [field]: want });
  }
}

for (const [file, count] of FILES) {
  const rows = require(`${VECTOR_DIRECTORY}/${file}`);

  test(`${file} holds the ${count} rows the specification counts`, () => {
    expect(rows).toHaveLength(count);
  });

  test(`${file} states an id, a contract, a pinned anchor and an expectation on every row`, () => {
    for (const row of rows) {
      expect(typeof row.id).toBe('string');
      expect(row.rule).toMatch(/^C\d+$/);
      expect(row.anchor).toMatch(/^PP(S|REF):\d+(?:-\d+)?$/);
      expect(typeof row.note).toBe('string');
      expect(row.expect).toBeDefined();
    }

    expect(new Set(rows.map((row) => row.id)).size).toBe(rows.length);
  });

  for (const row of rows) {
    test(`${row.id}: ${row.note}`, () => {
      Object.freeze(row.input.request ?? null);

      if (row.expect.throws) {
        expect(refusalCodeOf(row)).toBe(row.expect.throws);
        return;
      }

      if (row.input.call) {
        expect({ result: PURE[row.input.call](row.input.args) }).toEqual(row.expect);
        return;
      }

      const result = api.resolvePrice(row.input.request, portsOf(row.input));

      expect(result.kind).toBe(row.expect.kind);
      assertExpected(result, row.expect, row.id);
    });
  }
}

test('every vector row maps to a contract the specification states', () => {
  const stated = new Set();
  const spec = require('node:fs').readFileSync(
    require('node:path').join(__dirname, VECTOR_DIRECTORY, '..', 'README.md'),
    'utf8',
  );

  for (const match of spec.matchAll(/^(\d+)\. \*\*/gm)) {
    stated.add(`C${match[1]}`);
  }

  for (const [file] of FILES) {
    for (const row of require(`${VECTOR_DIRECTORY}/${file}`)) {
      expect(stated.has(row.rule)).toBe(true);
    }
  }
});
