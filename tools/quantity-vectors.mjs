// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

// The arithmetic families of spec/quantity/vectors/examples.json.
//
// Every row is an input the contract names - 0, 1, -1, MAX_UNITS, MAX_UNITS - 1,
// MAX_UNITS + 1, -MAX_UNITS, -MAX_UNITS - 1, a sum that would leave the range, an
// empty list, an n-ary subtract, a product that would leave the range, a ratio that
// does not divide, a ratio of zero, a divisor of zero, and a number of lots above
// the count being split - plus the answer the sentences in spec/quantity/README.md
// give for it. The oracle below is written from those
// sentences with BigInt; it is a third implementation, so a twin that disagrees
// with a row fails instead of a row being written to match a twin. The published
// families (note, decimal, reverse, actions, stock, plans) are carried through
// unchanged and the round trip is asserted.
//
//   node tools/quantity-vectors.mjs            regenerate the file
//   node tools/quantity-vectors.mjs --check    exit 1 when the file drifts

import { readFileSync, writeFileSync } from 'node:fs';

const FILE = new URL('../spec/quantity/vectors/examples.json', import.meta.url);
const MAX_UNITS = 9007199254740991; // 2^53 - 1, Number.MAX_SAFE_INTEGER
const MIN_UNITS = -MAX_UNITS;
const PAST = MAX_UNITS + 1;
const BELOW = MIN_UNITS - 1;
const MAX_BIG = BigInt(MAX_UNITS);
const MIN_BIG = BigInt(MIN_UNITS);

class Refused extends Error {
  constructor(code) {
    super(code);
    this.code = code;
  }
}

/** A unit count the contract can carry, or a refusal. */
function count(value) {
  if (!Number.isInteger(value) || BigInt(value) > MAX_BIG || BigInt(value) < MIN_BIG) {
    throw new Refused('INVALID_QUANTITY');
  }
  return BigInt(value);
}

/** A total the contract can publish, or a refusal. A fold is measured here at
every step, so an intermediate never leaves the range the result lives in. */
function checked(total) {
  if (total > MAX_BIG || total < MIN_BIG) throw new Refused('INVALID_QUANTITY');
  return total;
}

const addAnswer = (left, right) => Number(checked(count(left) + count(right)));
const subtractAnswer = (from, take) => {
  let rest = count(from);
  for (const subtrahend of take) rest = checked(rest - count(subtrahend));
  return Number(rest);
};
const sumAnswer = (values) => {
  let total = 0n;
  for (const value of values) total = checked(total + count(value));
  return Number(total);
};
const compareAnswer = (left, right) => {
  const first = count(left);
  const second = count(right);
  return first === second ? 0 : first < second ? -1 : 1;
};
const negateAnswer = (value) => Number(checked(-count(value)));

/** A number of lots, or a ratio denominator, an operation can use: a count above zero. */
function divisor(value) {
  const parts = count(value);
  if (parts <= 0n) throw new Refused('INVALID_QUANTITY');
  return parts;
}

/** Floor division on integers, the direction a share needs: -7 shared by 2 is -4. */
function floorDiv(value, by) {
  const quotient = value / by;
  const remainder = value % by;
  return remainder !== 0n && (remainder < 0n) !== (by < 0n) ? quotient - 1n : quotient;
}

const ratioAnswer = (value, numerator, denominator) => {
  const product = count(value) * count(numerator);
  const by = divisor(denominator);
  if (product % by !== 0n) throw new Refused('INVALID_QUANTITY');
  return Number(checked(product / by));
};

const divideAnswer = (total, parts) => {
  const amount = count(total);
  const lots = divisor(parts);
  const each = floorDiv(amount, lots);
  const rest = amount - each * lots;
  const answer = [];
  for (let index = 0n; index < lots; index += 1n) {
    answer.push(Number(checked(each + (index < rest ? 1n : 0n))));
  }
  return answer;
};

