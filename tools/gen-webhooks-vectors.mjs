// Provenance of spec/webhooks/vectors/targets.json.
//
//   * Address judgement: every address is taken from a published range, never invented here. Where the
//     address is already a row of the agreed `primitives/spec/outbound-guard/vectors/targets.json`
//     (family 4 or 6 public, null refused) that row is quoted; otherwise the range is written out with
//     its citation (RFC 1918, RFC 6761, RFC 4291, RFC 6052, IANA special-purpose registries).
//   * URL shape: the host the resolver will be asked for and the port are read off Node's WHATWG URL
//     parser, the same standard the TypeScript twin parses with.
//   * The step rules (which rule is checked first, what the door admits) are the ones written in
//     spec/webhooks/README.md.
// No expected value comes from the Rust crate under test.
//
// Run from the lane folder:  node tools/gen-webhooks-vectors.mjs

import { readFileSync, writeFileSync } from 'node:fs';

const SHARED = JSON.parse(
  readFileSync(
    // The sibling spec folder of this repo: spec/outbound-guard/vectors/targets.json.
    new URL('../spec/outbound-guard/vectors/targets.json', import.meta.url),
    'utf8',
  ),
);
const SHARED_SOURCE = 'spec/outbound-guard/vectors/targets.json';

// Addresses the webhook contract judges that no row of the shared table spells out, each with the
// published range it comes from.
// `public` is the judgement: whether the address may be dialed as a public endpoint target. Every
// basis names a published range.
const PUBLISHED = new Map([
  ['10.0.0.5', { public: false, basis: 'RFC 1918 10.0.0.0/8' }],
  ['192.168.1.1', { public: false, basis: 'RFC 1918 192.168.0.0/16' }],
  ['127.1.2.3', { public: false, basis: 'RFC 6761 127.0.0.0/8 (loopback)' }],
  [
    '::7f00:1',
    {
      public: false,
      basis: 'RFC 4291 IPv4-compatible IPv6 ::/96, deprecated: the 127.0.0.1 it carries is loopback',
    },
  ],
  [
    '::ffff:0:7f00:1',
    {
      public: false,
      basis:
        'RFC 6052 IPv4-translated IPv6 (::ffff:0:0/96) carrying 127.0.0.1: loopback, admitted only through the development door, as the platform already treats it (crates/webhooks/src/address.rs:92-96)',
    },
  ],
  [
    '::808:808',
    {
      public: false,
      basis:
        'RFC 4291 IPv4-compatible IPv6 ::/96 carrying a PUBLIC IPv4: ever-outbound-guard refuses the prefix, the platform rule it replaces allows it',
    },
  ],
]);

// The loopback set the development door admits (spec/webhooks/README.md).
const LOOPBACK = [
  '127.0.0.1',
  '127.1.2.3',
  '::1',
  '::7f00:1',
  '::ffff:127.0.0.1',
  '::ffff:7f00:1',
  '::ffff:0:7f00:1',
];
const isLoopback = (literal) => LOOPBACK.includes(literal);

const DEFAULT_PORT = { https: 443, http: 80 };
const MAX_URL_LEN = 2048;
const ENDPOINT_PORTS = [443, 8443];

const isDottedQuad = (host) => {
  const parts = host.split('.');
  return parts.length === 4 && parts.every((part) => /^[0-9]+$/.test(part));
};

function shape(url) {
  let parsed;
  try {
    parsed = new URL(url);
  } catch {
    return { parseError: true };
  }
  const scheme = parsed.protocol.replace(':', '');
  const host = parsed.hostname;
  const isLiteral = host.startsWith('[') || isDottedQuad(host) || /^[0-9]+$/.test(host);
  return {
    scheme,
    host,
    literal: host.startsWith('[') ? host.slice(1, -1) : host,
    isLiteral,
    port: parsed.port === '' ? (DEFAULT_PORT[scheme] ?? null) : Number(parsed.port),
    credentials: parsed.username !== '' || parsed.password !== '',
    fragment: parsed.hash !== '',
  };
}

// Whether an address may be dialed as a public webhook target, and the published range that says so.
function judgement(literal) {
  const shared = SHARED.addresses.find((row) => row.address === literal);
  if (shared) return { public: shared.family !== null, basis: SHARED_SOURCE };
  const published = PUBLISHED.get(literal);
  if (published) return published;
  throw new Error(`no published basis recorded for the address ${literal}`);
}
// What the literal IS, which is not the same as whether it may be dialed: a family is 4 or 6.
function familyOf(literal) {
  return literal.includes(':') ? 6 : 4;
}

