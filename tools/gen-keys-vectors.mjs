// Provenance of spec/keys/vectors/keys.json.
//
// Where each expected value comes from:
//   * RFC 8037 Appendix A.1-A.5 — the published Ed25519 key, JWK thumbprint and the published
//     compact JWS with its signature. Quoted verbatim into the file; nothing here computes them.
//   * Node/OpenSSL (`node:crypto`: Ed25519 sign/verify, SHA-256) applying the rules written in
//     spec/keys/README.md, for the values the RFC does not publish.
// No expected value comes from the Rust crate under test; the Rust conformance test has to reproduce
// them, which is what makes the file a cross-implementation check.
//
// Run from the lane folder:  node tools/gen-keys-vectors.mjs

import { createHash, createPrivateKey, createPublicKey, sign, verify } from 'node:crypto';
import { writeFileSync } from 'node:fs';

const PKCS8_ED25519 = Buffer.from('302e020100300506032b657004220420', 'hex');
// RFC 8037 Appendix A.1 to A.5, byte dumps copied from the RFC text (line breaks removed).
const rfcBytes = (dump) => Buffer.from(dump.replace(/\s+/g, ''), 'hex');
const RFC_SEED_HEX = '9d 61 b1 9d ef fd 5a 60 ba 84 4a f4 92 ec 2c c4 '
  + '44 49 c5 69 7b 32 69 19 70 3b ac 03 1c ae 7f 60';
const RFC_SIGNATURE_HEX = '86 0c 98 d2 29 7f 30 60 a3 3f 42 73 96 72 d6 1b '
  + '53 cf 3a de fe d3 d3 c6 72 f3 20 dc 02 1b 41 1e '
  + '9d 59 b8 62 8d c3 51 e2 48 b8 8b 29 46 8e 0e 41 '
  + '85 5b 0f b7 d8 3b b1 5b e9 02 bf cc b8 cd 0a 02';
const RFC = {
  seedHex: RFC_SEED_HEX,
  x: '11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo',
  thumbprint: 'kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k',
  thumbprintSha256Hex: '90facafea9b1556698540f70c0117a22ea37bd5cf3ed3c47093c1707282b4b89',
  headerJson: '{"alg":"EdDSA"}',
  payloadText: 'Example of Ed25519 signing',
  payloadB64: 'RXhhbXBsZSBvZiBFZDI1NTE5IHNpZ25pbmc',
  signingInput: 'eyJhbGciOiJFZERTQSJ9.RXhhbXBsZSBvZiBFZDI1NTE5IHNpZ25pbmc',
  signatureHex: RFC_SIGNATURE_HEX.replace(/\s+/g, ''),
  signatureB64:
    'hgyY0il_MGCjP0JzlnLWG1PPOt7-09PGcvMg3AIbQR6dWbhijcNR4ki4iylGjg5BhVsPt9g7sVvpAr_MuM0KAg',
  token:
    'eyJhbGciOiJFZERTQSJ9.RXhhbXBsZSBvZiBFZDI1NTE5IHNpZ25pbmc' +
    '.hgyY0il_MGCjP0JzlnLWG1PPOt7-09PGcvMg3AIbQR6dWbhijcNR4ki4iylGjg5BhVsPt9g7sVvpAr_MuM0KAg',
};

const b64url = (bytes) =>
  Buffer.from(bytes).toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
const b64std = (bytes) => Buffer.from(bytes).toString('base64');
const sha256 = (bytes) => createHash('sha256').update(Buffer.from(bytes)).digest();

const privateKeyFromSeed = (seed) =>
  createPrivateKey({
    key: Buffer.concat([PKCS8_ED25519, Buffer.from(seed)]),
    format: 'der',
    type: 'pkcs8',
  });
const publicBytes = (publicKey) => {
  const der = publicKey.export({ format: 'der', type: 'spki' });
  return Uint8Array.from(der.subarray(der.length - 32));
};
const kidOf = (bytes) => b64url(sha256(bytes).subarray(0, 16));

