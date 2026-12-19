// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

// Write the types of the app document in both languages from its JSON schema, so that they cannot differ.
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const schema = JSON.parse(readFileSync(join(root, 'spec/app-spec/schema.json'), 'utf8'));
const header = '// SPDX-License-Identifier: Apache-2.0\n// Copyright 2026 Ever Co. LTD\n\n' +
  '// Written by tools/document-types.mjs from spec/app-spec/schema.json. Do not edit.\n\n';

const singles = { needs: 'need', classes: 'class', cron: 'schedule', env: 'setting', abilities: 'ability' };
const pascal = text => text.replace(/(?:^|[^A-Za-z0-9]+)([A-Za-z0-9])/g, (_, letter) => letter.toUpperCase());
const single = name => singles[name] ?? name.replace(/s$/, '');
const shapeOf = value => JSON.stringify(value, (key, child) => key === 'description' ? undefined : child);

const needOf = tag => `App${tag === 'app' ? 'Other' : ''}${pascal(tag)}Need`;

/** The plain types with their names in Rust. A value without a type can be anything. */
const plainTypes = { string: 'String', boolean: 'bool', number: 'f64', unknown: 'Value' };

/** All types with a name, in the order in which the document needs them. */
const types = new Map();
const shapes = new Map();

/** Add a type. The same shape under the same last name is the same type. */
function declare(name, last, shape, doc, build) {
  const key = last + ' ' + shape;
  const known = shapes.get(key);
  if (known) return { name: known };
  if (types.has(name)) throw new Error('Two types have the name ' + name);
  shapes.set(key, name);
  const type = { name, doc };
  types.set(name, type);
  Object.assign(type, build());
  return { name };
}

function fieldsOf(block, name) {
  const required = new Set(block.required);
  return Object.entries(block.properties).map(([field, child]) => ({
    field, doc: child.description, required: required.has(field), type: typeOf(child, name, field),
  }));
}

/** The type of one place of the schema. `owner` and `field` give a new type its name. */
function typeOf(node, owner, field) {
  const name = owner + pascal(field);
  const doc = node.description;
  if (node.$ref) {
    const target = node.$ref.slice('#/$defs/'.length);
    const found = schema.$defs[target];
    return typeOf({ ...found, description: found.description ?? doc }, 'App', target);
  }
  if (node.oneOf) {
    return declare(name, field, shapeOf(node), doc, () => {
      // What all of them have is named after the whole, not after the first one.
      for (const [inner, child] of Object.entries(node.oneOf[0].properties)) {
        if (node.oneOf.every(({ properties }) => shapeOf(properties[inner]) === shapeOf(child))) typeOf(child, name, inner);
      }
      const parts = node.oneOf.map(part => {
        const tag = part.properties.type.const;
        return { tag, fields: fieldsOf(part, needOf(tag).replace(/Need$/, '')).filter(one => one.field !== 'type') };
      });
      const isShared = one => parts.every(({ fields }) => fields.some(other => JSON.stringify(other) === JSON.stringify(one)));
      const shared = parts[0].fields.filter(isShared);
      const names = new Set(shared.map(one => one.field));
      return { shared, parts: parts.map(({ tag, fields }) => ({ tag, fields: fields.filter(one => !names.has(one.field)) })) };
    });
  }
  if (node.anyOf) {
    const block = node.anyOf.find(one => one.type === 'object');
    if (node.anyOf.length !== 2 || node.anyOf[0].type !== 'string' || !block) throw new Error('Unknown choice at ' + name);
    return declare(name, field, shapeOf(node), doc, () => ({ text: typeOf(block, name, 'entry') }));
  }
  if (node.const !== undefined) return { only: node.const };
  if (node.enum) {
    if (node.enum.every(one => one === true)) return { only: true };
    // A number in a list of words stands for the word with these digits.
    return declare(name, field, shapeOf(node), doc, () => ({ words: [...new Set(node.enum.map(String))] }));
  }
  if (node.type === 'array') return { list: typeOf(node.items, owner, single(field)) };
  if (node.type === 'object' && node.properties) {
    return declare(name, field, shapeOf(node), doc, () => ({ fields: fieldsOf(node, name === 'AppSpec' ? 'App' : name) }));
  }
  if (node.type === 'object') return { map: typeOf(node.additionalProperties, owner, single(field)) };
  if (node.type === 'integer') return { whole: node.maximum };
  const plain = node.type ?? 'unknown';
  if (!Object.hasOwn(plainTypes, plain)) throw new Error(`Unknown type ${plain} at ${name}`);
  return { plain };
}

declare('AppDocument', '', '', schema.description, () => ({ fields: fieldsOf(schema, 'App') }));

