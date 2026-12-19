// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { readSortedJson, writeSortedJson } from '@ever-co/app-package';
import { checkPolicy, name, type KnowsBlock, type PolicyDocument } from './document.js';
import { Policy } from './policy.js';
import { block, firstProblem, isBlock, like, list, whole, word, type Block, type Problem, type Shape } from './shape.js';

const largestPart = 1_048_576;
const mostParts = 64;

/**
 * Why a document was refused. The one that is in force stays.
 *
 * - `signature`: it is not signed by the pinned key, or not also by the new one
 * - `gateway`, `workspace`, `owner`: it is for another gateway, or from somebody else
 * - `protocol`, `field_unknown`: it is written for a newer gateway
 * - `version`: a document with this number or a higher one was there before
 * - `part_missing`, `hash`: a part is missing, or it has other bytes than the head says
 * - `form`: anything else
 */
export type PolicyReason =
  | 'field_unknown' | 'form' | 'gateway' | 'hash' | 'owner' | 'part_missing' | 'protocol' | 'signature' | 'version' | 'workspace';

export interface PolicyRefusal {
  readonly ok: false;
  readonly reason: PolicyReason;
  /** The field of the document, as a JSON Pointer. */
  readonly path?: string;
}

/** The key that signs the next documents. */
export interface NextKey {
  /** A public JWK. */
  readonly key: Block;
  /** The new owner, if the owner changes too. */
  readonly owner?: string;
}

/** The signed head of a policy document. */
export interface PolicyHead {
  readonly protocol: 1;
  readonly kind: 'policy';
  readonly gateway: string;
  readonly version: number;
  /** Digests of the parts in their order, such as `sha256:…`. */
  readonly parts: readonly string[];
  /** Bytes of all parts together. */
  readonly size: number;
  readonly next?: NextKey;
}

export interface SignedHead {
  readonly head: Uint8Array;
  /** Signature of the pinned key over the bytes of the head. */
  readonly signature: Uint8Array;
  /** Signature of the key in `next` over the same bytes, if the head has `next`. */
  readonly nextSignature?: Uint8Array;
}

/** What a gateway knows before a document comes. */
export interface PolicyExpected {
  readonly gateway: string;
  readonly workspace: string;
  readonly owner: string;
  /** The pinned key, as a public JWK. */
  readonly key: Block;
  /** The highest version that this gateway has ever seen. */
  readonly newerThan: number;
}

/** Say whether a signature over these bytes is from this key. An error counts as no. */
export type VerifySignature = (key: Block, signature: Uint8Array, bytes: Uint8Array) => boolean | Promise<boolean>;

export type HeadRead = { readonly ok: true; readonly head: PolicyHead } | PolicyRefusal;

export type PolicyRead =
  | {
    readonly ok: true;
    readonly policy: Policy;
    /** Pin `next` when the document is in force, and from then on no other key. */
    readonly head: PolicyHead;
  }
  | PolicyRefusal;

export type PolicyWritten =
  | {
    readonly ok: true;
    /** The bytes to sign. */
    readonly head: Uint8Array;
    readonly parts: readonly { readonly digest: string; readonly bytes: Uint8Array }[];
  }
  | PolicyRefusal;

/** A public key. With the secret part in it, everybody who sees the head could sign. */
const publicKey: Shape = (value, path, found) => {
  if (!isBlock(value) || typeof value['kty'] !== 'string' || Object.hasOwn(value, 'd') || Object.hasOwn(value, 'k')) {
    found.push({ reason: 'form', path });
  }
};

const shapeOfHead = block({
  protocol: whole(1, 1), kind: word('policy'), gateway: name, version: whole(1), parts: list(like(/^sha256:[0-9a-f]{64}$/)),
  size: whole(1, largestPart * mostParts),
}, { next: block({ key: publicKey }, { owner: name }) });

function refuse(reason: PolicyReason, path?: string): PolicyRefusal {
  return { ok: false, reason, ...(path !== undefined && { path }) };
}

async function digestOf(bytes: Uint8Array): Promise<string> {
  const hash = new Uint8Array(await globalThis.crypto.subtle.digest('SHA-256', bytes as Uint8Array<ArrayBuffer>));
  return 'sha256:' + Array.from(hash, byte => byte.toString(16).padStart(2, '0')).join('');
}

