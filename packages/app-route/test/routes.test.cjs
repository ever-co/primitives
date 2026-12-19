// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const {
  isPublicRoutePath, normalizeHost, normalizePath, normalizeReturnPath, routePath,
} = require('../dist/index.cjs');
const hosts = require('../../../spec/app-route/vectors/hosts.json');
const { paths, returnPaths } = require('../../../spec/app-route/vectors/paths.json');
const { publicPaths, requests, rules } = require('../../../spec/app-route/vectors/routes.json');

test.each(hosts)('host: $note', ({ raw, host }) => {
  expect(normalizeHost(raw)).toBe(host);
  if (host !== null) expect(normalizeHost(host)).toBe(host);
});

test.each(paths)('path: $note', ({ raw, path }) => {
  const decision = normalizePath(raw);
  expect(decision).toEqual(path === null ? { ok: false, code: 'bad_path' } : { ok: true, path });
  expect(Object.isFrozen(decision)).toBe(true);
  if (path !== null) expect(normalizePath(path)).toEqual(decision);
});

test.each(returnPaths)('return path %#', ({ raw, path }) => {
  expect(normalizeReturnPath(raw)).toBe(path);
});

test.each(publicPaths)('public route $path', ({ path, valid }) => {
  expect(isPublicRoutePath(path)).toBe(valid);
});

test.each(requests)('request: $note', ({ raw, method, kind, path, tokenOnly = false }) => {
  const decision = routePath(raw, method, rules);
  expect(decision).toEqual(kind ? { ok: true, path, kind, tokenOnly } : { ok: false, code: 'bad_path' });
  expect(Object.isFrozen(decision)).toBe(true);
});

test('values that are no text are refused', () => {
  for (const bad of [undefined, null, 1, {}, ['/a']]) {
    expect(normalizeHost(bad)).toBeNull();
    expect(normalizePath(bad).ok).toBe(false);
    expect(normalizeReturnPath(bad)).toBeNull();
    expect(isPublicRoutePath(bad)).toBe(false);
    expect(routePath(bad, 'GET').ok).toBe(false);
  }
  expect(routePath('/a', 'GET')).toEqual({ ok: true, path: '/a', kind: 'private', tokenOnly: false });
});

test('a public route names the same segments for every reader', () => {
  let accepted = 0;
  function visit(route, depth) {
    if (isPublicRoutePath(route)) {
      accepted++;
      const base = route.replace(/\/\*?$/, '');
      const lenient = decodeURIComponent(base).split('/').map(segment => segment.split(';')[0]).filter(Boolean);
      expect('/' + lenient.join('/')).toBe(decodeURIComponent(base));
    }
    if (depth) for (const piece of ['/', '*', ';', '%3B', '%2F', '.', 'a', '%20']) visit(route + piece, depth - 1);
  }
  visit('/', 5);
  expect(accepted).toBeGreaterThan(200);
});

// Every path of up to five of these pieces. The pieces are those that readers of a path disagree about.
test('an accepted path is stable, stays below the root and hides nothing from a second decoding', () => {
  const pieces = ['/', '.', '..', 'a', '%2e', '%2F', '%25', '41', '%34', ';', '%3b', '%5c', '\\'];
  let accepted = 0;
  function visit(raw, depth) {
    const decision = normalizePath(raw);
    if (decision.ok) {
      accepted++;
      const { path } = decision;
      expect(normalizePath(path)).toEqual(decision);
      const twice = decodeURIComponent(decodeURIComponent(path.replace(/%25(?![0-9A-F]{2})/g, '%2525')));
      if (/[\\\0]/.test(twice) || path.split(/\/|%2F/).some(part => /^\.\.?(?:;|%3B|$)/.test(part))) {
        throw new Error('Accepted ' + raw);
      }
      // A URL parser resolves dot segments itself. It must find nothing left to do.
      expect(new URL('https://a.example' + path).pathname.replaceAll('%5E', '^')).toBe(path);
    }
    if (depth) for (const piece of pieces) visit(raw + piece, depth - 1);
  }
  visit('/', 4);
  expect(accepted).toBeGreaterThan(5000);
});
