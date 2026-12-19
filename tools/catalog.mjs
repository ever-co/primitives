// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
import { existsSync, globSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, sep } from 'node:path';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
import { packages, read } from './workspace.mjs';

function escapeMarkdown(text) {
  if (text === null || text === undefined) return '';
  return String(text).replace(/\|/g, '\\|').replace(/\r?\n/g, ' ');
}


// A Rust crate may land before its TypeScript twin. The gap has to be recorded here, with the reason,
// because the twin check below still refuses a crate that is not listed and refuses a listed crate as
// soon as its package exists.
const pendingTwins = new Map([
  ['keys', 'Rust-only this wave: no product verifies a compact JWS in TypeScript yet. @ever-co/keys lands, replaying spec/keys/vectors/keys.json, when one does.'],
  ['webhooks', 'Rust-only this wave: no product registers or delivers webhooks in TypeScript yet. @ever-co/webhooks lands, replaying spec/webhooks/vectors/targets.json, when one does.'],
]);

function collectRuntimeDeps(pkg) {
  return [['dependencies', ''], ['optionalDependencies', ' (optional)'], ['peerDependencies', ' (peer)']]
    .flatMap(([group, suffix]) => Object.entries(pkg[group] ?? {}).map(([name, version]) =>
      name + '@' + version + suffix)).sort().join(', ') || 'None';
}