const allocateAnswer = (total, weights) => {
  if (weights.length === 0) throw new Refused('INVALID_QUANTITY');
  const amount = count(total);
  const weightTotal = weights.reduce((carry, weight) => {
    const value = count(weight);
    if (value < 0n) throw new Refused('INVALID_QUANTITY');
    return checked(carry + value);
  }, 0n);
  if (weightTotal === 0n) throw new Refused('INVALID_QUANTITY');
  const shares = weights.map((weight) => {
    const value = count(weight);
    const scaled = amount * value;
    const floor = floorDiv(scaled, weightTotal);
    return { weight: value, floor, remainder: scaled - floor * weightTotal };
  });
  const leftover = Number(amount - shares.reduce((carry, share) => carry + share.floor, 0n));
  const ranked = shares
    .map((share, index) => ({ share, index }))
    .sort((left, right) => {
      if (left.share.remainder !== right.share.remainder) {
        return left.share.remainder < right.share.remainder ? 1 : -1;
      }
      if (left.share.weight !== right.share.weight) {
        return left.share.weight < right.share.weight ? 1 : -1;
      }
      return left.index - right.index;
    });
  const leading = new Set(ranked.slice(0, leftover).map(({ index }) => index));
  return shares.map((share, index) => Number(checked(share.floor + (leading.has(index) ? 1n : 0n))));
};

/** Run one row through the oracle, reporting a refusal as its code. */
function answer(run) {
  try {
    return run();
  } catch (error) {
    if (error instanceof Refused) return error.code;
    throw error;
  }
}

