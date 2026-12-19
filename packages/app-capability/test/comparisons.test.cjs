// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { describeIssue } = require('@ever-co/app-spec');
const { compareWithTarget, readCapabilityReport } = require('../dist/index.cjs');
const { reports, rows, sentences } = require('../../../spec/app-capability/vectors/comparisons.json');
const { valid, invalid } = require('../../../spec/app-capability/vectors/reports.json');

test.each(rows)('$note', ({ document, report, environment, settled, others = [], result }) => {
  const before = structuredClone(document);
  const options = { ...(environment && { environment }), ...(settled && { settled }), others: others.map(name => reports[name]) };
  expect(compareWithTarget(document, reports[report], options)).toEqual(result);
  expect(document).toEqual(before);
});

test('what can be read is a report', () => {
  for (const report of [...valid, ...Object.values(reports)]) expect(readCapabilityReport(report)).toBe(report);
  for (const report of invalid) expect([report, readCapabilityReport(report)]).toEqual([report, undefined]);
});

test('what a comparison says can be settled', () => {
  const { document, report } = rows.find(row => row.result.needs.length > 1);
  const { needs } = compareWithTarget(document, reports[report]);
  expect(compareWithTarget(document, reports[report], { settled: needs }).needs).toEqual(needs);
});

test.each(sentences)('$text', ({ issue, text }) => {
  const { code, params } = issue;
  expect(rows.flatMap(row => row.result.issues)).toContainEqual(expect.objectContaining({ code, params }));
  expect(describeIssue(issue)).toBe(text);
});
