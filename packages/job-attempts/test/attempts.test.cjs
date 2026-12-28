// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { planJobAttemptEnd } = require('../dist/index.cjs');
const rows = require('../../../spec/job-attempts/vectors/attempts.json');

test.each(rows)('$name', ({ attempt, request, expected, code }) => {
  const before = structuredClone({ attempt, request });
  const plan = () => planJobAttemptEnd(attempt, request);
  if (code) expect(plan).toThrow(expect.objectContaining({ code }));
  else expect(plan()).toStrictEqual(expected);
  expect({ attempt, request }).toStrictEqual(before);
});

const open = { status: 'RUNNING', attemptCount: 2, startedAtMs: 100 };
const finish = { kind: 'finish', status: 'SUCCEEDED', finishedAtMs: 300 };
const reclaim = { kind: 'reclaim', observedAtMs: 300, windowMs: 199 };
const invalidState = expect.objectContaining({ code: 'JOB_EXECUTION_STATE_INVALID' });
const invalidTime = expect.objectContaining({ code: 'JOB_EXECUTION_TIME_INVALID' });

test('plans keep only the original comparison fields even after caller mutation', () => {
  const snapshot = { ...open, extra: true };
  const request = { ...finish, attemptCount: 3 };
  const plan = planJobAttemptEnd(snapshot, request);
  snapshot.attemptCount = 3;
  request.status = 'FAILED';
  expect(plan.expected).toStrictEqual(open);
  expect(plan.changes).toStrictEqual({ status: 'SUCCEEDED', finishedAtMs: 300, durationMs: 200, attemptCount: 3 });
});

test('rejects unknown requests and malformed snapshots', () => {
  for (const bad of [null, [], 0, 'RUNNING', {}, { ...open, status: 'DONE' }]) {
    expect(() => planJobAttemptEnd(bad, finish)).toThrow(invalidState);
  }
  for (const bad of [null, [], 0, 'finish', {}, { ...finish, kind: 'complete' }]) {
    expect(() => planJobAttemptEnd(open, bad)).toThrow(invalidState);
  }
});

test('no terminal outcome can be reclaimed or closed a second time', () => {
  for (const status of ['SUCCEEDED', 'FAILED', 'CANCELLED', 'SKIPPED_OVERLAP', 'SKIPPED_PAUSED']) {
    for (const request of [reclaim, finish]) {
      expect(() => planJobAttemptEnd({ ...open, status }, request)).toThrow(invalidState);
    }
  }
});

test('checks integer inputs without coercing strings or accepting unsafe counts', () => {
  for (const value of [NaN, Infinity, '2', 1.5, Number.MAX_SAFE_INTEGER + 1]) {
    expect(() => planJobAttemptEnd({ ...open, attemptCount: value }, finish)).toThrow(invalidState);
    expect(() => planJobAttemptEnd(open, { ...finish, attemptCount: value })).toThrow(invalidState);
    expect(() => planJobAttemptEnd({ ...open, startedAtMs: value }, finish)).toThrow(invalidTime);
    expect(() => planJobAttemptEnd(open, { ...reclaim, observedAtMs: value })).toThrow(invalidTime);
    expect(() => planJobAttemptEnd(open, { ...reclaim, windowMs: value })).toThrow(invalidTime);
    expect(() => planJobAttemptEnd(open, { ...finish, finishedAtMs: value })).toThrow(invalidTime);
  }
  expect(() => planJobAttemptEnd(open, { ...finish, durationMs: 2 ** 53 })).toThrow(invalidTime);
});

test('computes or floors the given duration and normalizes negative zero', () => {
  for (const durationMs of [NaN, Infinity, -Infinity, -1, null, '10']) {
    expect(planJobAttemptEnd(open, { ...finish, durationMs }).changes.durationMs).toBe(200);
  }
  for (const durationMs of [0.999, -0]) {
    expect(planJobAttemptEnd(open, { ...finish, durationMs }).changes.durationMs).toBe(0);
  }
});

test('only an elapsed duration that is needed must fit in the safe range', () => {
  const snapshot = { ...open, startedAtMs: -Number.MAX_SAFE_INTEGER };
  expect(() => planJobAttemptEnd(snapshot, reclaim)).toThrow(invalidTime);
  expect(planJobAttemptEnd(snapshot, { ...finish, durationMs: 4 }).changes.durationMs).toBe(4);
});