const FAMILIES = {
  add: [
    ['AD01', 0, 0],
    ['AD02', 1, 1],
    ['AD03', 150, 225],
    ['AD04', MAX_UNITS - 1, 1],
    ['AD05', MAX_UNITS, 1],
    ['AD06', MAX_UNITS, MAX_UNITS],
    ['AD07', MIN_UNITS, -1],
    ['AD08', MIN_UNITS, 1],
    ['AD09', -1, 1],
    ['AD10', MIN_UNITS, MAX_UNITS],
    ['AD11', MAX_UNITS, MIN_UNITS],
    ['AD12', PAST, 0],
    ['AD13', 0, PAST],
    ['AD14', BELOW, 0],
    ['AD15', -(MAX_UNITS - 1), -1],
    ['AD16', -(MAX_UNITS - 1), -2],
    ['AD17', 999999999999999, 1],
    ['AD18', -5, 3]
  ].map(([id, left, right]) => ({ id, left, right, expected: answer(() => addAnswer(left, right)) })),

  subtract: [
    ['SB01', 10, []],
    ['SB02', 10, [1, 2, 3]],
    ['SB03', 10, [10]],
    ['SB04', 0, [5]],
    ['SB05', 0, [MAX_UNITS]],
    ['SB06', 0, [PAST]],
    ['SB07', MAX_UNITS, [1]],
    ['SB08', MAX_UNITS, [-1]],
    ['SB09', MIN_UNITS, [1]],
    ['SB10', MIN_UNITS, [-1]],
    ['SB11', 225, [150]],
    ['SB12', 150, [225]],
    ['SB13', 1000, [400, 300, 300]],
    ['SB14', 1000, [400, 300, 301]],
    ['SB15', MAX_UNITS, [MAX_UNITS, MAX_UNITS]],
    ['SB16', 0, [1, MAX_UNITS]],
    ['SB17', 0, [MAX_UNITS, -1]],
    ['SB18', MAX_UNITS - 1, [-1, -1]],
    ['SB19', 5, [MIN_UNITS]]
  ].map(([id, from, take]) => ({ id, from, take, expected: answer(() => subtractAnswer(from, take)) })),

  sum: [
    ['SM01', []],
    ['SM02', [7]],
    ['SM03', [1, 2, 3]],
    ['SM04', [0, 0, 0]],
    ['SM05', [MAX_UNITS]],
    ['SM06', [MAX_UNITS, 0]],
    ['SM07', [MAX_UNITS, 1]],
    ['SM08', [MAX_UNITS, 1, -1]],
    ['SM09', [MAX_UNITS, -1, 1]],
    ['SM10', [MIN_UNITS, -1]],
    ['SM11', [MIN_UNITS, MAX_UNITS]],
    ['SM12', Array.from({ length: 8 }, () => 1125899906842623)],
    ['SM13', Array.from({ length: 8 }, () => 1125899906842624)],
    ['SM14', [PAST]],
    ['SM15', [BELOW]],
    ['SM16', [-1, -1, -1]],
    ['SM17', [MAX_UNITS, MIN_UNITS]],
    ['SM18', [-5, 3, 2]]
  ].map(([id, values]) => ({ id, values, expected: answer(() => sumAnswer(values)) })),

  compare: [
    ['CP01', 0, 0],
    ['CP02', 0, 1],
    ['CP03', 1, 0],
    ['CP04', MAX_UNITS, MAX_UNITS],
    ['CP05', MAX_UNITS, MAX_UNITS - 1],
    ['CP06', MAX_UNITS - 1, MAX_UNITS],
    ['CP07', 0, -1],
    ['CP08', -1, 0],
    ['CP09', MIN_UNITS, MIN_UNITS],
    ['CP10', MIN_UNITS, MAX_UNITS],
    ['CP11', MAX_UNITS, MIN_UNITS],
    ['CP12', PAST, 0],
    ['CP13', 0, PAST],
    ['CP14', BELOW, 0],
    ['CP15', 150, 150],
    ['CP16', 149, 150]
  ].map(([id, left, right]) => ({ id, left, right, expected: answer(() => compareAnswer(left, right)) })),

  multiplyRatio: [
    ['MR01', 0, 1, 1],
    ['MR02', 1, 1, 1],
    ['MR03', 150, 3, 2],
    ['MR04', 225, 2, 3],
    ['MR05', 1, 1, 2],
    ['MR06', -1, 1, 2],
    ['MR07', MAX_UNITS, 1, 1],
    ['MR08', MAX_UNITS, 2, 1],
    ['MR09', MAX_UNITS, 2, 2],
    ['MR10', MAX_UNITS, MAX_UNITS, MAX_UNITS],
    ['MR11', MAX_UNITS, 1, MAX_UNITS],
    ['MR12', MAX_UNITS, MAX_UNITS, 1],
    ['MR13', MIN_UNITS, 1, 1],
    ['MR14', MIN_UNITS, -1, 1],
    ['MR15', MIN_UNITS, 2, 2],
    ['MR16', PAST, 1, 1],
    ['MR17', BELOW, 1, 1],
    ['MR18', 0, 5, 0],
    ['MR19', 10, 5, -2],
    ['MR20', 0, 0, 1],
    ['MR21', 10, 0, 3],
    ['MR22', 4503599627370496, 1, 2],
    ['MR23', 4503599627370495, 1, 2],
    ['MR24', 1, MAX_UNITS, MAX_UNITS],
    ['MR25', 100, 3, 4],
    ['MR26', PAST, PAST, 1],
    ['MR27', MAX_UNITS, 1, PAST]
  ].map(([id, value, numerator, denominator]) => ({
    id,
    value,
    numerator,
    denominator,
    expected: answer(() => ratioAnswer(value, numerator, denominator))
  })),

  divideUnits: [
    ['DU01', 0, 1],
    ['DU02', 1, 1],
    ['DU03', 10, 3],
    ['DU04', 10, 2],
    ['DU05', 10, 4],
    ['DU06', 3, 5],
    ['DU07', MAX_UNITS, 1],
    ['DU08', MAX_UNITS, 2],
    ['DU09', MAX_UNITS, 3],
    ['DU10', MIN_UNITS, 1],
    ['DU11', MIN_UNITS, 3],
    ['DU12', -7, 3],
    ['DU13', 1, 3],
    ['DU14', 5, 5],
    ['DU15', 7, 0],
    ['DU16', 0, 0],
    ['DU17', PAST, 1],
    ['DU18', 10, PAST],
    ['DU19', 10, MIN_UNITS],
    ['DU20', 0, 4]
  ].map(([id, total, parts]) => ({ id, total, parts, expected: answer(() => divideAnswer(total, parts)) })),

  allocate: [
    ['AL01', 100, [1, 1, 1, 1]],
    ['AL02', 10, [1, 1, 1]],
    ['AL03', 10, [3, 1]],
    ['AL04', 7, [1, 1, 1, 1, 1, 1, 1, 1, 1]],
    ['AL05', 0, [1, 2, 3]],
    ['AL06', MAX_UNITS, [1, 1]],
    ['AL07', MAX_UNITS, [1, 0]],
    ['AL08', 5, []],
    ['AL09', 5, [0, 0]],
    ['AL10', PAST, [1]],
    ['AL11', 5, [PAST]],
    ['AL12', 5, [-1]],
    ['AL13', 5, [MAX_UNITS, MAX_UNITS]],
    ['AL14', -7, [1, 1]],
    ['AL15', 100, [70, 30]],
    ['AL16', 99, [1, 1, 1]],
    ['AL17', 1, [1, 1]],
    ['AL18', 12, [2, 3, 4]],
    ['AL19', MIN_UNITS, [1, 1]],
    ['AL20', 100, [0, 1, 0]],
    ['AL21', MAX_UNITS, [MAX_UNITS]],
    ['AL22', 10, [1, 3]],
    ['AL23', 5, [2, 2, 1]]
  ].map(([id, total, weights]) => ({ id, total, weights, expected: answer(() => allocateAnswer(total, weights)) })),

  negate: [
    ['NG01', 0],
    ['NG02', 1],
    ['NG03', -1],
    ['NG04', MAX_UNITS],
    ['NG05', MIN_UNITS],
    ['NG06', MAX_UNITS - 1],
    ['NG07', PAST],
    ['NG08', BELOW],
    ['NG09', 150],
    ['NG10', 999999999999999]
  ].map(([id, value]) => ({ id, value, expected: answer(() => negateAnswer(value)) }))
};

