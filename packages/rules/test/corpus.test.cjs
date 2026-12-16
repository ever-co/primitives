// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { createHash } = require('node:crypto');
const api = require('../dist/index.cjs');
const corpus = require('../../../spec/rules/vectors/corpus.json');
const operators = require('../../../spec/rules/vectors/operators.json');

function decisions(api, corpus, operators) {
  const values = [];
  for (const [valueType, names] of operators) {
    const pool = corpus.operands[valueType];
    for (const operator of names) {
      const operands = operator === 'MATCHES' ? corpus.patterns : operator === 'IS_NULL' ? [null] : pool;
      for (const [i, atom] of operands.entries()) {
        const value = ['IN','NOT_IN','BETWEEN'].includes(operator) ? [atom,pool[(i+1)%pool.length]] : atom;
        const rule = { operator,valueType,value,attribute:'v' };
        for (const v of corpus.subjects) {
          const trace = { unresolvedAttributes: [], coercionFailures: [] };
          const result = api.matchesRule(rule,{v},trace);
          values.push(result ? 'M' : trace.coercionFailures.length ? 'C' : trace.unresolvedAttributes.length ? 'U' : 'F');
        }
      }
    }
  }
  return values.join('');
}

test('replay the ordered cross-runtime comparison corpus', () => {
  const tape = decisions(api, corpus, operators);
  expect(tape.length).toBe(corpus.count);
  expect(createHash('sha256').update(tape).digest('hex')).toBe(corpus.sha256);
});
