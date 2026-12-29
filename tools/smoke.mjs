// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { checkDistribution } from './check-output.mjs';
import { layerOf } from './check-package.mjs';
import { packages } from './workspace.mjs';

const all = packages();
const layers = new Map(all.map(pkg => [pkg.name, layerOf(pkg)]));
for (const pkg of all) {
  const issues = checkDistribution(pkg, layers);
  assert.deepEqual(issues, [], issues.join('\n'));
}

for (const pkg of all) {
  const from = pathToFileURL(resolve(pkg.dir, 'package.json'));
  const esm = await import(new URL(pkg.exports['.'].import.default, from));
  const require = createRequire(from);
  const fromRequire = require(pkg.name);
  const cjs = require(resolve(pkg.dir, pkg.exports['.'].require.default));
  assert.ok(Object.keys(esm).length > 0, 'No public exports in ' + pkg.name);
  assert.deepEqual(Object.keys(esm).sort(), Object.keys(cjs).sort(), pkg.name);
  // Both entry points must share constructors, error guards and registries in Node.
  for (const key of Object.keys(esm)) assert.equal(esm[key], fromRequire[key], pkg.name + '.' + key);
  if (pkg.name === '@ever-co/query') {
    // A caller may build a window through one entry point and handle errors through the other.
    assert.deepEqual(fromRequire.resolveConnectionWindow({ before: esm.encodeOffsetCursor(0) }),
      { skip: 0, take: 0 });
    for (const [producer, consumer] of [[esm, fromRequire], [fromRequire, esm]]) {
      assert.throws(() => producer.resolveConnectionWindow({ after: 'MDA=' }),
        error => consumer.isApiQueryError(error) && error.code === 'PAGINATION_CURSOR_INVALID');
      const unrelated = Object.assign(new Error(), { name: 'ApiQueryError', code: 'PAGINATION_CURSOR_INVALID' });
      assert.equal(consumer.isApiQueryError(unrelated), false);
    }
  }
  if (pkg.name === '@ever-co/money') {
    const dollars = esm.Money.of('10.5', 'USD');
    assert.equal(dollars.add(fromRequire.Money.of('2.25', 'USD')).amount, '12.75');
    const { isDomainError } = require('@ever-co/errors');
    assert.throws(() => dollars.add(fromRequire.Money.zero('EUR')),
      error => isDomainError(error) && error.code === 'MONEY_CURRENCY_MISMATCH');
  }
  console.log('Loaded both entry points of', pkg.name);
}
