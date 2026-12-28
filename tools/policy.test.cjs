// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
let auditImports, auditGraph, checkPackage;
beforeAll(async () => {
  ({ auditImports, auditGraph } = await import('./check-imports.mjs'));
  ({ checkPackage } = await import('./check-package.mjs'));
});

test('rejects undeclared imports, product namespaces, deep links, and unused dependencies', () => {
  const pkg = { name: '@ever-co/checkout', nx: { tags: ['layer:primitive'] },
    dependencies: { '@ever-co/money': '0.1.0', 'typeorm': '1' } };
  const known = new Map([['@ever-co/money', 'primitive'], ['@ever-co/nestjs-context', 'kit']]);
  const errors = checkPackage(pkg, ['@ever-co/money/src/money', 'node:fs/promises', '@gauzy/core', '@ever-co/nestjs-context'], known);
  for (const spec of ['@ever-co/money/src/money', 'node:fs', '@gauzy/core', 'typeorm', '@ever-co/nestjs-context']) {
    expect(errors.some(e => e.includes(spec))).toBe(true);
  }
  expect(checkPackage({ ...pkg, dependencies: { '@ever-co/money': '0.1.0' } }, ['@ever-co/money'], known)).toEqual([]);
});

describe('built package dependencies', () => {
  const pkg = { name: '@ever-co/receipt', nx: { tags: ['layer:primitive'] },
    dependencies: { '@ever-co/money': '^0.1.0' } };
  const layers = new Map([['@ever-co/money', 'primitive'], ['@ever-co/errors', 'primitive']]);
  let checkOutput, checkDistribution;
  beforeAll(async () => { ({ checkOutput, checkDistribution } = await import('./check-output.mjs')); });

  test('the smoke check discovers a declaration-only dependency in a nested directory', () => {
    const { mkdirSync, mkdtempDisposableSync, writeFileSync } = require('node:fs');
    const { join } = require('node:path');
    const tmp = mkdtempDisposableSync(join(require('node:os').tmpdir(), 'built-package-'));
    try {
      const current = { ...pkg, dir: tmp.path };
      const dist = join(tmp.path, 'dist');
      mkdirSync(join(dist, 'types'), { recursive: true });
      expect(checkDistribution(current, layers)).toEqual(['No built files for ' + pkg.name]);
      writeFileSync(join(dist, 'index.js'), 'export const count = 1;');
      expect(checkDistribution(current, layers)).toEqual([]);
      writeFileSync(join(dist, 'types', 'index.d.ts'), "export type { ErrorData } from '@ever-co/errors';");
      expect(checkDistribution(current, layers)).toContain(
        '@ever-co/receipt: undeclared dependency @ever-co/errors');
    } finally { tmp.remove(); }
  });

  test.each([
    ['index.js', "export { DomainError } from '@ever-co/errors';"],
    ['index.cjs', "require('@ever-co/errors');"],
    ['index.d.ts', "import type { ErrorData } from '@ever-co/errors';"],
    ['index.d.cts', "type Data = import('@ever-co/errors').ErrorData;"],
  ])('checks dependencies introduced only in %s', (file, source) => {
    expect(checkOutput(pkg, layers, [[file, source]])).toContain(
      '@ever-co/receipt: undeclared dependency @ever-co/errors');
  });

  test('keeps unused dependency checks on source when the compiler erases an import', () => {
    expect(checkPackage(pkg, [], layers)).toContain('@ever-co/receipt: unused dependency @ever-co/money');
    expect(checkOutput(pkg, layers, [['index.js', 'export const count = 1;']])).toEqual([]);
  });

  test('permits local chunks but rejects paths outside the distribution', () => {
    const files = [['index.js', "import './parts/a.js';"], ['parts/a.js', "import '../b.js';"],
      ['b.js', "export * from '@ever-co/money';"]];
    expect(checkOutput(pkg, layers, files)).toEqual([]);
    expect(checkOutput(pkg, layers, [['parts\\a.cjs', "require('../b.cjs');"]])).toEqual([]);
    expect(checkOutput(pkg, layers, [['parts\\a.cjs', "require('../../src/x.cjs');"]]))
      .toEqual([expect.stringContaining('outside dist')]);
    expect(checkOutput(pkg, layers, [['parts/a.js', "import '../../src/internal.js';"]]))
      .toEqual([expect.stringContaining('outside dist')]);
    expect(checkOutput(pkg, layers, [['index.cjs', "require('..');"]]))
      .toEqual([expect.stringContaining('outside dist')]);
    expect(checkOutput(pkg, layers, [['index.js', "import '.missing';"]]))
      .toContain('@ever-co/receipt: undeclared dependency .missing');
  });

  test('checks forbidden subpaths and nonliteral imports before loading a package', () => {
    const result = checkOutput(pkg, layers, [['index.js', "import '@ever-co/money/dist/x'; import(path);"]]);
    expect(result).toContain('@ever-co/receipt: non-public subpath @ever-co/money/dist/x');
    expect(result.some(e => e.includes('Nonliteral dependency'))).toBe(true);
  });
});

