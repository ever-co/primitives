// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

// Probe one Unicode scalar between ASCII anchors so separator behavior is visible.
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
import { slugify } from '../packages/slug/dist/index.js';

const output = execFileSync('cargo', [
  'run', '--quiet', '--locked', '--package', 'ever-slug', '--example', 'profiles',
], { encoding: 'utf8', maxBuffer: 8 * 1024 * 1024 });
const rows = new Map();
for (const line of output.trimEnd().split(/\r?\n/)) {
  const [hex, ...values] = line.split('\t');
  const cp = Number.parseInt(hex, 16);
  assert(Number.isInteger(cp) && cp >= 0 && cp <= 0x10ffff && !(cp >= 0xd800 && cp <= 0xdfff));
  assert.equal(values.length, 5);
  assert(!rows.has(cp));
  rows.set(cp, values.join('|'));
}

const profiles = ['compact', 'separated', 'identifier', 'fold', 'international'];
let count = 0;
for (let cp = 0; cp <= 0x10ffff; cp++) {
  if (cp >= 0xd800 && cp <= 0xdfff) continue;
  const input = 'a' + String.fromCodePoint(cp) + 'b';
  const js = profiles.map(profile => slugify(input, profile)).join('|');
  const rust = rows.get(cp) ?? 'ab|ab|a-b|ab|a-b';
  assert.equal(rust, js, 'Slug disagreement for U+' + cp.toString(16).toUpperCase() +
    ' with Node Unicode ' + process.versions.unicode + ' (Rust ' + rust + ', JS ' + js + ')');
  count++;
}
assert.equal(count, 1112064);
console.log('Compared', count, 'Unicode scalars in all five slug profiles');