function generateCatalogContent(packages) {
  const sortedPackages = [...packages].sort((a, b) => a.name.localeCompare(b.name, 'en'));

  let content = '# Package Catalog\n\n';
  content += '| Package | Version | Description | Runtime dependencies |\n';
  content += '| --- | --- | --- | --- |\n';

  for (const pkg of sortedPackages) {
    const nameLink = `[${escapeMarkdown(pkg.name)}](${pkg.readmeRelPath})`;
    const version = escapeMarkdown(pkg.version);
    const description = escapeMarkdown(pkg.description);
    const deps = escapeMarkdown(collectRuntimeDeps(pkg));

    content += `| ${nameLink} | ${version} | ${description} | ${deps} |\n`;
  }

  const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--locked', '--no-deps'], {
    encoding: 'utf8',
  }));
  content += '\n## Rust crates\n\n';
  content += '| Crate | Version | Description | Runtime dependencies |\n| --- | --- | --- | --- |\n';
  const crates = metadata.packages.sort((a, b) => a.name.localeCompare(b.name, 'en'));
  const allowed = new Set(['serde', 'num-bigint', ...crates.map(c => c.name)]);
  for (const crate of crates) {
    const dir = relative(process.cwd(), dirname(crate.manifest_path)).split(sep).join('/');
    const name = crate.name.replace(/^ever-/, '');
    assert.equal(dir, 'crates/' + name);
    assert.deepEqual(crate.publish, [], 'Crates must remain private');
    assert.equal(crate.license, 'Apache-2.0');
    assert(crate.description?.trim());
    assert.match(crate.name, /^ever-[a-z][a-z0-9-]*$/);
    for (const file of ['README.md', 'CHANGELOG.md', 'src/lib.rs']) assert(existsSync(join(dir, file)), file);
    const twin = sortedPackages.find(pkg => pkg.name === '@ever-co/' + name);
    if (twin) {
      assert.equal(twin.version, crate.version, 'Mismatched TypeScript twin version for ' + crate.name);
      assert(!pendingTwins.has(name), '@ever-co/' + name + ' exists: drop it from pendingTwins in tools/catalog.mjs');
    } else {
      assert(pendingTwins.has(name), 'Missing TypeScript twin for ' + crate.name + ': add the package or record it in pendingTwins');
    }
    assert(globSync('spec/' + name + '/vectors/*.json').length > 0);
    const deps = crate.dependencies.filter(dep => dep.kind !== 'dev').map(dep => {
      const cursorCodec = crate.name === 'ever-pagination' && ['base64', 'serde_json'].includes(dep.name);
      const slugTables = crate.name === 'ever-slug' && dep.name === 'unicode-normalization';
      const storageCodec = crate.name === 'ever-crypto-envelope' && ['aes-gcm', 'base64'].includes(dep.name);
      const webhookMac = crate.name === 'ever-webhook-signature' && ['hmac', 'sha2'].includes(dep.name);
      const otp = crate.name === 'ever-otp' && ['ctutils', 'data-encoding', 'hmac', 'sha1', 'sha2', 'zeroize'].includes(dep.name);
      const logFilter = crate.name === 'ever-redaction' && ['serde_json', 'regex', 'unicode-normalization'].includes(dep.name);
      const document = (crate.name === 'ever-app-spec' && ['serde_json', 'regex', 'sha2'].includes(dep.name))
        || (crate.name === 'ever-app-capability' && dep.name === 'serde_json');
      const urlParser = ['ever-outbound-guard', 'ever-webhooks'].includes(crate.name) && dep.name === 'url';
      const keyCrypto = crate.name === 'ever-keys' && ['base64', 'ed25519-dalek', 'serde_json', 'sha2'].includes(dep.name);
      const retry = crate.name === 'ever-idempotency' && ['serde_json', 'ryu-js', 'sha2', 'time', 'url'].includes(dep.name);
      const calendar = (crate.name === 'ever-schedule' && ['jiff', 'jiff-tzdb'].includes(dep.name))
        || (crate.name === 'ever-recurrence' && dep.name === 'time');
      const signedDocument = crate.name === 'ever-app-policy' && ['serde_json', 'sha2'].includes(dep.name);
      const archive = crate.name === 'ever-app-package' && ['serde_json', 'ryu-js', 'sha2', 'unicode-normalization'].includes(dep.name);
      const grammar = crate.name === 'ever-regex-safety' && ['oxc_allocator', 'oxc_regular_expression'].includes(dep.name);
      const rules = ['ever-rules', 'ever-formula', 'ever-query'].includes(crate.name) && ['serde_json', 'ryu-js', 'time'].includes(dep.name);
      assert((allowed.has(dep.name) || cursorCodec || slugTables || storageCodec || webhookMac || otp || logFilter || document || urlParser || keyCrypto || retry || calendar || grammar || rules || archive || signedDocument) && dep.kind === null, 'Unexpected dependency ' + dep.name);
      return dep.name + '@' + dep.req;
    }).sort().join(', ') || 'None';
    content += '| [' + crate.name + '](' + dir + '/README.md) | ' + crate.version +
      ' | ' + escapeMarkdown(crate.description) + ' | ' + escapeMarkdown(deps) + ' |\n';
  }
  const pending = crates.filter(crate => !sortedPackages.some(pkg => pkg.name === '@ever-co/' + crate.name.replace(/^ever-/, '')));
  if (pending.length) {
    content += '\n## Rust crates without a TypeScript twin\n\n';
    content += '| Crate | Why the twin is not here yet |\n| --- | --- |\n';
    for (const crate of pending) {
      content += '| [' + crate.name + '](crates/' + crate.name.replace(/^ever-/, '') + '/README.md) | ' +
        escapeMarkdown(pendingTwins.get(crate.name.replace(/^ever-/, ''))) + ' |\n';
    }
  }
  return content;
}


function apiReport(dir) {
  const declarations = globSync('dist/**/*.d.{ts,cts,mts}', { cwd: dir }).map(f => f.replaceAll('\\', '/')).sort();
  if (!declarations.length) throw new Error('Missing built declarations in ' + dir);
  return '# API report\n' + declarations.map(file =>
    '\n## ' + file + '\n\n```ts\n' + read(join(dir, file)).trimEnd() + '\n```\n'
  ).join('');
}

const all = packages();
const reports = [['CATALOG.md', generateCatalogContent(all)], ...all.map(pkg =>
  [join(pkg.dir, 'api.md'), apiReport(pkg.dir)])];
for (const [file, content] of reports) {
  if (process.argv.includes('--write')) writeFileSync(file, content);
  else if (!existsSync(file) || read(file) !== content) {
    console.error('Outdated report:', file, '– run pnpm reports after building');
    process.exitCode = 1;
  }
}