function typeScript() {
  const write = type => type.name ?? (type.only !== undefined ? JSON.stringify(type.only).replaceAll('"', "'")
    : type.list ? (/ /.test(write(type.list)) ? `readonly (${write(type.list)})[]` : `readonly ${write(type.list)}[]`)
      : type.map ? `{ readonly [name: string]: ${write(type.map)} }`
        : type.whole !== undefined ? 'number' : type.plain);
  const about = (doc, indent) => doc ? `${indent}/** ${doc} */\n` : '';
  const block = fields => '{\n' + fields.map(({ field, doc, required, type }) =>
    `${about(doc, '  ')}  readonly ${/\W/.test(field) ? `'${field}'` : field}${required ? '' : '?'}: ${write(type)};\n`).join('') + '}\n';
  const tagged = (tag, fields) => [{ field: 'type', required: true, type: { only: tag } }, ...fields];
  const texts = [...types.values()].map(({ name, doc, fields, words, parts, shared, text }) => {
    if (words) return `${about(doc, '')}export type ${name} =\n  | ${words.map(word => `'${word}'`).join('\n  | ')};\n`;
    if (text) return `${about(doc, '')}export type ${name} = string | ${write(text)};\n`;
    if (!parts) return `${about(doc, '')}export interface ${name} ${block(fields)}`;
    const own = parts.map(part => `export interface ${needOf(part.tag)} ${block(tagged(part.tag, [...shared, ...part.fields]))}`);
    return own.join('\n') + `\n${about(doc, '')}export type ${name} =\n  | ${parts.map(({ tag }) => needOf(tag)).join('\n  | ')};\n`;
  });
  return header + texts.join('\n');
}

const keywords = new Set(['type', 'as', 'static', 'use', 'ref', 'match', 'enum', 'const', 'move', 'in']);
const snake = name => name.replace(/[A-Z]/g, letter => '_' + letter.toLowerCase()).replace(/\W/g, '_');
const variantOf = word => /^[0-9]/.test(word) ? 'V' + word : pascal(word);
const cases = {
  lowercase: name => name.toLowerCase(), UPPERCASE: name => name.toUpperCase(),
  camelCase: name => name[0].toLowerCase() + name.slice(1),
  'kebab-case': name => snake(name).slice(1).replaceAll('_', '-'), snake_case: name => snake(name).slice(1),
};

function rust() {
  const write = type => type.name ?? (type.only === true ? 'bool' : type.only !== undefined ? 'String'
    : type.list ? `Vec<${write(type.list)}>` : type.map ? `BTreeMap<String, ${write(type.map)}>`
      : type.whole !== undefined ? (type.whole <= 0xffffffff ? 'u32' : 'u64')
        : plainTypes[type.plain]);
  const about = (doc, indent) => doc ? `${indent}/// ${doc}\n` : '';
  const derive = '#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]\n';
  const line = ({ field, doc, required, type }) => {
    const name = snake(field);
    const written = required ? write(type) : `Option<${write(type)}>`;
    const rules = [
      ...(name.replace(/_(.)/g, (_, letter) => letter.toUpperCase()) === field ? [] : [`rename = "${field}"`]),
      ...(required ? [] : ['skip_serializing_if = "Option::is_none"']),
    ];
    const any = type.plain === 'unknown' ? '    #[serde(default, deserialize_with = "crate::read::there")]\n' : '';
    return about(doc, '    ') + any + (rules.length > 0 ? `    #[serde(${rules.join(', ')})]\n` : '') +
      `    pub ${keywords.has(name) ? 'r#' : ''}${name}: ${written},\n`;
  };
  const struct = (name, doc, fields, more = '') => `${about(doc, '')}${derive}#[serde(rename_all = "camelCase")]\npub struct ${name} {\n` +
    fields.map(line).join('') + more + '}\n';
  const texts = [...types.values()].map(({ name, doc, fields, words, parts, shared, text }) => {
    if (words) {
      const rule = Object.keys(cases).find(one => words.every(word => cases[one](variantOf(word)) === word));
      const variants = words.map(word => (rule ? '' : `    #[serde(rename = "${word}")]\n`) + `    ${variantOf(word)},\n`);
      return `${about(doc, '')}#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]\n` +
        (rule ? `#[serde(rename_all = "${rule}")]\n` : '') + `pub enum ${name} {\n${variants.join('')}}\n`;
    }
    if (text) return `${about(doc, '')}${derive}#[serde(untagged)]\npub enum ${name} {\n    Text(String),\n    Entry(${write(text)}),\n}\n`;
    if (!parts) return struct(name, doc, fields);
    const own = parts.filter(part => part.fields.length > 0);
    const variants = parts.map(({ tag, fields: some }) => `    ${pascal(tag)}${some.length > 0 ? `(${needOf(tag)})` : ''},\n`);
    return struct(name, doc, shared, `    /// What the app needs, by its \`type\`.\n    #[serde(flatten)]\n    pub kind: ${name}Kind,\n`) +
      `\n/// The types of a need with the fields that only they have.\n${derive}#[serde(tag = "type", rename_all = "camelCase")]\n` +
      `pub enum ${name}Kind {\n${variants.join('')}}\n` +
      own.map(part => '\n' + struct(needOf(part.tag), undefined, part.fields)).join('');
  });
  return header + 'use serde::{Deserialize, Serialize};\nuse serde_json::Value;\nuse std::collections::BTreeMap;\n\n' + texts.join('\n');
}

/** The files with their text. */
export const documentTypes = new Map([
  ['packages/app-spec/src/document.ts', typeScript()],
  ['crates/app-spec/src/document.rs', rust()],
]);

if (process.argv[2] === '--write') {
  for (const [file, text] of documentTypes) writeFileSync(join(root, file), text);
  console.log('Wrote ' + types.size + ' types of the app document in two languages');
}