const targets = [];
function addCase(name, url, { at = 'registration', door = false } = {}) {
  const s = shape(url);
  const row = { name, url, at, door };
  if (s.parseError) {
    row.expectedHost = null;
    row.expectedPort = null;
  } else if (!s.isLiteral) {
    row.expectedHost = s.host;
    row.expectedPort = s.port;
  } else {
    // `family` records what the literal is; whether it is public, loopback or neither is the
    // `basis` and the expected code, never the family.
    const judged = judgement(s.literal);
    row.address = { literal: s.literal, family: familyOf(s.literal), basis: judged.basis };
    if (isLoopback(s.literal)) row.address.loopback = true;
    row.expectedHost = null;
    row.expectedPort = s.port;
  }
  const addressRefused =
    !s.parseError &&
    s.isLiteral &&
    !judgement(s.literal).public &&
    !(door && isLoopback(s.literal));
  const code = s.parseError
    ? 'INVALID_URL'
    : url.length > MAX_URL_LEN
      ? 'URL_TOO_LONG'
      : s.scheme !== 'https' && !(s.scheme === 'http' && door)
        ? 'INSECURE_URL'
        : s.credentials
          ? 'CREDENTIALS'
          : at === 'registration' && s.fragment
            ? 'INVALID_URL'
              : at === 'registration' && !door && !ENDPOINT_PORTS.includes(s.port ?? 0)
              ? 'PORT_NOT_ALLOWED'
              : addressRefused
                ? 'ADDRESS_REFUSED'
                : null;
  targets.push({ ...row, expectedCode: code });
}

const named = 'https://hooks.example.com/';
for (const [name, url, options] of [
  ['a named endpoint on the default port', `${named}orders`, {}],
  ['a named endpoint with the port written out', 'https://hooks.example.com:443/orders', {}],
  ['the second allowed port', 'https://hooks.example.com:8443/orders', {}],
  ['a port an endpoint may not register on', 'https://hooks.example.com:9000/orders', {}],
  ['the same port is allowed at delivery time', 'https://hooks.example.com:9000/orders', { at: 'delivery' }],
  ['plain http is refused outside the door', 'http://hooks.example.com/orders', {}],
  ['plain http to a name is still refused with the door open', 'http://hooks.example.com/orders', { door: true }],
  ['another scheme', 'ftp://hooks.example.com/orders', {}],
  ['user info', 'https://user:pw@hooks.example.com/orders', {}],
  ['an empty password with a user name', 'https://user:@hooks.example.com/orders', {}],
  ['a fragment at registration', 'https://hooks.example.com/orders#top', {}],
  ['the same fragment is part of the URL at delivery', 'https://hooks.example.com/orders#top', { at: 'delivery' }],
  ['not a URL at all', 'not a url', {}],
  ['a scheme-less host', 'hooks.example.com/orders', {}],
  ['an uppercase scheme is normalized', 'HTTPS://hooks.example.com/orders', {}],
  ['a name with a terminal dot', 'https://hooks.example.com./orders', {}],
  ['a non-ASCII name is converted to punycode', 'https://exämple.example/orders', {}],
  ['an internal-use name, judged only when it resolves', 'https://api.internal/orders', {}],
  ['the loopback name, judged only when it resolves', 'https://localhost:8443/orders', {}],
  ['a URL longer than the limit', `${named}${'x'.repeat(2100)}`, {}],
  ['a URL exactly at the limit', `${named}${'y'.repeat(MAX_URL_LEN - named.length)}`, {}],

  ['loopback v4 literal, door closed', 'https://127.0.0.1/orders', {}],
  ['loopback v4 literal, door open', 'http://127.0.0.1:9000/orders', { door: true }],
  ['loopback v4 outside 127.0.0.1, door open', 'http://127.1.2.3/orders', { door: true }],
  ['loopback v4 literal on the default port, door open', 'http://127.0.0.1/orders', { door: true }],
  ['loopback v6 literal, door open', 'http://[::1]:9000/orders', { door: true }],
  ['IPv4-compatible loopback inside IPv6, door open', 'http://[::7f00:1]/orders', { door: true }],
  ['mapped loopback inside IPv6, door open', 'http://[::ffff:127.0.0.1]/orders', { door: true }],
  ['IPv4-translated loopback inside IPv6, door open', 'http://[::ffff:0:7f00:1]/orders', { door: true }],

  ['RFC1918 10/8', 'https://10.255.255.255/orders', {}],
  ['RFC1918 10/8 through the door stays refused', 'http://10.0.0.5:8080/orders', { door: true }],
  ['RFC1918 172.16/12', 'https://172.16.0.0/orders', {}],
  ['the public address just below 172.16/12', 'https://172.15.255.255/orders', {}],
  ['RFC1918 192.168/16', 'https://192.168.1.1/orders', {}],
  ['carrier-grade NAT 100.64/10', 'https://100.64.0.0/orders', {}],
  ['the public address just below 100.64/10', 'https://100.63.255.255/orders', {}],
  ['link-local, the cloud metadata address', 'https://169.254.169.254/latest', {}],
  ['link-local through the door stays refused', 'http://169.254.169.254/latest', { door: true }],
  ['unspecified v4', 'https://0.0.0.0/orders', {}],
  ['broadcast', 'https://255.255.255.255/orders', {}],
  ['multicast v4', 'https://224.0.0.1/orders', {}],
  ['documentation v4', 'https://192.0.2.1/orders', {}],
  ['benchmarking v4', 'https://198.18.0.0/orders', {}],
  ['public v4', 'https://1.1.1.1/orders', {}],
  ['the last public v4 below multicast', 'https://223.255.255.255/orders', {}],

  ['loopback v6, door closed', 'https://[::1]/orders', {}],
  ['unspecified v6', 'https://[::]/orders', {}],
  ['unique local v6', 'https://[fc00::1]/orders', {}],
  ['link-local v6', 'https://[fe80::a]/orders', {}],
  ['link-local v6 through the door stays refused', 'http://[fe80::a]/orders', { door: true }],
  ['documentation v6', 'https://[2001:db8::1]/orders', {}],
  ['multicast v6', 'https://[ff00::1]/orders', {}],
  ['public v6', 'https://[2606:4700:4700::1111]/orders', {}],
  ['public v6 through a mapped literal', 'https://[::ffff:8.8.8.8]/orders', {}],
  ['public 6to4', 'https://[2002:808:808::]/orders', {}],
  ['IPv4-compatible form carrying a public IPv4', 'https://[::8.8.8.8]/orders', {}],
  ['IPv4-translated form carrying a public IPv4', 'https://[::ffff:0:808:808]/orders', {}],
]) {
  addCase(name, url, options ?? {});
}

