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


// A Rust crate with no TypeScript package in this repository must be recorded in exactly one of the two registries
// below, and this tool refuses every other shape: a crate recorded in both, a record that points at no crate of this
// workspace, a record kept after its package appears, and a twin-less crate that is recorded in neither. The two maps
// are the single source of truth: the refusal below and the CATALOG.md table below both read the one classification
// these maps produce (twinState), so the report can never print a reason the tool does not hold.
//
// pendingTwins - the twin is coming. The kit already publishes the spec/<kit>/vectors/*.json its twin will replay,
// and the recorded reason is the only text that table may print. Landing packages/<kit> deletes the entry in the
// same pull request, because a crate that has a twin must not stay listed here.
const pendingTwins = new Map([
  ['ever-keys', 'Rust-only this wave: no product verifies a compact JWS in TypeScript yet. @ever-co/keys lands, replaying spec/keys/vectors/keys.json, when one does.'],
  ['ever-webhooks', 'Rust-only this wave: no product registers or delivers webhooks in TypeScript yet. @ever-co/webhooks lands, replaying spec/webhooks/vectors/targets.json, when one does.'],
]);


function collectRuntimeDeps(pkg) {
  return [['dependencies', ''], ['optionalDependencies', ' (optional)'], ['peerDependencies', ' (peer)']]
    .flatMap(([group, suffix]) => Object.entries(pkg[group] ?? {}).map(([name, version]) =>
      name + '@' + version + suffix)).sort().join(', ') || 'None';
}


// rustOnly - the TypeScript half lives elsewhere, on purpose, so there is no twin to wait for and these kits never
// appear in the pendingTwins table. An entry is policy, not a convenience: it is deleted in the same pull request
// that adds packages/<kit>, and this tool fails the moment that package appears, the moment the kit publishes
// spec/<kit>/vectors/*.json, or the dated authority line in spec/<kit>/README.md stops naming a real package.
// Each entry names the package that owns the TypeScript half and the path:line of the code that owns it. The three
// kits below qualify on evidence, not on taste: each is a member of Cargo.toml, no packages/<kit> exists in this
// repository, no spec/<kit>/vectors/*.json is published here, and spec/<kit>/README.md carries the dated
// "## TypeScript twin" decision naming the authority package and the path:line that owns the TypeScript half.
const rustOnly = new Map([
  ['ever-lease', { authority: '@ever-co/advisory-lock', code: 'packages/advisory-lock/src/index.ts:309' }],
  ['ever-mutation-budget', { authority: 'ever-co/modules/@ever-co/nestjs-migrations', code: 'packages/nestjs-migrations/src/index.ts:43' }],
  ['ever-migration-ownership', { authority: 'ever-co/modules/@ever-co/nestjs-migrations', code: 'packages/nestjs-migrations/src/index.ts:27' }],
]);
const rustOnlyNote = 'No TypeScript twin here, deliberately.';
const codeCitation = /[\w./-]+\.(?:rs|ts|mjs|cjs):\d+/;