const PUBLISHED = ['note', 'decimal', 'reverse', 'actions', 'stock', 'plans'];

function render(families) {
  const blocks = Object.entries(families).map(([key, value]) =>
    typeof value === 'string'
      ? `  ${JSON.stringify(key)}: ${JSON.stringify(value)}`
      : `  ${JSON.stringify(key)}: [\n${value.map((row) => `    ${JSON.stringify(row)}`).join(',\n')}\n  ]`
  );
  return `{\n${blocks.join(',\n')}\n}\n`;
}

const originalText = readFileSync(FILE, 'utf8');
const original = JSON.parse(originalText);
const generated = { note: original.note };
for (const family of PUBLISHED.slice(1)) generated[family] = original[family];
for (const [family, rows] of Object.entries(FAMILIES)) generated[family] = rows;

// The published families must survive the round trip row for row.
const written = render(generated);
const roundTrip = JSON.parse(written);
for (const family of PUBLISHED) {
  if (JSON.stringify(roundTrip[family]) !== JSON.stringify(original[family])) {
    console.error(`DRIFT in the published family ${family}: the generator changed a row it must carry unchanged`);
    process.exit(1);
  }
}

const counts = Object.fromEntries(
  Object.entries(roundTrip).map(([key, value]) => [key, typeof value === 'string' ? 1 : value.length])
);
const rows = Object.entries(roundTrip)
  .filter(([key, value]) => typeof value !== 'string')
  .reduce((carry, [, value]) => carry + value.length, 0);
const summary = Object.entries(counts).map(([key, count]) => `${key}=${count}`).join(' ');

if (process.argv.includes('--check')) {
  if (written === originalText) {
    console.log(`vectors match the generator: ${summary} rows=${rows}`);
  } else {
    console.error(`DRIFT: ${summary} rows=${rows} but ${FILE.pathname} was generated differently`);
    process.exit(1);
  }
} else {
  writeFileSync(FILE, written);
  console.log(`wrote ${FILE.pathname}: ${summary} rows=${rows}`);
}