describe('auditImports', () => {
  test('import declarations in occurrence order', () => {
    const source = `
      import a from 'a';
      import b from 'b';
      import c from 'c';
    `;
    const result = auditImports(source, 'test.ts');
    expect(result.imports).toEqual(['a', 'b', 'c']);
    expect(result.errors).toEqual([]);
  });

  test('import type', () => {
    const source = `
      import type { Foo } from 'foo';
      import Bar from 'bar';
    `;
    const result = auditImports(source, 'test.ts');
    expect(result.imports).toEqual(['foo', 'bar']);
    expect(result.errors).toEqual([]);
  });

  test('re-export', () => {
    const source = `
      export * from 'reexport';
      export { x } from 'named';
    `;
    const result = auditImports(source, 'test.ts');
    expect(result.imports).toEqual(['reexport', 'named']);
    expect(result.errors).toEqual([]);
  });

  test('import-equals external', () => {
    const source = `
      import fs = require('fs');
    `;
    const result = auditImports(source, 'test.ts');
    expect(result.imports).toEqual(['fs']);
    expect(result.errors).toEqual([]);
  });

  test('literal require()', () => {
    const source = `
      const x = require('literal-require');
    `;
    const result = auditImports(source, 'test.ts');
    expect(result.imports).toEqual(['literal-require']);
    expect(result.errors).toEqual([]);
  });

  test('literal dynamic import()', () => {
    const source = `
      await import('dynamic-import');
    `;
    const result = auditImports(source, 'test.ts');
    expect(result.imports).toEqual(['dynamic-import']);
    expect(result.errors).toEqual([]);
  });

  test('literal type X = import(...)', () => {
    const source = `
      type Thing = import('type-import').Thing;
    `;
    const result = auditImports(source, 'test.ts');
    expect(result.imports).toEqual(['type-import']);
    expect(result.errors).toEqual([]);
  });

  test('import with options', () => {
    const source = `
      import('with-options', { assert: { type: 'json' } });
    `;
    const result = auditImports(source, 'test.ts');
    expect(result.imports).toEqual(['with-options']);
    expect(result.errors).toEqual([]);
  });

  test('rejecting computed import', () => {
    const source = `
      await import(computedVar);
    `;
    const result = auditImports(source, 'test.ts');
    expect(result.imports).toEqual([]);
    expect(result.errors.length).toBeGreaterThan(0);
  });

  test('rejecting computed require', () => {
    const source = `
      const x = require(computedVar);
    `;
    const result = auditImports(source, 'test.ts');
    expect(result.imports).toEqual([]);
    expect(result.errors.length).toBeGreaterThan(0);
  });

  test('ignoring comments', () => {
    const source = `
      // import fake from 'commented';
      /* import another from 'block-comment'; */
      import real from 'real';
    `;
    const result = auditImports(source, 'test.ts');
    expect(result.imports).toEqual(['real']);
    expect(result.errors).toEqual([]);
  });

  test('ignoring strings', () => {
    const source = `
      const str = "import fake from 'string';";
      import real from 'real';
    `;
    const result = auditImports(source, 'test.ts');
    expect(result.imports).toEqual(['real']);
    expect(result.errors).toEqual([]);
  });

  test('occurrence order across mixed forms', () => {
    const source = `
      import a from 'a';
      export * from 'b';
      const c = require('c');
      await import('d');
    `;
    const result = auditImports(source, 'test.ts');
    expect(result.imports).toEqual(['a', 'b', 'c', 'd']);
  });
});

describe('auditGraph', () => {
  test('cycle detection with path joined by ->', () => {
    const edges = new Map([
      ['a', new Set(['b'])],
      ['b', new Set(['c'])],
      ['c', new Set(['a'])],
    ]);
    const errors = auditGraph(edges);
    expect(errors.length).toBeGreaterThan(0);
    expect(errors[0]).toContain(' -> ');
  });

  test('self edge cycle', () => {
    const edges = new Map([
      ['a', new Set(['a'])],
    ]);
    const errors = auditGraph(edges);
    expect(errors.length).toBeGreaterThan(0);
    expect(errors[0]).toContain(' -> ');
  });

  test('absent nodes produce no cycles', () => {
    const edges = new Map([
      ['a', new Set(['b'])],
      ['b', new Set([])],
    ]);
    const errors = auditGraph(edges);
    expect(errors).toEqual([]);
  });

  test('DAG diamond produces no cycles', () => {
    const edges = new Map([
      ['a', new Set(['b', 'c'])],
      ['b', new Set(['d'])],
      ['c', new Set(['d'])],
      ['d', new Set([])],
    ]);
    const errors = auditGraph(edges);
    expect(errors).toEqual([]);
  });

  test('multiple cycles detected', () => {
    const edges = new Map([
      ['a', new Set(['b'])],
      ['b', new Set(['a'])],
      ['c', new Set(['d'])],
      ['d', new Set(['c'])],
    ]);
    const errors = auditGraph(edges);
    expect(errors.length).toBeGreaterThanOrEqual(2);
  });

  test('cycle path contains all nodes in cycle', () => {
    const edges = new Map([
      ['x', new Set(['y'])],
      ['y', new Set(['z'])],
      ['z', new Set(['x'])],
    ]);
    const errors = auditGraph(edges);
    expect(errors.length).toBeGreaterThan(0);
    const path = errors[0];
    expect(path).toContain('x');
    expect(path).toContain('y');
    expect(path).toContain('z');
  });
});
