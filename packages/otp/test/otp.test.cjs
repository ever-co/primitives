// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { createHash, createHmac } = require('node:crypto');
const { readFileSync } = require('node:fs');
const { join } = require('node:path');
const otp = require('../dist/index.cjs');
const rows = require('../../../spec/otp/vectors/examples.json');
const fixture = new TextEncoder().encode('1234567890'.repeat(2));
const secret = otp.encodeBase32(fixture);
const codeError = code => expect.objectContaining({ code, details: {} });
const hash = text => createHash('sha256').update(text,'ascii').digest('hex');

test.each(rows.base32)('Base32 reference %#', (text,encoded) => {
  const view = new TextEncoder().encode('x'+text+'y').subarray(1,text.length+1);
  expect(otp.encodeBase32(view)).toBe(encoded);
  expect(new TextDecoder().decode(otp.decodeBase32(encoded))).toBe(text);
});
test.each(rows.decode)('decoding and canonical bits %#', (text,expected) => {
  if (expected === null) expect(() => otp.decodeBase32(text)).toThrow(codeError('OTP_INVALID_BASE32'));
  else expect(new TextDecoder().decode(otp.decodeBase32(text))).toBe(expected);
});
test.each(rows.steps)('millisecond partition %#', (ms,step) => {
  if (step === null) expect(() => otp.timeStepAt(ms)).toThrow(codeError('OTP_INVALID_TIME'));
  else expect(otp.timeStepAt(ms)).toBe(step);
});
test.each(rows.verify)('public time and drift case %#', async (ms,input,step) => {
  expect(await otp.matchingTimeStep(secret,input,ms)).toBe(step);
  if (step !== null) {
    expect(await otp.matchingTimeStep(secret,input,ms,step)).toBeNull();
    expect(await otp.matchingTimeStep(secret,input,ms,step+1)).toBeNull();
    if (step>0) expect(await otp.matchingTimeStep(secret,input,ms,step-1)).toBe(step);
  }
});
test.each(rows.digits)('typed digits %#', (text,expected) => {
  expect(otp.normalizeTotpCode(text)).toBe(expected);
});
test.each(rows.recovery)('recovery input %#', async (text,expected) => {
  expect(otp.normalizeRecoveryCode(text)).toBe(expected);
  if (expected) {
    const digest = hash(expected);
    expect(await otp.hashRecoveryCode(text)).toBe(digest);
    expect(await otp.findRecoveryCodeHash([hash('other'),digest],text)).toBe(digest);
  } else {
    await expect(otp.hashRecoveryCode(text)).rejects.toEqual(codeError('OTP_INVALID_RECOVERY'));
    expect(await otp.findRecoveryCodeHash([hash('')],text)).toBeNull();
  }
});

test('round trips every residue and binary octet including subarray offsets', () => {
  const data = Uint8Array.from({ length: 259 },(_,i)=>i);
  for (let n=0;n<=257;n++) {
    const view = data.subarray(1,1+n);
    const encoded = otp.encodeBase32(view);
    const padded = encoded.padEnd(Math.ceil(encoded.length/8)*8,'=');
    expect([...otp.decodeBase32(padded.toLowerCase())]).toEqual([...view]);
  }
  expect(() => otp.encodeBase32(new Int8Array(2))).toThrow(codeError('OTP_INVALID_BYTES'));
  expect(() => otp.decodeBase32(null)).toThrow(codeError('OTP_INVALID_BASE32'));
});
test('enrollment encodes labels independently and uses the exact injected bytes', () => {
  const source = jest.fn(() => fixture);
  expect(otp.generateTotpSecret(source)).toBe(secret);
  expect(source).toHaveBeenCalledWith(20);
  expect(otp.buildOtpauthUrl({ issuer:' Demo:Lab ', accountName:'acct:one@example.invalid',secret })).toBe(
    'otpauth://totp/DemoLab:acctone%40example.invalid?secret='+secret+'&issuer=DemoLab&algorithm=SHA1&digits=6&period=30');
  const label = { issuer:'North & South',accountName:'A/B + π',secret:secret.toLowerCase() };
  const url = new URL(otp.buildOtpauthUrl(label));
  expect(url.pathname).toBe('/North%20%26%20South:A%2FB%20%2B%20%CF%80');
  expect(url.searchParams.get('issuer')).toBe(label.issuer);
  expect(url.searchParams.get('secret')).toBe(secret);
  for (const issuer of [' ',':','a\u0000b','bad\nline','\ud800',null]) {
    expect(() => otp.buildOtpauthUrl({...label,issuer})).toThrow(codeError('OTP_INVALID_LABEL'));
  }
  for (const size of [0,15,65]) {
    expect(() => otp.buildOtpauthUrl({...label,secret:otp.encodeBase32(new Uint8Array(size))}))
      .toThrow(codeError('OTP_INVALID_SEED'));
  }
});

