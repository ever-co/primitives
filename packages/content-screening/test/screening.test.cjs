// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const {
  CATEGORIES,
  JUDGEMENT_INSTRUCTIONS,
  decide,
  judgementSchema,
  readJudgement,
  readLabels,
  readLikelihoods,
  readModeration,
  readMotion,
} = require('../dist/index.cjs');

const vectors = join(__dirname, '../../../spec/content-screening/vectors');
const text = (name) => readFileSync(join(vectors, name), 'utf8').replaceAll('\r', '');
const decisions = JSON.parse(text('decisions.json'));
const answers = JSON.parse(text('answers.json'));
const pictures = JSON.parse(text('motion.json'));

const READERS = {
  moderation: ({ modality, answer }) => readModeration('checker', modality, answer),
  likelihoods: ({ map, answer }) => readLikelihoods('checker', map, answer),
  labels: ({ map, answer }) => readLabels('checker', map, answer),
  judgement: ({ answer }) => readJudgement('checker', answer),
};

test.each(decisions)('decides: $name', ({ policy, readings, expected, code }) => {
  if (code) {
    expect(() => decide(policy, readings)).toThrow(expect.objectContaining({ code }));
  } else {
    expect(decide(policy, readings)).toEqual(expected);
  }
});

test.each(answers)('reads $kind: $name', ({ kind, expected, code, ...input }) => {
  const read = () => READERS[kind](input);
  if (code) {
    expect(read).toThrow(expect.objectContaining({ code }));
  } else {
    expect(read()).toEqual({ checker: 'checker', scores: expected });
  }
});

test.each(pictures)('$name is $motion', ({ base64, motion }) => {
  expect(readMotion(Buffer.from(base64, 'base64'))).toBe(motion);
});

test('a model is asked the same in every language', () => {
  expect(judgementSchema()).toEqual(JSON.parse(text('judgement-schema.json')));
  expect(JUDGEMENT_INSTRUCTIONS).toBe(text('instructions.txt').trimEnd());
});

test('each call makes its own schema', () => {
  const changed = judgementSchema();
  changed.required.length = 0;
  expect(judgementSchema().required).toEqual(CATEGORIES);
});

test('an inherited or a computed score is not read', () => {
  const clean = Object.fromEntries(CATEGORIES.map((category) => [category, 'none']));
  const { hate, ...rest } = clean;
  const inherited = Object.assign(Object.create({ hate }), rest);
  const code = 'SCREENING_UNREADABLE_ANSWER';
  expect(() => readJudgement('checker', inherited)).toThrow(expect.objectContaining({ code }));
  const computed = Object.defineProperty({ ...rest }, 'hate', { enumerable: true, get: () => hate });
  expect(() => readJudgement('checker', computed)).toThrow(expect.objectContaining({ code }));
});

test('malformed policies and readings are refused', () => {
  const invalid = expect.objectContaining({ code: 'SCREENING_INVALID_INPUT' });
  const policy = { sexual: { refuse: 600 } };
  for (const input of [null, undefined, 'sexual', [], 0]) {
    expect(() => decide(input, [])).toThrow(invalid);
    expect(() => decide(policy, [input])).toThrow(invalid);
  }
  expect(() => decide(policy, null)).toThrow(invalid);
  expect(() => decide({ sexual: { refuse: NaN } }, [])).toThrow(invalid);
});
