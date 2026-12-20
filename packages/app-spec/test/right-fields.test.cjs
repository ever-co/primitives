// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { rightsOf } = require('../dist/index.cjs');
const schema = require('../../../spec/app-spec/schema.json');
const table = require('../../../spec/app-spec/rights.json');
const { rights, none } = require('../../../spec/app-spec/right-fields.json');
const { documents: correct } = require('../../../spec/app-spec/vectors/documents.json');
const { documents: asking } = require('../../../spec/app-spec/vectors/rights.json');

const join = (block, name) => block ? `${block}.${name}` : name;
const defined = name => schema.$defs[name.slice('#/$defs/'.length)];
const isBlock = node => node.properties !== undefined || node.oneOf !== undefined;

/**
 * Call `visit` with the place of each field in the schema. A list has `[]` and a map of blocks `.*`. A block with a name
 * of its own starts with that name, and a need has its type. With a `value` only the fields that it has, with what holds
 * them. For a block whose fields come next the last argument is true.
 */
function walk(node, place, visit, value, owner, key) {
  const has = owner !== undefined;
  if (node.$ref && isBlock(defined(node.$ref))) {
    visit(place, owner, key);
    if (has) walk(defined(node.$ref), node.$ref.slice('#/$defs/'.length), visit, value, owner, key);
  } else if (node.items) {
    if (!has) walk(node.items, `${place}[]`, visit);
    else if (Array.isArray(value)) value.forEach((entry, at) => walk(node.items, `${place}[]`, visit, entry, value, at));
  } else if (node.oneOf || node.anyOf) {
    for (const part of node.oneOf ?? node.anyOf) {
      const type = part.properties?.type?.const;
      const fits = !has || (type ? value?.type === type : (typeof value === 'object') === (part.properties !== undefined));
      if (fits) walk(part, type ? join(place, type) : place, visit, value, owner, key);
    }
  } else if (node.properties) {
    visit(place, owner, key, true);
    for (const [name, child] of Object.entries(node.properties)) {
      if (!has) walk(child, join(place, name), visit);
      else if (value && typeof value === 'object' && Object.hasOwn(value, name)) walk(child, join(place, name), visit, value[name], value, name);
    }
  } else if (typeof node.additionalProperties === 'object') {
    if (!has) walk(node.additionalProperties, `${place}.*`, visit);
    else for (const name of Object.keys(value ?? {})) walk(node.additionalProperties, `${place}.*`, visit, value[name], value, name);
  } else visit(place, owner, key);
}

const [fields, blocks] = [new Set(), new Set()];
const count = (place, owner, key, isAround) => (isAround ? blocks : fields).add(place);
walk({ properties: schema.properties }, '', count);
for (const [name, block] of Object.entries(schema.$defs)) if (isBlock(block)) walk(block, name, count);

const placesOf = list => Object.entries(list).flatMap(([block, names]) =>
  (Array.isArray(names) ? names : Object.keys(names)).map(name => join(block, name)));
const [asks, asksNothing] = [placesOf(rights), none.flatMap(row => placesOf(row.fields))];

test('somebody has decided for each field of the schema whether it asks for a right', () => {
  const decided = [...asks, ...asksNothing];
  expect(decided.filter((place, at) => decided.indexOf(place) !== at)).toEqual([]);
  // A field is missing here: does it let somebody in or something out? Then it needs a right. Write it into
  // spec/app-spec/right-fields.json, or why it is none.
  expect([...fields].filter(place => !decided.includes(place))).toEqual([]);
  expect(asksNothing.filter(place => !fields.has(place))).toEqual([]);
  // A block can ask for something just by being there.
  expect(asks.filter(place => !fields.has(place) && !blocks.has(place))).toEqual([]);
  expect(none.every(({ because }) => because.length > 20)).toBe(true);
});

test('each kind of right has a field that asks for it', () => {
  const kinds = Object.values(rights).flatMap(names => Object.values(names).flat());
  expect(new Set(kinds)).toEqual(new Set(table.map(({ kind }) => kind)));
});

test('the code agrees: without a field only its own rights change', () => {
  const rows = [...Object.values(correct).map(({ spec }) => ({ spec })), ...asking.map(({ spec, place }) => ({ spec, place }))];
  const [effective, wrong] = [new Map(), []];
  const kindsOf = Object.fromEntries(Object.entries(rights).flatMap(([block, names]) =>
    Object.entries(names).map(([name, kinds]) => [join(block, name), kinds])));
  for (const { spec, place } of rows) {
    const before = rightsOf({ spec }, place);
    const found = [];
    walk(schema, '', (name, owner, key, isAround) => {
      if (!isAround || asks.includes(name)) found.push([name, owner, key]);
    }, { spec }, {}, 'document');
    for (const [name, owner, key] of found) {
      const kept = owner[key];
      // Nobody can leave out the type of a need, its version or a block with fields of its own.
      if (asksNothing.includes(name) && (name.endsWith('.type') || name === 'spec.appSpecVersion' || kept && typeof kept === 'object')) continue;
      if (Array.isArray(owner)) owner.splice(key, 1); else delete owner[key];
      const after = rightsOf({ spec }, place);
      if (Array.isArray(owner)) owner.splice(key, 0, kept); else owner[key] = kept;
      const [old, now] = [before, after].map(list => list.map(right => JSON.stringify(right)));
      const changed = [...before.filter((_, at) => !now.includes(old[at])), ...after.filter((_, at) => !old.includes(now[at]))];
      for (const { kind } of changed) {
        if (!kindsOf[name]?.includes(kind)) wrong.push(`${name} changes ${kind}`);
        effective.set(name, new Set([...effective.get(name) ?? [], kind]));
      }
    }
    expect(rightsOf({ spec }, place)).toEqual(before);
  }
  expect([...new Set(wrong)]).toEqual([]);
  const silent = Object.entries(kindsOf).flatMap(([name, kinds]) =>
    kinds.filter(kind => !effective.get(name)?.has(kind)).map(kind => `${name} never changes ${kind}`));
  expect(silent).toEqual([]);
});
