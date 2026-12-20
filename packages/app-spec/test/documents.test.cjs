// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const {
  appCategories, appDocumentSchema, appRules, appSpecVersionOf, checkDocument, compareIssues, describeIssue, environmentsOf, isSecretSetting,
  newestAppSpecVersion,
} = require('../dist/index.cjs');
const { documents, rows, settings } = require('../../../spec/app-spec/vectors/documents.json');
const sentences = require('../../../spec/app-spec/vectors/sentences.json');

/** Write a value at a JSON Pointer. Without a value the field is removed. */
function changed(document, [pointer, ...value]) {
  if (pointer === '') return value[0];
  const steps = pointer.slice(1).split('/').map(step => step.replaceAll('~1', '/').replaceAll('~0', '~'));
  const last = steps.pop();
  const place = steps.reduce((block, step) => block[step], document);
  if (!value.length) delete place[last];
  else Object.defineProperty(place, last, { value: value[0], enumerable: true, configurable: true, writable: true });
  return document;
}

/** What a product would know, from the lists of an example. */
function factsOf({ described, licenses, patterns, secrets, ...facts } = {}) {
  return {
    ...facts,
    ...(described && { hasDescription: (right, name) => !!described[right]?.includes(name) }),
    ...(licenses && { licenseClass: spdx => licenses[spdx] }),
    ...(patterns && { matchesPattern: (pattern, text) => patterns[pattern]?.includes(text) }),
    ...(secrets && { looksSecret: text => secrets.includes(text) }),
  };
}

test.each(rows)('$note', ({ base, change, facts, issues }) => {
  const document = change.reduce(changed, structuredClone(documents[base]));
  const before = structuredClone(document);
  expect(checkDocument(document, factsOf(facts))).toEqual(issues);
  expect(document).toEqual(before);
  for (const issue of issues) {
    const { parameters } = appRules.find(rule => rule.code === issue.code);
    expect(Object.keys(issue.params)).toEqual(expect.arrayContaining(parameters));
    expect(describeIssue(issue)).not.toContain('hidden');
  }
});

test('the fix of an issue settles it', () => {
  for (const { base, change } of rows) {
    let document = change.reduce(changed, structuredClone(documents[base]));
    const fixes = checkDocument(document).filter(issue => issue.fix);
    for (const { fix } of fixes) document = changed(document, [fix.path, fix.value]);
    const rest = checkDocument(document);
    expect(rest.filter(issue => issue.fix)).toEqual([]);
  }
});

test.each(sentences)('sentence: $text', ({ issue, text }) => {
  expect(describeIssue(issue)).toBe(text);
});

test('the version of a document', () => {
  const versionOf = appSpecVersion => appSpecVersionOf({ spec: { appSpecVersion } });
  expect([1, 2, 3, 1000].map(versionOf)).toEqual([1, 2, 3, 1000]);
  expect([0, -1, 1.5, 1001, '2', null].map(versionOf)).toEqual(Array(6).fill(undefined));
  expect([undefined, null, {}, { spec: 1 }, { spec: {} }].map(appSpecVersionOf)).toEqual([1, 1, 1, 1, 1]);
  expect(newestAppSpecVersion).toBe(2);
});

test('issues have one order', () => {
  const issue = (level, path, code) => ({ level, path, code, params: {} });
  const sorted = [
    issue('error', '', 'b'), issue('error', '/a', 'a'), issue('error', '/a', 'b'), issue('error', '/a/2', 'a'), issue('error', '/a/10', 'a'),
    issue('error', '/a/10/b', 'a'), issue('error', '/a/!', 'a'), issue('error', '/a/1a', 'a'), issue('error', '/a/\uffee', 'a'), issue('error', '/a/\u{1f600}', 'a'), issue('error', '/a!', 'a'),
    ...['/spec', '/spec/', '/spec//x', '/spec/1', '/spec/1/', '/spec/1/0', '/spec/9', '/spec/01', '/spec/10', '/spec/1a', '/spec/a'].map(path => issue('error', path, 'a')),
    issue('warning', '/a', 'a'), issue('info', '/', 'a'),
  ];
  expect([...sorted].reverse().sort(compareIssues)).toEqual(sorted);
  for (const [at, left] of sorted.entries()) {
    for (const [other, right] of sorted.entries()) expect(Math.sign(compareIssues(left, right))).toBe(Math.sign(at - other));
  }
});

test.each(settings)('a secret or not: $setting', ({ setting, secret }) => {
  expect(isSecretSetting(setting)).toBe(secret);
});

test('every rule has an example', () => {
  // The codes of a comparison with a target have theirs with the package that compares.
  const { rows: comparisons } = require('../../../spec/app-capability/vectors/comparisons.json');
  const { issues: ofRights } = require('../../../spec/app-spec/vectors/rights.json');
  // The codes of the text take their examples from the text examples, where a reader of the text meets them.
  const ofText = require('../../../spec/app-spec/vectors/yaml.json').flatMap(row => (row.refused ? [row.refused] : []));
  const issues = [
    ...rows.flatMap(row => row.issues),
    ...comparisons.flatMap(row => row.result.issues),
    ...ofRights.map(row => row.issue),
    ...ofText,
  ];
  const found = new Set(issues.map(issue => issue.code));
  expect(appRules.map(rule => rule.code).filter(code => !found.has(code))).toEqual([]);
});

