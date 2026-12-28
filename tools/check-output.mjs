// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
import { globSync } from 'node:fs';
import { posix, resolve } from 'node:path';
import { auditImports } from './check-imports.mjs';
import { checkPackage } from './check-package.mjs';
import { read } from './workspace.mjs';

export function checkDistribution(pkg, layers) {
  const cwd = resolve(pkg.dir, 'dist');
  const files = globSync('**/*.{js,cjs,mjs,d.ts,d.cts,d.mts}', { cwd }).sort();
  if (!files.length) return ['No built files for ' + pkg.name];
  return checkOutput(pkg, layers, files.map(file => [file, read(resolve(cwd, file))]));
}

// Paths are relative to dist. A bundler can introduce imports in runtime code
// or declarations that never appeared in the source dependency graph.
export function checkOutput(pkg, layers, files) {
  const diagnostics = [];
  const external = [];
  for (const [file, source] of files) {
    const { imports, errors } = auditImports(source, pkg.name + '/dist/' + file);
    diagnostics.push(...errors);
    for (const spec of imports) {
      const path = spec.replaceAll('\\', '/');
      if (!/^\.{1,2}(?:\/|$)/.test(path)) {
        external.push(spec);
        continue;
      }
      const dir = posix.dirname(file.replaceAll('\\', '/'));
      const target = posix.join(dir, path);
      if (target === '..' || target.startsWith('../')) {
        diagnostics.push(pkg.name + ': import outside dist in ' + file + ': ' + spec);
      }
    }
  }
  // Type-only imports can disappear during compilation. The source check
  // remains responsible for identifying unused dependencies.
  return diagnostics.concat(checkPackage(pkg, external, layers, { checkUnused: false }));
}