const headers = [
  { name: 'exact name', headers: [['X-Signature-256', 't=500,v1=ab'], ['X-Delivery-Id', 'del_1']], wanted: 'X-Signature-256', expectedValue: 't=500,v1=ab' },
  { name: 'the wanted name in lower case', headers: [['X-Signature-256', 't=500,v1=ab']], wanted: 'x-signature-256', expectedValue: 't=500,v1=ab' },
  { name: 'the stored name in lower case, as a receiver sees it', headers: [['x-signature-256', 't=500,v1=ab']], wanted: 'X-Signature-256', expectedValue: 't=500,v1=ab' },
  { name: 'mixed case', headers: [['X-SiGnAtUrE-256', 't=500,v1=ab']], wanted: 'x-signature-256', expectedValue: 't=500,v1=ab' },
  { name: 'the first of several copies wins', headers: [['x-signature-256', 'first'], ['X-SIGNATURE-256', 'second']], wanted: 'X-Signature-256', expectedValue: 'first' },
  { name: 'the delivery id is looked up the same way', headers: [['x-delivery-id', 'del_1'], ['X-Signature-256', 't=500,v1=ab']], wanted: 'X-Delivery-Id', expectedValue: 'del_1' },
  { name: 'no such field', headers: [['X-Delivery-Id', 'del_1']], wanted: 'x-signature-256', expectedValue: null },
  { name: 'an empty field list', headers: [], wanted: 'x-signature-256', expectedValue: null },
  { name: 'a name with surrounding space is a different name', headers: [[' x-signature-256', 'padded'], ['x-signature-256', 'plain']], wanted: 'x-signature-256', expectedValue: 'plain' },
  { name: 'case folding is ASCII only', headers: [['X-ſIGNATURE-256', 'long-s']], wanted: 'x-signature-256', expectedValue: null },
  { name: 'a Turkish dotted capital I is not folded', headers: [['X-İ-SIGNATURE', 'dotted']], wanted: 'x-i-signature', expectedValue: null },
];

const approved = targets.filter((row) => row.expectedCode === null).length;
const out = {
  provenance:
    'Address judgements quote either a row of spec/outbound-guard/vectors/targets.json or the published range named in the basis field; host and port are what Node WHATWG URL reports for the URL. The step rules are those of spec/webhooks/README.md. No expected value comes from the Rust crate.',
  loopbackNames: LOOPBACK,
  targets,
  headers,
};

writeFileSync(
  new URL('../spec/webhooks/vectors/targets.json', import.meta.url),
  `${JSON.stringify(out, null, 2)}\n`,
);
process.stdout.write(
  `wrote spec/webhooks/vectors/targets.json: ${targets.length} target cases (${approved} approved), ${headers.length} header cases\n`,
);
