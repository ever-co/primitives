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
  assert.throws(() => lockName(row.domain, row.member), failure(row.code));
});

test.each(vectors.registryRefusals)('registry refusal %# $domain', row => {
  assert.throws(() => deriveKey(row.domain, row.member, registry), failure(row.code));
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
  assert.throws(() => loadRegistry(JSON.stringify(overlap)), failure('LOCK_REGISTRY_RANGE_OVERLAP'));
});

test('two products registering one domain is refused', () => {
  const duplicate = structuredClone(registryJson);
  duplicate.products[1].domains.push({ name: 'gauzy_release', space: 'bigint' });
  assert.throws(() => loadRegistry(JSON.stringify(duplicate)), failure('LOCK_REGISTRY_DOMAIN_DUPLICATE'));
});

test('a seed of zero or a malformed seed is refused, because zero is the unseeded hash', () => {
  const zero = structuredClone(registryJson);
  zero.seed = '0000000000000000';
  assert.throws(() => loadRegistry(JSON.stringify(zero)), failure('LOCK_REGISTRY_SEED_INVALID'));
  assert.throws(() => loadRegistry(JSON.stringify({ ...registryJson, seed: '7' })), failure('LOCK_REGISTRY_SEED_INVALID'));
  assert.throws(() => loadRegistry(JSON.stringify({ ...registryJson, version: 2 })),
    failure('LOCK_REGISTRY_VERSION_UNSUPPORTED'));
});

test('a pair domain asking for a key1 outside its product range is refused', () => {
  const outside = structuredClone(registryJson);
  outside.products[0].domains.find(domain => domain.name === 'gauzy_report_build').key1 = 4001;
  assert.throws(() => loadRegistry(JSON.stringify(outside)), failure('LOCK_REGISTRY_KEY_OUTSIDE_RANGE'));
});

test('the derivation is the published PostgreSQL algorithm on known shapes', () => {
  // spec/advisory-lock/README.md: an empty name and a one-byte name are legal lock names, and neither
  // is a special case: PostgreSQL's `hash_bytes_extended` (`src/common/hashfn.c:381`) sets
  // `a = b = c = 0x9e3779b9 + len + 3923095` and has no early return for a zero-length key, so the
  // answer is whatever `final(a, b, c)` leaves. These two rows are the signed `int8` PostgreSQL would
  // return, the same values the Rust crate and its independent oracle publish in
  // `crates/advisory-lock/tests/pg_semantics.rs:313-326` and `:80-87`, and they are pinned here
  // because `spec/advisory-lock/vectors/keys.json` holds no zero-length or one-byte name.
  expect(hashtextExtended('', 0n)).toBe(-6939563903564495251n);
  expect(hashtextExtended('a', 0n)).toBe(3591986179850072241n);
  expect(hashtextExtended('', 0n)).not.toBe(hashtextExtended('a', 0n));
  expect(hashtextExtended('a', 0n)).not.toBe(hashtextExtended('a', 1n));
  assert.throws(() => deriveKey('Release', 'primary', registry), failure('LOCK_DOMAIN_INVALID'));
  assert.throws(() => deriveKey('gauzy_release', ' padded ', registry), failure('LOCK_MEMBER_INVALID'));
  assert.throws(() => deriveKey('demand_worker', 'x'.repeat(513), registry), failure('LOCK_MEMBER_INVALID'));
});