// The one classification the whole tool works from. 'twin' - a package of this repository carries the same version;
// 'pendingTwins' - no package yet, the vectors are published, the reason is recorded; 'rustOnly' - no package by
// policy, no vectors here, the contract lives in spec/<kit>/README.md. Anything else is a refusal: never a default,
// never a blank cell in a report.
function twinState(crate, sortedPackages) {
  const name = crate.name.replace(/^ever-/, '');
  const twin = sortedPackages.find(pkg => pkg.name === '@ever-co/' + name);
  const pending = pendingTwins.get(crate.name);
  const exempt = rustOnly.get(crate.name);
  assert(pending === undefined || exempt === undefined,
    crate.name + ' is recorded in both pendingTwins and rustOnly: one crate, one rule');
  if (exempt !== undefined) {
    assert(twin === undefined, crate.name + ' is listed as Rust-only yet packages/' + name + ' exists; delete the entry to publish a twin');
    return { crate, name, state: 'rustOnly', exempt, vectors: 'forbidden' };
  }
  if (pending !== undefined) {
    assert(twin === undefined, '@ever-co/' + name + ' exists: drop it from pendingTwins in tools/catalog.mjs');
    assert(typeof pending === 'string' && pending.trim(), 'pendingTwins records ' + crate.name + ' without a reason to print');
    return { crate, name, state: 'pendingTwins', reason: pending, vectors: 'required' };
  }
  assert(twin !== undefined, 'Missing TypeScript twin for ' + crate.name +
    ': add the package or record it in pendingTwins (the vectors are published and the twin is coming) or in rustOnly (the TypeScript half lives elsewhere)');
  assert.equal(twin.version, crate.version, 'Mismatched TypeScript twin version for ' + crate.name);
  return { crate, name, state: 'twin', vectors: 'required' };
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
  const crateNames = new Set(crates.map(c => c.name));
  // The other half of the same rule: a record no crate needs is an exemption that outlived the crate it excused.
  for (const recorded of pendingTwins.keys()) assert(crateNames.has(recorded),
    'pendingTwins records ' + recorded + ', which is not a crate of this workspace: delete the entry');
  for (const recorded of rustOnly.keys()) assert(crateNames.has(recorded),
    'rustOnly records ' + recorded + ', which is not a crate of this workspace: delete the entry');
  for (const crate of crates) {
    const dir = relative(process.cwd(), dirname(crate.manifest_path)).split(sep).join('/');
    const name = crate.name.replace(/^ever-/, '');
    assert.equal(dir, 'crates/' + name);
    assert.deepEqual(crate.publish, [], 'Crates must remain private');
    assert.equal(crate.license, 'Apache-2.0');
    assert(crate.description?.trim());
    assert.match(crate.name, /^ever-[a-z][a-z0-9-]*$/);
    for (const file of ['README.md', 'CHANGELOG.md', 'src/lib.rs']) assert(existsSync(join(dir, file)), file);
    const state = twinState(crate, sortedPackages);
    if (state.state === 'rustOnly') {
      const contract = 'spec/' + name + '/README.md';
      assert(globSync('spec/' + name + '/vectors/*.json').length === 0,
        crate.name + ' is listed as Rust-only yet published vectors exist; delete the entry to publish a twin');
      const local = sortedPackages.some(pkg => pkg.name === state.exempt.authority);
      assert(local || state.exempt.authority.startsWith('ever-co/'), crate.name + ' names authority ' + state.exempt.authority +
        ', which is neither a package of this repository nor an explicit ever-co/<repo>/… one');
      assert(codeCitation.test(state.exempt.code),
        crate.name + ' must cite the path:line that owns its TypeScript half, not ' + state.exempt.code);
      assert(existsSync(contract), 'Rust-only crate ' + crate.name + ' must publish ' + contract);
      const lines = read(contract).split('\n');
      const heading = lines.indexOf('## TypeScript twin');
      assert(heading >= 0, contract + ' must carry a "## TypeScript twin" section');
      const section = lines.slice(heading + 1).join('\n').split('\n## ')[0];
      assert(section.includes(rustOnlyNote), contract + ' must state "' + rustOnlyNote + '" under "## TypeScript twin"');
      assert(section.includes(state.exempt.authority),
        contract + ' "## TypeScript twin" must name the authority package ' + state.exempt.authority);
      assert(/\d{4}-\d{2}-\d{2}/.test(section), contract + ' "## TypeScript twin" must carry the date of that decision');
      assert(section.includes(state.exempt.code), contract + ' "## TypeScript twin" must cite ' + state.exempt.code +
        ', the path:line this tool records as owning the TypeScript half');
    } else {
      assert(globSync('spec/' + name + '/vectors/*.json').length > 0, 'No spec/' + name +
        '/vectors/*.json published for ' + crate.name + ': a twin and a pending twin both replay published vectors');
    }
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
      const keyRegistry = crate.name === 'ever-advisory-lock' && dep.name === 'serde_json';
      assert((allowed.has(dep.name) || cursorCodec || slugTables || storageCodec || webhookMac || otp || logFilter || document || urlParser || keyCrypto || keyRegistry || retry || calendar || grammar || rules || archive || signedDocument) && dep.kind === null, 'Unexpected dependency ' + dep.name);
      return dep.name + '@' + dep.req;
    }).sort().join(', ') || 'None';
    content += '| [' + crate.name + '](' + dir + '/README.md) | ' + crate.version +
      ' | ' + escapeMarkdown(crate.description) + ' | ' + escapeMarkdown(deps) + ' |\n';
  }
  // The table prints one row per 'pendingTwins' crate and only from the classification, so there is no crate whose
  // reason can come out empty: 'rustOnly' kits have no twin to wait for and belong to spec/<kit>/README.md instead.
  const waiting = crates.map(crate => twinState(crate, sortedPackages)).filter(state => state.state === 'pendingTwins');
  if (waiting.length) {
    content += '\n## Rust crates without a TypeScript twin\n\n';
    content += '| Crate | Why the twin is not here yet |\n| --- | --- |\n';
    for (const state of waiting) {
      content += '| [' + state.crate.name + '](crates/' + state.name + '/README.md) | ' +
        escapeMarkdown(state.reason) + ' |\n';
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