// Canonical JSON of a JWS part: members in lexicographic UTF-8 byte order, no white space
// (spec/keys/README.md). An independent implementation of the rule, not of Rust's serde.
function canonical(value) {
  if (Array.isArray(value)) return `[${value.map(canonical).join(',')}]`;
  if (value === null || typeof value !== 'object') return JSON.stringify(value);
  const names = Object.keys(value).sort((a, b) => Buffer.from(a, 'utf8').compare(Buffer.from(b, 'utf8')));
  return `{${names.map((name) => `${JSON.stringify(name)}:${canonical(value[name])}`).join(',')}}`;
}

const keys = [];
function addKey(name, seed) {
  const privateKey = privateKeyFromSeed(seed);
  const publicKey = createPublicKey(privateKey);
  const raw = publicBytes(publicKey);
  const entry = {
    name,
    seedB64: b64std(seed),
    publicKeyX: b64url(raw),
    kid: kidOf(raw),
    thumbprint: b64url(sha256(`{"crv":"Ed25519","kty":"OKP","x":"${b64url(raw)}"}`)),
    privateKey,
    publicKey,
  };
  keys.push(entry);
  return entry;
}

const seedKey = addKey('seed-00-1f', Uint8Array.from(Array.from({ length: 32 }, (_, i) => i)));
const otherKey = addKey('seed-07', Uint8Array.from(Array.from({ length: 32 }, () => 7)));
const ffKey = addKey('seed-ff', Uint8Array.from(Array.from({ length: 32 }, () => 0xff)));
const rfcKey = addKey('rfc8037-a1', Uint8Array.from(rfcBytes(RFC_SEED_HEX)));
if (rfcKey.publicKeyX !== RFC.x) {
  throw new Error(`the RFC 8037 seed does not carry the RFC's public key: ${rfcKey.publicKeyX}`);
}
if (rfcKey.thumbprint !== RFC.thumbprint) {
  throw new Error(`the thumbprint rule does not reproduce RFC 8037 A.3: ${rfcKey.thumbprint}`);
}

// --- the published RFC 8037 material, checked against Node's own curve ------------------------
const rfcSignature = rfcBytes(RFC_SIGNATURE_HEX);
const rfcValid = verify(null, Buffer.from(RFC.signingInput, 'utf8'), rfcKey.publicKey, rfcSignature);
if (!rfcValid) throw new Error('Node could not verify the RFC 8037 signature');
if (b64url(rfcSignature) !== RFC.signatureB64) throw new Error('RFC signature base64url mismatch');
if (b64url(Buffer.from(RFC.payloadText, 'utf8')) !== RFC.payloadB64) {
  throw new Error('RFC payload base64url mismatch');
}
if (b64url(sha256(`{"crv":"Ed25519","kty":"OKP","x":"${RFC.x}"}`)) !== RFC.thumbprint) {
  throw new Error('RFC thumbprint mismatch');
}

// --- raw signatures over bytes ---------------------------------------------------------------
const signatures = [
  {
    name: 'RFC 8037 A.4/A.5: the published signing input and signature',
    source: 'RFC 8037',
    key: rfcKey.name,
    message: RFC.signingInput,
    signatureB64: RFC.signatureB64,
    valid: true,
  },
];
for (const [name, key, message] of [
  ['signs "payload"', seedKey, 'payload'],
  ['signs an empty message', seedKey, ''],
  ['signs UTF-8 text with a newline', seedKey, 'two lines\nwith a newline and é'],
  ['signs with the all-0xff seed (its base64 carries /)', ffKey, 'payload'],
]) {
  const body = Buffer.from(message, 'utf8');
  const raw = sign(null, body, key.privateKey);
  if (!verify(null, body, key.publicKey, raw)) throw new Error(`Node cannot verify itself: ${name}`);
  signatures.push({ name, source: 'node:crypto', key: key.name, message, signatureB64: b64url(raw), valid: true });
}
{
  // A tampered message under the same signature: verification must fail.
  const body = Buffer.from('payload', 'utf8');
  const raw = sign(null, body, seedKey.privateKey);
  signatures.push({
    name: 'tampered message under the "payload" signature',
    source: 'node:crypto',
    key: seedKey.name,
    message: 'tampered',
    signatureB64: b64url(raw),
    valid: false,
  });
}

