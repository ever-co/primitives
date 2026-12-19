// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

// L-1 in the lead decisions: two products cannot register the same domain or overlap a range.
// The Rust crate refuses the same file at load time; this is the CI half, so a merge that hands one
// domain or one pair range to two products fails before any release runs.
const path = process.argv.includes('--file')
  ? process.argv[process.argv.indexOf('--file') + 1]
  : 'spec/advisory-lock/registry.json';
const { readFileSync } = await import('node:fs');
const registry = JSON.parse(readFileSync(path, 'utf8').replaceAll('\r\n', '\n'));
const errors = [];
if (registry.version !== 1) errors.push(`registry version ${registry.version}: this check reads version 1`);
if (typeof registry.seed !== 'string' || !/^[0-9a-f]{16}$/.test(registry.seed)) {
  errors.push('the registry must publish one seed as 16 lowercase hex digits');
} else if (registry.seed === '0000000000000000') {
  errors.push('seed 0 is the unseeded hash, not a database-scoped key space');
}
if (!Array.isArray(registry.products) || registry.products.length === 0) {
  errors.push('the registry must list the products of the coordinated release');
}
const seenProducts = new Set();
const seenDomains = new Map();
const ranges = [];
for (const product of registry.products ?? []) {
  const name = product.product;
  if (typeof name !== 'string' || !/^[a-z][a-z0-9_]{0,31}$/.test(name)) {
    errors.push(`product name ${JSON.stringify(name)} is not a lowercase domain-shaped name`);
    continue;
  }
  if (seenProducts.has(name)) errors.push(`product ${name} is listed twice`);
  seenProducts.add(name);
  const { from, to } = product.pairRange ?? {};
  if (!Number.isInteger(from) || !Number.isInteger(to) || from > to ||
      from < -0x80000000 || to > 0x7fffffff || from === 0 || to === 0) {
    errors.push(`${name} has an empty or out-of-range pair key range`);
    continue;
  }
  for (const other of ranges) {
    if (other.from <= to && from <= other.to) {
      errors.push(`${name} overlaps the pair key range already allocated to ${other.product}`);
    }
  }
  ranges.push({ product: name, from, to });
  for (const domain of product.domains ?? []) {
    if (typeof domain.name !== 'string' || !/^[a-z][a-z0-9_]{0,31}$/.test(domain.name)) {
      errors.push(`domain ${JSON.stringify(domain.name)} of ${name} is not a valid domain name`);
      continue;
    }
    if (domain.space !== 'bigint' && domain.space !== 'pair') {
      errors.push(`domain ${domain.name} of ${name} names space ${JSON.stringify(domain.space)}, not bigint or pair`);
      continue;
    }
    const owner = seenDomains.get(domain.name);
    if (owner) {
      errors.push(`domain ${domain.name} is registered to ${owner} and to ${name}; one domain has one owner`);
    } else {
      seenDomains.set(domain.name, name);
    }
    if (domain.space === 'pair') {
      if (!Number.isInteger(domain.key1) || domain.key1 === 0 || domain.key1 < from || domain.key1 > to) {
        errors.push(`domain ${domain.name} asks for key1 ${JSON.stringify(domain.key1)}, outside the range allocated to ${name}`);
      }
    } else if (domain.key1 !== undefined) {
      errors.push(`bigint domain ${domain.name} must not carry a key1`);
    }
  }
}
if (errors.length) {
  console.error(`${path}: ${errors.length} registry problem(s)\n` + errors.join('\n'));
  process.exitCode = 1;
} else {
  console.log(`${path}: ${seenProducts.size} products, ${seenDomains.size} domains, seed ${registry.seed}, no duplicate domain and no overlapping pair range`);
}
