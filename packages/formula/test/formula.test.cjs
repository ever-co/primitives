// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const api = require('../dist/index.cjs');
const examples = require('../../../spec/formula/vectors/examples.json');
const { schema, values, today } = examples;

function run(api, source, input) {
  const { schema, values, today } = input;
  const compiled = api.compileFormula(source, { schema });
  const errors = outcome => outcome.errors.map(({code,position:{start,end},path}) =>
    path === undefined ? [code,start,end] : [code,start,end,path]);
  if (!compiled.ok) return { compile: errors(compiled) };
  const { ast, type, references } = compiled.value;
  const result = api.evaluateFormula(ast, values, { schema, today });
  return { kind: type.kind, references, ...(result.ok
    ? { value: api.formulaValueToPlain(result.value) }
    : { evaluate: errors(result) }) };
}
function syntax(api, source) {
  const normalize = outcome => outcome.ok ? outcome.value
    : { code: outcome.errors[0].code, position: outcome.errors[0].position };
  return [normalize(api.tokenizeFormula(source)), normalize(api.parseFormula(source))];
}
function digest(values) {
  const ordered = (_key, value) => (value && typeof value === 'object' && !Array.isArray(value))
    ? Object.fromEntries(Object.keys(value).sort().map(key => [key, value[key]])) : value;
  return require('node:crypto').createHash('sha256').update(JSON.stringify(values, ordered)).digest('hex');
}

test('typed outcomes, references and error positions agree with the shared cases', () => {
  expect(examples.cases).toHaveLength(399);
  for (const { source, expected } of examples.cases) {
    expect({ source, expected: run(api, source, examples) }).toEqual({ source, expected });
  }
});

test('the token stream and syntax tree preserve UTF-16 offsets, grouping and precedence', () => {
  const values = examples.cases.map(({ source }) => syntax(api, source));
  expect(digest(values)).toBe(examples.syntaxSha256);
});

function evaluate(source, options = {}) {
  const parsed = api.parseFormula(source);
  if (!parsed.ok) throw new Error(source);
  return api.evaluateFormula(parsed.value, values, { schema, ...options });
}

test('the date is supplied by the caller only when the selected branch needs it', () => {
  expect(evaluate('today()').errors[0].code).toBe('INVALID_ARGUMENT');
  expect(evaluate('1', { today: '2023-02-29' }).errors[0].code).toBe('INVALID_ARGUMENT');
  expect(evaluate('if(false, today(), due)').value).toEqual(evaluate('today()', { today }).value);
});

test('all fixed arities are enforced even when evaluating a parsed tree directly', () => {
  for (const [name, definition] of api.createFormulaFunctions()) {
    const { minArguments, maxArguments } = definition;
    const counts = [minArguments - 1, maxArguments + 1].filter(n => n >= 0 && Number.isFinite(n));
    for (const n of counts) {
      const source = name + '(' + Array(n).fill('1').join(',') + ')';
      expect(api.compileFormula(source, { schema }).errors[0].code).toBe('ARGUMENT_COUNT');
      expect(evaluate(source).errors[0].code).toBe('ARGUMENT_COUNT');
    }
  }
});

test('external token lists need exactly one final sentinel', () => {
  const tokens = api.tokenizeFormula('1').value;
  for (const input of [[], tokens.slice(0, -1), tokens.concat(tokens)]) {
    expect(api.parseFormulaTokens(input).errors[0].code).toBe('UNEXPECTED_TOKEN');
  }
});

test('a shared budget stops later evaluations and rejects invalid counters', () => {
  const budget = api.createFormulaStepBudget(1);
  expect(evaluate('1', { budget }).ok).toBe(true);
  expect(evaluate('2', { budget }).errors[0].code).toBe('STEP_BUDGET_EXCEEDED');
  for (const limit of [NaN, -1, Infinity, 0.5]) {
    expect(evaluate('1', { budget: api.createFormulaStepBudget(limit) }).errors[0].code).toBe('INVALID_ARGUMENT');
  }
});

test('host functions can extend a catalogue without changing the built-ins', () => {
  const extra = {
    name: 'approved', minArguments: 0, maxArguments: 0,
    resultType: () => api.FormulaTypes.boolean, evaluate: () => api.booleanValue(true),
  };
  const functions = api.createFormulaFunctions([extra]);
  expect(api.compileFormula('approved()', { schema, functions }).ok).toBe(true);
  expect(evaluate('APPROVED()', { functions }).value).toEqual(api.booleanValue(true));
  expect(api.compileFormula('approved()', { schema }).errors[0].code).toBe('UNKNOWN_FUNCTION');
  expect(() => api.createFormulaFunctions([{ ...extra, name: 'if' }])).toThrow();
  functions.set('round', extra);
  expect(api.formulaValueToPlain(evaluate('round(2.5)', { functions }).value)).toBe('3');
  const failing = api.createFormulaFunctions([{ ...extra, evaluate() { throw new Error('host'); } }]);
  expect(evaluate('approved()', { functions: failing }).errors[0].code).toBe('FUNCTION_FAILED');
});

test('forms keep UTC timestamps distinct from the original text at the same path', () => {
  const rows = [
    { attribute: 'at', operator: 'EQ', valueType: 'DATE', value: '2026-01-15T10:00:00+01:00' },
    { attribute: 'at', operator: 'EQ', valueType: 'STRING', value: '2026-01-15T09:00:00' },
  ];
  expect(api.conditionSetMatches(rows, { at: '2026-01-15T09:00:00' })).toBe(true);
  expect(api.conditionSetMatches(rows, { at: '2026-01-15T09:00:00Z' })).toBe(false);
  expect(api.conditionSetMatches([rows[0]], { at: '2026-02-30' })).toBe(false);
});

test('pattern notifications are isolated by listener and refusals fail closed', () => {
  const notices = [[], []];
  const row = { attribute: 'v', operator: 'MATCHES', value: '(x+)+', isNegated: true };
  for (const bucket of notices) {
    const onRefusedPattern = (pattern, verdict) => bucket.push([pattern, verdict.safe]);
    for (let i = 0; i < 2; i++) expect(api.conditionSetMatches([row], { v: 'x' }, { onRefusedPattern })).toBe(false);
    expect(bucket).toEqual([['(x+)+',false]]);
  }
});

test('length and nesting limits return positioned failures', () => {
  expect(api.parseFormula(' '.repeat(2001)).errors[0].code).toBe('FORMULA_TOO_LONG');
  expect(api.parseFormula('('.repeat(33) + '1' + ')'.repeat(33)).errors[0].code).toBe('FORMULA_TOO_DEEP');
});

function sources(matrix) {
  const sources = [];
  for (const a of matrix.operands) {
    for (const fn of matrix.single) sources.push(fn + '(' + a + ')');
    for (const b of matrix.operands) {
      for (const op of matrix.operators) sources.push(a + ' ' + op + ' ' + b);
      for (const fn of matrix.pair) sources.push(fn + '(' + a + ', ' + b + ')');
      sources.push('if(done, ' + a + ', ' + b + ')');
      sources.push('if(unknown, ' + a + ', ' + b + ')');
    }
  }
  return sources;
}

test('replay the ordered operator and argument matrix', () => {
  const matrix = require('../../../spec/formula/vectors/matrix.json');
  const results = sources(matrix).map(source => run(api, source, examples));
  expect(results.length).toBe(matrix.total);
  expect(digest(results)).toBe(matrix.sha256);
});