// --- compact JWS -------------------------------------------------------------------------------
function buildToken(key, kid, typ, claims) {
  const headerJson = canonical({ alg: 'EdDSA', kid, ...(typ === null ? {} : { typ }) });
  const payloadJson = canonical(claims);
  const signingInput = `${b64url(headerJson)}.${b64url(payloadJson)}`;
  const signature = b64url(sign(null, Buffer.from(signingInput, 'utf8'), key.privateKey));
  return { headerJson, payloadJson, signingInput, token: `${signingInput}.${signature}` };
}

const jws = [];
function addJws(name, { key, claims, typ = 'doc+jwt', verifyKey, verifyKid, verifyTyp, expectedCode }) {
  const built = buildToken(key, key.kid, typ, claims);
  const chosen = verifyKey ?? key;
  const kid = verifyKid ?? key.kid;
  const typWanted = verifyTyp === undefined ? typ : verifyTyp;
  const signature = Buffer.from(built.token.split('.')[2], 'base64url');
  const cryptoValid = verify(null, Buffer.from(built.signingInput, 'utf8'), chosen.publicKey, signature);
  jws.push({
    name,
    key: key.name,
    token: built.token,
    headerJson: built.headerJson,
    payloadJson: built.payloadJson,
    signingInput: built.signingInput,
    claims,
    verifyKey: chosen.name,
    verifyKid: kid,
    verifyTyp: typWanted,
    signatureVerifies: cryptoValid,
    expectedCode: expectedCode ?? (cryptoValid ? null : 'JWS_INVALID_SIGNATURE'),
    signRoundTrip: true,
  });
}

addJws('verifies under its own kid and typ', {
  key: seedKey,
  claims: { aud: 'audience', iat: 1_700_000_000, iss: 'https://issuer.example', sub: 'subject' },
});
addJws('members are serialized in sorted order, not insertion order', {
  key: seedKey,
  claims: { sub: 'subject', iss: 'https://issuer.example', aud: 'audience' },
});
addJws('no typ member at all (the empty-AAD form of a compact JWS)', {
  key: seedKey,
  typ: null,
  claims: { a: 1 },
  verifyTyp: null,
});
addJws('claim text carries JSON escapes', {
  key: seedKey,
  claims: {
    backslash: 'a\\b',
    control: `a${String.fromCharCode(1)}b`,
    empty: '',
    newline: 'a\nb',
    quote: 'a"b',
    tab: 'a\tb',
    text: 'a\nb"c\\d',
    unicode: 'héllo — 世界',
    zero: 0,
  },
});
addJws('signed with the RFC 8037 key', { key: rfcKey, claims: { a: 1 } });
addJws('wrong kid in the verify call', {
  key: seedKey,
  claims: { a: 1 },
  verifyKid: 'another-kid',
  expectedCode: 'JWS_UNEXPECTED_KID',
});
addJws('wrong typ in the verify call', {
  key: seedKey,
  claims: { a: 1 },
  verifyTyp: 'other+jwt',
  expectedCode: 'JWS_UNEXPECTED_TYPE',
});
addJws('the caller expects a typ the document does not carry', {
  key: seedKey,
  typ: null,
  claims: { a: 1 },
  verifyTyp: 'doc+jwt',
  expectedCode: 'JWS_UNEXPECTED_TYPE',
});
addJws('signed by one key, verified under another', {
  key: seedKey,
  claims: { a: 1 },
  verifyKey: otherKey,
  expectedCode: 'JWS_INVALID_SIGNATURE',
});
{
  const clean = buildToken(seedKey, seedKey.kid, 'doc+jwt', { a: 1 });
  const other = buildToken(seedKey, seedKey.kid, 'doc+jwt', { a: 2 });
  const tamperedSigningInput = `${clean.signingInput.split('.')[0]}.${other.signingInput.split('.')[1]}`;
  jws.push({
    name: 'tampered payload',
    key: seedKey.name,
    token: `${tamperedSigningInput}.${clean.token.split('.')[2]}`,
    headerJson: clean.headerJson,
    payloadJson: other.payloadJson,
    signingInput: tamperedSigningInput,
    claims: { a: 2 },
    verifyKey: seedKey.name,
    verifyKid: seedKey.kid,
    verifyTyp: 'doc+jwt',
    signatureVerifies: false,
    expectedCode: 'JWS_INVALID_SIGNATURE',
    signRoundTrip: false,
  });
}