test('the environments of a document', () => {
  const environments = JSON.parse('{"test":{"cron":[]},"x-prod":{"env":[]},"x-":1,"preview":{},"broken":[],"__proto__":{"env":[]}}');
  expect(environmentsOf({ spec: { environments } })).toEqual([['__proto__', { env: [] }], ['preview', {}], ['test', { cron: [] }]]);
  for (const document of [undefined, null, [], {}, { spec: 1 }, { spec: {} }, { spec: { environments: [{}] } }]) {
    expect(environmentsOf(document)).toEqual([]);
  }
});

test('a block that holds itself gives one issue', () => {
  const block = {};
  Object.assign(block, { c: block, b: [block], a: block });
  const issues = checkDocument({ kind: 'app', spec: { 'x-own': block } });
  expect(issues.map(({ code, path }) => [code, path])).toEqual([['out_of_range', '/spec/x-own' + '/a'.repeat(11)]]);
});

test('a block that stands at many places is searched once', () => {
  let block = {};
  for (let level = 0; level < 10; level++) block = Object.fromEntries(Array.from({ length: 10 }, (_, at) => ['n' + at, block]));
  const document = { kind: 'app', spec: { 'x-own': block } };
  expect(checkDocument(document)).toEqual([]);
  document.spec['x-own'] = [block];
  expect(checkDocument(document).map(issue => issue.path)).toEqual(['/spec/x-own/0' + '/n0'.repeat(10)]);
});

test('both packages carry the same schema and codes', () => {
  const read = file => readFileSync(join(__dirname, '../../..', file), 'utf8');
  for (const name of ['schema.json', 'rules.json']) {
    const source = read('spec/app-spec/' + name);
    expect(read('packages/app-spec/src/' + name)).toBe(source);
    expect(read('crates/app-spec/src/' + name)).toBe(source);
  }
});

test('the categories are data', () => {
  expect(appCategories).toEqual(require('../../../spec/app-spec/categories.json'));
  expect(Object.isFrozen(appCategories)).toBe(true);
});

test('the schema uses only what the reader understands', () => {
  const known = new Set([
    '$schema', '$defs', '$ref', 'title', 'description', 'type', 'enum', 'const', 'properties', 'required', 'additionalProperties',
    'patternProperties', 'propertyNames', 'items', 'minItems', 'maxItems', 'minLength', 'maxLength', 'minimum', 'maximum', 'pattern',
    'not', 'oneOf', 'anyOf', 'discriminator', 'x-since', 'x-code', 'x-unknown',
  ]);
  const codes = appRules.map(rule => rule.code);
  const visit = (schema, path) => {
    expect([path, Object.keys(schema).filter(key => !known.has(key))]).toEqual([path, []]);
    for (const pattern of [schema.pattern, schema.not?.pattern, schema.propertyNames?.pattern]) if (pattern) new RegExp(pattern, 'u');
    for (const code of [schema['x-code'], schema['x-unknown']]) if (code) expect(codes).toContain(code);
    if (schema.additionalProperties !== undefined) expect(schema.patternProperties).toEqual({ '^x-': true });
    if (schema.$ref) expect(appDocumentSchema.$defs).toHaveProperty(schema.$ref.slice('#/$defs/'.length));
    for (const [name, child] of Object.entries({ ...schema.properties, ...schema.$defs })) visit(child, path + '/' + name);
    for (const child of [...(schema.oneOf ?? []), ...(schema.anyOf ?? [])]) {
      expect(child.type).toBeDefined();
      visit(child, path + '/one');
    }
    if (schema.oneOf) expect(schema.oneOf.map(one => typeof one.properties.type.const)).toEqual(schema.oneOf.map(() => 'string'));
    if (schema.items) visit(schema.items, path + '/items');
    if (typeof schema.additionalProperties === 'object') visit(schema.additionalProperties, path + '/other');
  };
  visit(appDocumentSchema, '');
});

test('every field of the schema is in an example', () => {
  const seen = new Set();
  const follow = schema => schema.$ref ? follow(appDocumentSchema.$defs[schema.$ref.slice('#/$defs/'.length)]) : schema;
  const visit = (schema, value) => {
    schema = follow(schema);
    if (schema.anyOf) schema = schema.anyOf.find(one => one.type === typeof value);
    if (schema.oneOf) schema = schema.oneOf.find(one => one.properties.type.const === value.type);
    if (schema.type === 'array') for (const entry of value) visit(schema.items, entry);
    else if (schema.type === 'object') {
      for (const [key, child] of Object.entries(value)) {
        const own = schema.properties?.[key] ?? schema.additionalProperties;
        if (!own) continue;
        seen.add(schema.properties?.[key]);
        visit(own, child);
      }
    }
  };
  for (const document of Object.values(documents)) visit(appDocumentSchema, document);
  const missed = [];
  const collect = (schema, path) => {
    for (const [name, child] of Object.entries(schema.properties ?? {})) {
      if (!seen.has(child)) missed.push(path + '/' + name);
      collect(child, path + '/' + name);
    }
    for (const child of [...(schema.oneOf ?? []), ...(schema.anyOf ?? [])]) collect(child, path + '/' + (child.properties?.type?.const ?? ''));
    if (schema.items) collect(schema.items, path);
    if (typeof schema.additionalProperties === 'object') collect(schema.additionalProperties, path);
  };
  collect(appDocumentSchema, '');
  for (const [name, schema] of Object.entries(appDocumentSchema.$defs)) collect(schema, '#' + name);
  expect(missed).toEqual([]);
});