function checkHead(head: unknown): Problem | undefined {
  const problem = firstProblem(shapeOfHead, head);
  if (problem) return problem;
  const { length } = (head as PolicyHead).parts;
  return length >= 1 && length <= mostParts ? undefined : { reason: 'form', path: '/parts' };
}

/**
 * Read the head of a document, to learn which parts to fetch. A document that cannot be taken is refused before anything
 * is fetched.
 */
export async function readPolicyHead(signed: SignedHead, expected: PolicyExpected, verify: VerifySignature): Promise<HeadRead> {
  const isFrom = async (key: Block, signature: Uint8Array | undefined): Promise<boolean> => {
    try {
      return signature !== undefined && await verify(key, signature, signed.head) === true;
    } catch {
      return false;
    }
  };
  if (!await isFrom(expected.key, signed.signature)) return refuse('signature');
  const value = readSortedJson(signed.head);
  const problem = checkHead(value);
  if (problem) return refuse(problem.reason);
  const head = value as unknown as PolicyHead;
  if (head.gateway !== expected.gateway) return refuse('gateway');
  if (head.next && !await isFrom(head.next.key, signed.nextSignature)) return refuse('signature');
  if (head.version <= expected.newerThan) return refuse('version');
  return { ok: true, head };
}

/** Put the parts together. */
async function join(head: PolicyHead, partOf: (digest: string) => Uint8Array | undefined): Promise<Uint8Array | PolicyReason> {
  const parts: Uint8Array[] = [];
  for (const digest of head.parts) {
    const part = partOf(digest);
    if (!part) return 'part_missing';
    if (await digestOf(part) !== digest) return 'hash';
    if (part.length > largestPart) return 'form';
    parts.push(part);
  }
  if (parts.reduce((size, part) => size + part.length, 0) !== head.size) return 'form';
  const bytes = new Uint8Array(head.size);
  let at = 0;
  for (const part of parts) {
    bytes.set(part, at);
    at += part.length;
  }
  return bytes;
}

/** Read a whole document from its signed head and its parts, or refuse all of it. */
export async function readPolicy(
  signed: SignedHead, partOf: (digest: string) => Uint8Array | undefined, expected: PolicyExpected, verify: VerifySignature,
  knows?: KnowsBlock,
): Promise<PolicyRead> {
  const read = await readPolicyHead(signed, expected, verify);
  if (!read.ok) return read;
  const { head } = read;
  const bytes = await join(head, partOf);
  if (typeof bytes === 'string') return refuse(bytes);
  const value = readSortedJson(bytes);
  if (value === undefined) return refuse('form');
  const problem = checkPolicy(value, knows);
  if (problem) return refuse(problem.reason, problem.path);
  const document = value as unknown as PolicyDocument;
  for (const field of ['gateway', 'version'] as const) if (document[field] !== head[field]) return refuse('form', '/' + field);
  if (document.workspace !== expected.workspace) return refuse('workspace');
  if (document.owner !== (head.next?.owner ?? expected.owner)) return refuse('owner');
  return { ok: true, policy: new Policy(document), head };
}

/** Write a document as parts of at most 1 MiB and the head to sign. With `next` sign the head with both keys. */
export async function writePolicy(document: PolicyDocument, options: { next?: NextKey; knows?: KnowsBlock } = {}): Promise<PolicyWritten> {
  const { next, knows } = options;
  const problem = checkPolicy(document, knows);
  if (problem) return refuse(problem.reason, problem.path);
  if (next?.owner !== undefined && next.owner !== document.owner) return refuse('owner', '/owner');
  const bytes = writeSortedJson(document);
  if (!bytes) return refuse('form');
  const parts: { digest: string; bytes: Uint8Array }[] = [];
  for (let at = 0; at < bytes.length; at += largestPart) {
    const part = bytes.slice(at, at + largestPart);
    parts.push({ digest: await digestOf(part), bytes: part });
  }
  const { gateway, protocol, version } = document;
  const head = {
    gateway, kind: 'policy', parts: parts.map(({ digest }) => digest), protocol, size: bytes.length, version, ...(next && { next }),
  };
  const written = checkHead(head) ? null : writeSortedJson(head);
  return written ? { ok: true, head: written, parts } : refuse('form');
}