// --- malformed compact serializations ----------------------------------------------------------
const ref = buildToken(seedKey, seedKey.kid, 'doc+jwt', { a: 1 });
const [refHeader, refPayload, refSignature] = ref.token.split('.');
const parts = (header, payload, signature) => `${header}.${payload}.${signature}`;
// Standard base64 differs from base64url only through `+`, `/` and padding. Take the first candidate
// whose standard form really is one of those, so this case cannot quietly be a valid base64url string.
const paddedJson = ['{"alg":"EdDSA","kid":"x","typ":"doc+jwt","z":11}', '{"alg":"EdDSA","kid":"xy"}'].find(
  (json) => b64std(Buffer.from(json, 'utf8')) !== b64url(Buffer.from(json, 'utf8')),
);
if (!paddedJson) throw new Error('no candidate carries a non-canonical standard base64 form');
const malformed = [
  { name: 'two parts', token: ref.signingInput },
  { name: 'four parts', token: `${ref.token}.extra` },
  { name: 'no parts at all', token: '' },
  { name: 'only dots', token: '..' },
  { name: 'empty header part', token: parts('', refPayload, refSignature) },
  { name: 'header is a JSON array', token: parts(b64url('[1]'), refPayload, refSignature) },
  { name: 'header is a JSON string', token: parts(b64url('"x"'), refPayload, refSignature) },
  { name: 'payload is not JSON', token: parts(refHeader, b64url('not json'), refSignature) },
  { name: 'payload is JSON null', token: parts(refHeader, b64url('null'), refSignature) },
  { name: 'header uses padded standard base64', token: parts(b64std(paddedJson), refPayload, refSignature) },
  { name: 'signature part carries padding', token: parts(refHeader, refPayload, `${refSignature}=`) },
  { name: 'signature part uses +', token: parts(refHeader, refPayload, `+${refSignature.slice(1)}`) },
  { name: 'signature part has stray low bits', token: parts(refHeader, refPayload, `${refSignature.slice(0, -1)}B`) },
  {
    name: 'signature part is empty',
    token: parts(refHeader, refPayload, ''),
    decodes: true,
    signatureVerifiesUnder: 'seed-00-1f',
    expectedCode: 'JWS_INVALID_SIGNATURE',
  },
  { name: 'trailing newline', token: `${ref.token}\n` },
  { name: 'leading space', token: ` ${ref.token}` },
  {
    name: 'RFC 8037 A.4 token: the payload is text, not a JSON object',
    token: RFC.token,
  },
  {
    name: 'header carries crit',
    token: parts(b64url('{"alg":"EdDSA","crit":["exp"],"kid":"x"}'), refPayload, refSignature),
    expectedCode: 'JWS_UNSUPPORTED_ALGORITHM',
    decodes: true,
    signatureVerifiesUnder: 'seed-00-1f',
  },
  {
    name: 'alg is HS256',
    token: parts(b64url('{"alg":"HS256","kid":"x"}'), refPayload, refSignature),
    expectedCode: 'JWS_UNSUPPORTED_ALGORITHM',
    decodes: true,
    signatureVerifiesUnder: 'seed-00-1f',
  },
  {
    name: 'alg is absent',
    token: parts(b64url('{"kid":"x"}'), refPayload, refSignature),
    expectedCode: 'JWS_UNSUPPORTED_ALGORITHM',
    decodes: true,
    signatureVerifiesUnder: 'seed-00-1f',
  },
].map((row) => ({ expectedCode: 'JWS_MALFORMED', ...row }));

