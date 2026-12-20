// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

// The advisory-lock vectors are generated, never hand-edited. `--write` regenerates
// spec/advisory-lock/vectors/keys.json from the published registry; plain mode (what `pnpm check`
// runs) fails when the committed file is not what the generator produces.
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import assert from 'node:assert/strict';

const target = 'spec/advisory-lock/vectors/keys.json';
const cargo = process.env.CARGO_BIN ?? 'cargo';
const write = process.argv.includes('--write');

const generated = execFileSync(cargo, [
  'run', '--quiet', '--locked', '--package', 'ever-advisory-lock', '--example', 'keys',
], { encoding: 'utf8', maxBuffer: 32 * 1024 * 1024 }).replaceAll('\r\n', '\n');
const vectors = JSON.parse(generated);
assert.equal(vectors.version, 1);
assert.match(vectors.seed, /^[0-9a-f]{16}$/);
assert.notEqual(vectors.seed, '0000000000000000');
assert.ok(vectors.keys.length > 0 && vectors.pairKeys.length > 0);
const registry = JSON.parse(readFileSync('spec/advisory-lock/registry.json', 'utf8').replaceAll('\r\n', '\n'));
const domains = registry.products.flatMap(product => product.domains.map(domain => ({ ...domain, product: product.product })));
assert.equal(vectors.keys.length, domains.filter(domain => domain.space === 'bigint').length * 4,
  'one key vector per registered bigint domain and corpus member');
assert.equal(vectors.pairKeys.length, domains.filter(domain => domain.space === 'pair').length * 4,
  'one pair vector per registered pair domain and corpus member');
for (const row of [...vectors.keys, ...vectors.pairKeys]) {
  assert.equal(row.name, `${row.domain}:${row.member}`, 'the hashed name is the published join');
  const owner = domains.find(domain => domain.name === row.domain).product;
  assert.equal(row.product, owner, 'a vector names the product that owns its domain');
}

const committed = readFileSync(target, 'utf8').replaceAll('\r\n', '\n');
if (write) {
  writeFileSync(target, generated);
  console.log('Wrote', target, 'with', vectors.keys.length, 'keys,', vectors.pairKeys.length,
    'pair keys,', vectors.nameRefusals.length, 'name refusals,', vectors.registryRefusals.length,
    'registry refusals');
} else {
  assert.equal(committed, generated, `${target} is not what ${cargo} run --package ever-advisory-lock --example keys produces; run pnpm reports:advisory-lock or node tools/advisory-lock-vectors.mjs --write`);
  console.log('Checked', target, ':', vectors.keys.length, 'keys,', vectors.pairKeys.length,
    'pair keys,', vectors.nameRefusals.length, 'name refusals,', vectors.registryRefusals.length,
    'registry refusals, seed', vectors.seed);
}
