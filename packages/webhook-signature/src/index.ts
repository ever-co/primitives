// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD


import { DomainError } from '@ever-co/errors';

export const WEBHOOK_TOLERANCE_SECONDS = 300;
export type WebhookBytes = string | Uint8Array;
type Bytes = Uint8Array<ArrayBuffer>;

const epoch = /^(?:0|[1-9][0-9]{0,14})$/;
const digest = /^[a-fA-F0-9]{64}$/;

function bytes(input: WebhookBytes): Bytes {
  if (typeof input === 'string') return new TextEncoder().encode(input);
  if (!ArrayBuffer.isView(input) || Object.prototype.toString.call(input) !== '[object Uint8Array]') {
    throw new TypeError('Expected bytes.');
  }
  return new Uint8Array(input);
}

function payload(timestamp: string, raw: WebhookBytes): Bytes {
  const prefix = bytes(timestamp + '.');
  const body = bytes(raw);
  const output = new Uint8Array(prefix.length + body.length);
  output.set(prefix);
  output.set(body, prefix.length);
  return output;
}

async function hmacKey(secret: Bytes, usage: 'sign' | 'verify'): Promise<CryptoKey> {
  if (!secret.length) throw new TypeError('Missing key.');
  return globalThis.crypto.subtle.importKey('raw', secret, { name: 'HMAC', hash: 'SHA-256' }, false, [usage]);
}

/** Sign the exact body once per active secret, in the supplied order. */
export async function signWebhook(
  raw: WebhookBytes, secrets: readonly WebhookBytes[], timestamp: number,
): Promise<string> {
  try {
    if (!Array.isArray(secrets) || !secrets.length || !Number.isSafeInteger(timestamp) ||
        !epoch.test(String(timestamp))) throw new TypeError('Invalid signing inputs.');
    const data = payload(String(timestamp), raw);
    const keys = Array.from(secrets, bytes);
    const parts = ['t=' + timestamp];
    for (const secret of keys) {
      const key = await hmacKey(secret, 'sign');
      const mac = await globalThis.crypto.subtle.sign('HMAC', key, data);
      parts.push('v1=' + Array.from(new Uint8Array(mac), b => b.toString(16).padStart(2, '0')).join(''));
    }
    return parts.join(',');
  } catch {
    throw new DomainError('WEBHOOK_SIGN_FAILED', 'Could not sign the delivery.');
  }
}

/** Reject malformed, stale or mismatched deliveries. Supply the receiver clock in whole seconds. */
export async function verifyWebhook(
  raw: WebhookBytes, header: string | null | undefined, secret: WebhookBytes, now: number,
  tolerance = WEBHOOK_TOLERANCE_SECONDS,
): Promise<boolean> {
  if (typeof header !== 'string' || !Number.isSafeInteger(now) || now < 0 ||
      !Number.isSafeInteger(tolerance) || tolerance < 0) return false;
  let time: string | undefined;
  const signatures: string[] = [];
  for (const entry of header.split(',')) {
    const part = entry.trim();
    if (part.startsWith('t=') && time === undefined) time = part.slice(2);
    if (part.startsWith('v1=') && digest.test(part.slice(3))) signatures.push(part.slice(3));
  }
  if (!time || !epoch.test(time) || Math.abs(now - Number(time)) > tolerance || !signatures.length) return false;
  try {
    const data = payload(time, raw);
    const key = await hmacKey(bytes(secret), 'verify');
    let accepted = false;
    for (const signature of signatures) {
      const mac = new Uint8Array(32);
      for (let i = 0; i < mac.length; i++) mac[i] = Number.parseInt(signature.slice(i * 2, i * 2 + 2), 16);
      if (await globalThis.crypto.subtle.verify('HMAC', key, mac, data)) accepted = true;
    }
    return accepted;
  } catch {
    return false;
  }
}