// --- refused keys ------------------------------------------------------------------------------
const badKeys = [
  { name: 'seed of 31 bytes', seedB64: b64std(new Uint8Array(31)), expectedCode: 'KEY_BAD_SEED' },
  { name: 'seed of 33 bytes', seedB64: b64std(new Uint8Array(33)), expectedCode: 'KEY_BAD_SEED' },
  { name: 'seed not base64', seedB64: 'not base64!', expectedCode: 'KEY_BAD_SEED' },
  { name: 'seed without its padding', seedB64: seedKey.seedB64.replace(/=+$/, ''), expectedCode: 'KEY_BAD_SEED' },
  { name: 'seed with stray low bits', seedB64: `${seedKey.seedB64.slice(0, -2)}B=`, expectedCode: 'KEY_BAD_SEED' },
  { name: 'seed written in base64url instead of base64', seedB64: ffKey.seedB64.replace(/\//g, '_'), expectedCode: 'KEY_BAD_SEED' },
  { name: 'seed carrying base64url symbols', seedB64: `-${seedKey.seedB64.slice(1)}`, expectedCode: 'KEY_BAD_SEED' },
  { name: 'public key x with padding', x: `${RFC.x}=`, expectedCode: 'KEY_BAD_PUBLIC_KEY' },
  { name: 'public key x is 31 bytes', x: RFC.x.slice(0, -1), expectedCode: 'KEY_BAD_PUBLIC_KEY' },
  { name: 'public key x uses +', x: `+${RFC.x.slice(1)}`, expectedCode: 'KEY_BAD_PUBLIC_KEY' },
  { name: 'public key x is not base64', x: 'not base64!', expectedCode: 'KEY_BAD_PUBLIC_KEY' },
];

// --- the identity point (what each implementation makes of it) ---------------------------------
const identityX = b64url(new Uint8Array(32));
let nodeOutcome;
try {
  const key = createPublicKey({ key: { kty: 'OKP', crv: 'Ed25519', x: identityX }, format: 'jwk' });
  nodeOutcome = {
    accepted: true,
    allZeroSignatureVerifies: verify(null, Buffer.from('payload'), key, Buffer.alloc(64)),
  };
} catch (error) {
  nodeOutcome = { accepted: false, reason: String(error?.message ?? error) };
}

const out = {
  provenance:
    'RFC 8037 Appendix A.1-A.5 supplies the published key, thumbprint and JWS quoted below. Everything else was produced by Node/OpenSSL applying spec/keys/README.md. No expected value comes from the Rust crate.',
  keys: keys.map(({ privateKey, publicKey, ...rest }) => rest),
  signatures,
  jws,
  malformed,
  badKeys,
  weakKey: {
    name: 'the identity point',
    x: identityX,
    nodeOutcome,
    note: 'Rust reports is_weak() true for these bytes; nodeOutcome records what Node/OpenSSL does with them, so the twins can agree on what the host must refuse.',
  },
};

writeFileSync(
  new URL('../spec/keys/vectors/keys.json', import.meta.url),
  `${JSON.stringify(out, null, 2)}\n`,
);
process.stdout.write(
  `wrote spec/keys/vectors/keys.json: ${out.keys.length} keys, ${out.signatures.length} signatures, ${out.jws.length} jws, ${out.malformed.length} malformed, ${out.badKeys.length} refused keys\n`,
);
