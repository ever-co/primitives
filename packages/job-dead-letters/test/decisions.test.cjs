// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { planDeadLetterDecision: plan } = require('../dist/index.cjs');
const rows = require('../../../spec/job-dead-letters/vectors/decisions.json');
const snapshot = { status: 'NEW', hasPayload: true };
const replay = { kind: 'replay', atMs: 42 };
const discard = { kind: 'discard', atMs: 42, reason: 'Done', maxReasonUnits: 255 };
const invalid = code => expect.objectContaining({ code: 'JOB_DEAD_LETTER_' + code + '_INVALID' });

test.each(rows)('$name', ({ snapshot, decision, expected, code }) => {
  const before = structuredClone({ snapshot, decision });
  const result = () => plan(snapshot, decision);
  if (code) expect(result).toThrow(expect.objectContaining({ code }));
  else expect(result()).toStrictEqual(expected);
  expect({ snapshot, decision }).toStrictEqual(before);
});

test('both builds interpret the same decisions', async () => {
  const esm = await import('../dist/index.js');
  for (const { snapshot, decision, expected, code } of rows) {
    const run = () => esm.planDeadLetterDecision(snapshot, decision);
    if (code) expect(run).toThrow(expect.objectContaining({ code }));
    else expect(run()).toStrictEqual(expected);
  }
});

test('only the caller holds the failed identity, metadata and payload', () => {
  const row = { ...snapshot, jobId: 'original', metadata: { trace: 8 }, payload: { count: 10 } };
  const action = { ...replay, jobId: 'other', replayedJobId: 'new', metadata: { trace: 19 } };
  const result = plan(row, action);
  row.hasPayload = false;
  action.replayedJobId = 'changed';
  expect(result).toStrictEqual({
    expected: { status: 'NEW', hasPayload: true },
    changes: { status: 'REPLAYED', replayedAtMs: 42 },
    metadataPatch: { replayedJobId: 'new' },
  });
});

test('identifiers pass through intact regardless of the reason limit', () => {
  const actorId = 'operator-'.repeat(48) + '🍊';
  const replayedJobId = 'job-'.repeat(72);
  expect(plan(snapshot, { ...discard, actorId, maxReasonUnits: 1 }).metadataPatch)
    .toStrictEqual({ discardedByUserId: actorId });
  expect(plan(snapshot, { ...replay, replayedJobId }).metadataPatch).toStrictEqual({ replayedJobId });
});

test('rejects invalid text even when the broken half would have been dropped', () => {
  for (const text of ['\ud800', '\udfff', 'abc\udc00', 'ab\ud800cd']) {
    expect(() => plan(snapshot, { ...discard, reason: text, maxReasonUnits: 1 })).toThrow(invalid('TEXT'));
    expect(() => plan(snapshot, { ...replay, actorId: text })).toThrow(invalid('TEXT'));
    expect(() => plan(snapshot, { ...replay, replayedJobId: text })).toThrow(invalid('TEXT'));
  }
});

test('keeps only complete characters at every boundary of mixed text', () => {
  const text = 'a🟠b🍊c'.repeat(40);
  for (let limit = 1; limit <= text.length; limit++) {
    const run = () => plan(snapshot, { ...discard, reason: text, maxReasonUnits: limit });
    const prefix = text.slice(0, limit);
    if (prefix.isWellFormed()) expect(run().changes.discardedReason).toBe(prefix);
    else expect(run).toThrow(invalid('TEXT'));
  }
});

test('requires a record, a valid decision and finite whole times', () => {
  for (const value of [null, undefined, [], 0, 'NEW', {}, { status: 'NEW', hasPayload: null }]) {
    expect(() => plan(value, replay)).toThrow(invalid('STATE'));
    expect(() => plan(snapshot, value)).toThrow(invalid('STATE'));
  }
  for (const value of [NaN, Infinity, -Infinity, '10', null, undefined]) {
    expect(() => plan(snapshot, { ...replay, atMs: value })).toThrow(invalid('TIME'));
    expect(() => plan(snapshot, { ...discard, maxReasonUnits: value })).toThrow(invalid('TEXT'));
  }
  for (const value of [true, null, [], {}, 23]) {
    expect(() => plan(snapshot, { ...discard, reason: value })).toThrow(invalid('TEXT'));
    expect(() => plan(snapshot, { ...replay, actorId: value })).toThrow(invalid('TEXT'));
  }
});

test('one claim on a new row invalidates every competing decision', () => {
  for (const first of [discard, replay]) {
    const row = { ...snapshot };
    const accepted = plan(row, first);
    const stale = [discard, replay].map(d => plan(row, d));
    Object.assign(row, accepted.changes);
    for (const candidate of stale) expect(candidate.expected.status).not.toBe(row.status);
    for (const d of [replay, discard]) expect(() => plan(row, d)).toThrow(invalid('STATE'));
  }
});
