// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { publicAddressFamily, type AddressFamily } from './address.js';
export { publicAddressFamily, isPublicAddress, type AddressFamily } from './address.js';

export interface OutboundPolicy {
  /** Permit HTTP as well as HTTPS. Defaults to false. */
  readonly allowHttp?: boolean;
  /** Explicit host port policy. Defaults to the standard port of the URL scheme. */
  readonly allowedPorts?: readonly number[];
}

export interface ResolvedAddress {
  readonly address: string;
  readonly family: AddressFamily;
}

export type AddressResolver = (hostname: string) => Promise<readonly ResolvedAddress[]>;
export type OutboundRefusal = 'INVALID_URL' | 'UNSUPPORTED_SCHEME' | 'CREDENTIALS' |
  'PORT_REFUSED' | 'HOST_REFUSED' | 'ADDRESS_REFUSED' | 'RESOLUTION_FAILED';

export type OutboundDecision =
  | { readonly ok: false; readonly code: OutboundRefusal }
  | {
    readonly ok: true;
    readonly url: string;
    readonly hostname: string;
    readonly port: number;
    readonly addresses: readonly ResolvedAddress[];
  };

const internal = new Set([
  'localhost', 'local', 'localdomain', 'internal', 'intranet', 'private', 'lan', 'home', 'corp',
  'svc', 'arpa', 'test', 'example', 'invalid', 'onion',
]);

function allowedName(host: string): boolean {
  if (!host || host.length > 253 || host === 'metadata.goog' || host === 'kubernetes.default') return false;
  const labels = host.split('.');
  return labels.length > 1 && !internal.has(labels.at(-1)!) &&
    labels.every(part => /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/.test(part));
}

function refuse(code: OutboundRefusal): OutboundDecision {
  return Object.freeze({ ok: false, code });
}

/** Vet a single connection attempt. Use the returned URL and pin the approved answers at connection time. */
export async function resolveOutboundTarget(
  raw: string,
  resolve: AddressResolver,
  policy: OutboundPolicy = {},
): Promise<OutboundDecision> {
  if (typeof raw !== 'string' || !/^[a-z][a-z0-9+.-]*:\/\/[^/\\?#]/i.test(raw) || /[\s\\\p{Cc}]/u.test(raw)) {
    return refuse('INVALID_URL');
  }
  let url: URL;
  try { url = new URL(raw); }
  catch { return refuse('INVALID_URL'); }
  const https = url.protocol === 'https:';
  if (!https && !(url.protocol === 'http:' && policy.allowHttp === true)) return refuse('UNSUPPORTED_SCHEME');
  if (url.username || url.password || raw.slice(raw.indexOf('://') + 3).split(/[/?#]/, 1)[0]!.includes('@')) {
    return refuse('CREDENTIALS');
  }
  const standard = https ? 443 : 80;
  const port = url.port ? Number(url.port) : standard;
  const ports = policy.allowedPorts;
  if (!port || (ports === undefined ? port !== standard : !Array.isArray(ports) || !ports.includes(port))) {
    return refuse('PORT_REFUSED');
  }

  const hostname = url.hostname.replace(/^\[|\]$/g, '').replace(/\.$/, '');
  const addresses: ResolvedAddress[] = [];
  if (hostname.includes(':') || /^[\d.]+$/.test(hostname)) {
    const family = publicAddressFamily(hostname);
    if (!family) return refuse('ADDRESS_REFUSED');
    addresses.push(Object.freeze({ address: hostname, family }));
  } else {
    if (!allowedName(hostname)) return refuse('HOST_REFUSED');
    try {
      const answers = await resolve(hostname);
      if (!Array.isArray(answers) || !answers.length) return refuse('RESOLUTION_FAILED');
      for (const answer of answers as readonly ResolvedAddress[]) {
        const { address, family } = answer;
        if ((family !== 4 && family !== 6) || publicAddressFamily(address) !== family) return refuse('ADDRESS_REFUSED');
        addresses.push(Object.freeze({ address, family }));
      }
      if (!addresses.length) return refuse('RESOLUTION_FAILED');
    } catch { return refuse('RESOLUTION_FAILED'); }
  }
  return Object.freeze({ ok: true, url: url.href, hostname, port, addresses: Object.freeze(addresses) });
}