test('independent reference covers larger counters, subarray keys and 16 to 64 bytes', async () => {
  for (const size of [16,20,32,64]) {
    const bytes=Buffer.from(Array.from({length:size+2},(_,i)=>(i*31)%256)).subarray(1,size+1);
    const key=otp.encodeBase32(bytes);
    for (const step of [0,1,100,2**31,2**32-1,2**32,2**32+1,300239975158]) {
      const buf=Buffer.alloc(8);
      buf.writeBigUInt64BE(BigInt(step));
      const mac=createHmac('sha1',bytes).update(buf).digest();
      const digits=String((mac.readUInt32BE(mac.at(-1)&15)&0x7fffffff)%1000000).padStart(6,'0');
      expect(await otp.matchingTimeStep(key,digits,step*30000)).toBe(step);
    }
  }
});

test('invalid inputs never approve verification', async () => {
  for (const value of [-1,0.5,NaN,Infinity,'0',Number.MAX_SAFE_INTEGER+1]) {
    expect(await otp.matchingTimeStep(secret,'755224',value)).toBeNull();
    expect(await otp.matchingTimeStep(secret,'287082',30000,value)).toBeNull();
  }
  for (const value of [null,undefined,123456,'',secret+'!',secret+'=',secret+' '.repeat(300),'MY']) {
    expect(await otp.matchingTimeStep(value,'755224',0)).toBeNull();
  }
  expect(otp.normalizeTotpCode(' '.repeat(256)+'123456')).toBe('');
  expect(otp.normalizeRecoveryCode('-'.repeat(256)+'ABCDEFGHIJKLMNOP')).toBe('');
});
test('rejects invalid counts, repeated values and entropy failures without echoing input', () => {
  const source = jest.fn(size=>new Uint8Array(size));
  for (const n of [0,1.5,-1,101,NaN,Infinity,'10']) {
    expect(() => otp.generateRecoveryCodes(source,n)).toThrow(codeError('OTP_INVALID_COUNT'));
  }
  expect(source).not.toHaveBeenCalled();
  expect(() => otp.generateRecoveryCodes(source)).toThrow(codeError('OTP_ENTROPY_FAILED'));
  expect(source).toHaveBeenCalledTimes(2);
  for(const draw of [()=>new Uint8Array(2),()=>new Float32Array(20),()=>{throw new Error('private value');}]) {
    for(const run of [otp.generateTotpSecret,otp.generateRecoveryCodes]) {
      expect(()=>run(draw)).toThrow(codeError('OTP_ENTROPY_FAILED'));
      expect(()=>run(draw)).not.toThrow('private value');
    }
  }
});

test('recovery batches are distinct and lookup snapshots state before waiting', async () => {
  let seq=0;
  const draw=size=>new Uint8Array(size).fill(seq++);
  const first=otp.generateRecoveryCodes(draw);
  expect(first).toHaveLength(10);
  expect(new Set(otp.generateRecoveryCodes(draw,100)).size).toBe(100);
  for (const code of first) expect(code).toMatch(/^[A-Z2-7]{4}(-[A-Z2-7]{4}){3}$/);
  const hashes=await Promise.all(first.map(otp.hashRecoveryCode));
  const match=hashes[4];
  const pending=otp.findRecoveryCodeHash(hashes,first[4]);
  hashes.splice(4,1);
  expect(await pending).toBe(match);
  expect(await otp.findRecoveryCodeHash(hashes,first[4])).toBeNull();
  for (const invalid of [[match,match], [match,'x'], [match,null], [match,,], [match,...Array(100).fill(hash('x'))], null]) {
    expect(await otp.findRecoveryCodeHash(invalid,first[4])).toBeNull();
  }
});

test('Web Crypto errors deny checks and suppress underlying messages', async () => {
  const spy=jest.spyOn(globalThis.crypto.subtle,'importKey').mockRejectedValue(new Error('private'));
  const digest=jest.spyOn(globalThis.crypto.subtle,'digest').mockRejectedValue(new Error('private'));
  try {
    expect(await otp.matchingTimeStep(secret,'287082',30000)).toBeNull();
    expect(await otp.findRecoveryCodeHash([hash('ABCDEFGHIJKLMNOP')],'ABCDEFGHIJKLMNOP')).toBeNull();
    await expect(otp.hashRecoveryCode('ABCDEFGHIJKLMNOP')).rejects.toEqual(codeError('OTP_DIGEST_FAILED'));
  } finally {spy.mockRestore();digest.mockRestore();}
});

test('distributed build does not depend on host-specific crypto or clock modules', () => {
  const bundle=readFileSync(join(__dirname,'../dist/index.js'),'utf8');
  expect(bundle).not.toMatch(/node:crypto|Date\.now\(|Math\.random\(/);
});
