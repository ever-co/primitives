// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const api = require('../dist/index.cjs');
const comparisons = require('../../../spec/rules/vectors/comparisons.json');
const owners = require('../../../spec/rules/vectors/scopes.json');
const operators = require('../../../spec/rules/vectors/operators.json');
const validations = require('../../../spec/rules/vectors/validation.json');
const groups = require('../../../spec/rules/vectors/groups.json');

const base = {
  ownerType: 'PRICE', ownerId: 'row', scope: 'ITEM', attribute: 'v', operator: 'EQ',
  valueType: 'STRING', value: 'YES', isNegated: false, groupIndex: 0, priority: 0
};

test('the matrices cover all owner and value types in declaration order', () => {
  expect(owners.map(([owner]) => owner)).toEqual(Object.values(api.RuleOwnerType));
  expect(operators.map(([type]) => type)).toEqual(Object.values(api.RuleValueType));
  for (const [owner,allowed] of owners) {
    expect(Object.values(api.RuleScope).filter(s => api.isScopeAllowedForOwnerType(owner,s))).toEqual(allowed);
  }
  for (const [type,allowed] of operators) {
    expect(Object.values(api.RuleOperator).filter(op => api.isOperatorAllowedForType(op,type))).toEqual(allowed);
  }
});

test('each comparison preserves the cause of failure under negation', () => {
  expect(comparisons).toHaveLength(324);
  for (const [rule,context,matched,issue] of comparisons) {
    Object.freeze(rule);
    Object.freeze(context);
    for (const isNegated of [true,false]) {
      const trace = { unresolvedAttributes: [], coercionFailures: [] };
      expect(api.matchesRule({...rule,isNegated},context,trace)).toBe(isNegated ? !issue && !matched : matched);
      expect(trace.unresolvedAttributes).toEqual(issue === 'unresolved' ? [rule.attribute] : []);
      expect(trace.coercionFailures).toEqual(issue === 'coercion' ? [rule.attribute] : []);
    }
  }
});

test.each(groups)('$name', ({rules, context, includeInactive, expected}) => {
  rules.forEach(Object.freeze);
  Object.freeze(rules);
  expect(api.evaluateRuleSet(rules, context, {includeInactive})).toEqual(expected);
  expect(api.ruleSetMatches(rules, context, {includeInactive})).toBe(expected.matched);
});

test('report ordered codes for write-time validation', () => {
  expect(validations).toHaveLength(20);
  for (const [rule,codes] of validations) {
    expect(api.validateRuleDefinition(rule).map(x => x.code)).toEqual(codes);
  }
  for (const [extra,code] of [
    [{operator: 'BETWEEN', valueType: 'NUMBER', value: [1e-8,2]}, 'RULE_VALUE_TYPE_MISMATCH'],
    [{ownerType: 'constructor'}, 'RULE_SCOPE_NOT_ALLOWED'],
    [{valueType: 'constructor'}, 'RULE_OPERATOR_NOT_ALLOWED_FOR_TYPE']
  ]) {
    expect(api.validateRuleDefinition({...base,...extra}).map(x => x.code)).toEqual([code]);
  }
});

test('enforce group and row limits independently', () => {
  const make = (count, distinct) => Array.from({length: count}, (_,i) => ({...base,groupIndex: distinct ? i : 0}));
  for (const [limit,distinct] of [[20,true],[50,false]]) {
    expect(api.validateRuleSet(make(limit,distinct))).toEqual([]);
    expect(api.validateRuleSet(make(limit+1,distinct)).map(x => x.code)).toEqual(['RULE_SET_TOO_COMPLEX']);
  }
});

test('walk only own properties and preserve dates, integers and nested lists', () => {
  const inherited = Object.create({code:'YES'});
  expect(api.resolveAttributePath({inherited},'inherited.code')).toEqual({resolved:false});
  expect(api.resolveAttributePath({empty:null},'empty')).toEqual({resolved:true,value:null});
  expect(api.resolveAttributePath({items:[{code:'abc'}]},'items.0.code').value).toBe('abc');
  expect(api.matchesRule({...base,valueType:'DECIMAL',value:'12345678901234.00'}, {v:12345678901234n})).toBe(true);
  expect(api.matchesRule({...base,valueType:'DATE',value:'1970-01-01'}, {v:new Date(0)})).toBe(true);
});

test('reject machine-local timestamps and invalid dates before negation', () => {
  const row = {...base,valueType:'DATE',value:'1970-01-01',isNegated:true};
  for (const v of ['2026-03-01T04:00:00','2026-02-31','03/04/2026',new Date(NaN)]) {
    const trace = { unresolvedAttributes: [], coercionFailures: [] };
    expect(api.matchesRule(row,{v},trace)).toBe(false);
    expect(trace.coercionFailures).toEqual(['v']);
  }
});

test('isolate rejection callbacks and evict cached entries at the configured bound', () => {
  const a = [], b = [];
  const left = api.createRuleEvaluator({onPatternRejection: event => a.push(event)});
  const right = api.createRuleEvaluator({onPatternRejection: event => b.push(event)});
  const rule = {...base,operator:'MATCHES',value:'[',isNegated:true};
  for (const engine of [left,left,right]) expect(engine.matchesRule(rule,{v:'x'})).toBe(false);
  expect(a).toEqual([{reason:'SYNTAX',preview:'['}]);
  expect(b).toEqual(a);
  for (let i=0;i<500;i++) left.matchesRule({...rule,value:'sku'+i},{v:'x'});
  left.matchesRule(rule,{v:'x'});
  expect(a).toHaveLength(2);
  expect(b).toHaveLength(1);
  left.matchesRule({...rule,value:'x'.repeat(257)},{v:'x'});
  expect(a[2]).toEqual({reason:'TOO_LONG',preview:'x'.repeat(64)});
  expect(left.matchesRule({...rule,value:'X'},{v:'x'.repeat(513)})).toBe(false);
});
