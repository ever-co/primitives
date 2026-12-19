// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
const assert = require('node:assert/strict');
const fs = require('node:fs');
const { AdvisoryLockError, deriveKey, lockName, loadRegistry, pairKeyFor, sqlFor, hashtextExtended } =
  require('../dist/index.cjs');
const vectors = require('../../../spec/advisory-lock/vectors/keys.json');

const registryText = fs.readFileSync('spec/advisory-lock/registry.json', 'utf8');
const registryJson = JSON.parse(registryText);
const registry = loadRegistry(registryText);
const seed = BigInt(`0x${vectors.seed}`);

const failure = code => err => err instanceof AdvisoryLockError && err.code === code;

test('the twin reads the seed the registry publishes', () => {
  expect(vectors.seed).toBe(registryJson.seed);
  expect(registry.seed).toBe(seed);
  expect(registry.seed).not.toBe(0n);
});

test('the twin lists the same domains and owners as the registry file', () => {
  const expected = registryJson.products
    .flatMap(product => product.domains.map(domain => [domain.name, product.product]))
    .sort(([left], [right]) => (left < right ? -1 : 1));
  expect(registry.domains.map(domain => [domain.name, domain.product])).toEqual(expected);
});

test.each(vectors.keys)('key %# $domain $member', row => {
  expect(lockName(row.domain, row.member)).toBe(row.name);
  expect(deriveKey(row.domain, row.member, registry).toString()).toBe(row.key);
  expect(sqlFor(row.domain, row.member, registry)).toBe(row.sql);
});

test.each(vectors.pairKeys)('pair %# $domain $member', row => {
  const pair = pairKeyFor(row.domain, row.member, registry);
  expect(pair.key1).toBe(row.key1);
  expect(pair.key1).toBe(row.registeredKey1);
  expect(pair.key2).toBe(row.key2);
});

test.each(vectors.nameRefusals)('name refusal %# $domain $member', row => {
  expect(() => lockName(row.domain, row.member)).toThrow(failure(row.code));
});

test.each(vectors.registryRefusals)('registry refusal %# $domain', row => {
  expect(() => deriveKey(row.domain, row.member, registry)).toThrow(failure(row.code));
});

test('the vector counts follow the registry, so a new domain changes both runtimes at once', () => {
  const bigint = registryJson.products.flatMap(p => p.domains).filter(d => d.space === 'bigint').length;
  const pair = registryJson.products.flatMap(p => p.domains).filter(d => d.space === 'pair').length;
  expect(vectors.keys.length).toBe(bigint * 4);
  expect(vectors.pairKeys.length).toBe(pair * 4);
  expect(vectors.nameRefusals.length).toBe(10);
  expect(vectors.registryRefusals.length).toBe(2);
});

test('a pair range handed to two products is refused before any lock is taken', () => {
  const overlap = structuredClone(registryJson);
  overlap.products[2].pairRange = { from: 1500, to: 3999 };
  expect(() => loadRegistry(JSON.stringify(overlap))).toThrow(failure('LOCK_REGISTRY_RANGE_OVERLAP'));
});

test('two products registering one domain is refused', () => {
  const duplicate = structuredClone(registryJson);
  duplicate.products[1].domains.push({ name: 'gauzy_release', space: 'bigint' });
  expect(() => loadRegistry(JSON.stringify(duplicate))).toThrow(failure('LOCK_REGISTRY_DOMAIN_DUPLICATE'));
});

test('a seed of zero or a malformed seed is refused, because zero is the unseeded hash', () => {
  const zero = structuredClone(registryJson);
  zero.seed = '0000000000000000';
  expect(() => loadRegistry(JSON.stringify(zero))).toThrow(failure('LOCK_REGISTRY_SEED_INVALID'));
  expect(() => loadRegistry(JSON.stringify({ ...registryJson, seed: '7' })))
    .toThrow(failure('LOCK_REGISTRY_SEED_INVALID'));
  expect(() => loadRegistry(JSON.stringify({ ...registryJson, version: 2 })))
    .toThrow(failure('LOCK_REGISTRY_VERSION_UNSUPPORTED'));
});

test('a pair domain asking for a key1 outside its product range is refused', () => {
  const outside = structuredClone(registryJson);
  outside.products[0].domains.find(domain => domain.name === 'gauzy_report_build').key1 = 4001;
  expect(() => loadRegistry(JSON.stringify(outside))).toThrow(failure('LOCK_REGISTRY_KEY_OUTSIDE_RANGE'));
});

test('the derivation is the published PostgreSQL algorithm on known shapes', () => {
  // spec/advisory-lock/README.md: an empty name and a one-byte name are legal lock names.
  expect(hashtextExtended('', 0n)).toBe(0n);
  expect(hashtextExtended('a', 0n)).toBe(2583214253516307330n);
  expect(() => deriveKey('Release', 'primary', registry)).toThrow(failure('LOCK_DOMAIN_INVALID'));
  expect(() => deriveKey('gauzy_release', ' padded ', registry)).toThrow(failure('LOCK_MEMBER_INVALID'));
  expect(() => deriveKey('demand_worker', 'x'.repeat(513), registry)).toThrow(failure('LOCK_MEMBER_INVALID'));
});
