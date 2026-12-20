// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { normalizeHost, normalizeOrigin, type PublicRoute } from '@ever-co/app-route';
import {
  block, empty, firstProblem, flag, isBlock, like, list, text, whole, word, type Block, type Problem, type Shape,
} from './shape.js';
import { spanOf, timeOf } from './time.js';

/** Who may open an app without a grant, from the fewest people to everybody. */
export type PolicyDefault = 'invited' | 'members' | 'signed-in' | 'public';

export interface PolicyAccess {
  readonly default: PolicyDefault;
  readonly publicRoutes: readonly PublicRoute[];
  /** Names of the roles that the app declares, without `user` and `admin`. */
  readonly roles: readonly string[];
  readonly foreignOrigins?: readonly string[];
  readonly frameable?: readonly string[];
  readonly resourcePolicy?: 'same-origin' | 'cross-origin';
  readonly cors?: 'gateway' | 'app';
  readonly adminsMayOpen?: boolean;
}

export interface PolicyGrant {
  /**
   * A person (`per_…`), a group (`grp_…`), `admins`, `members`, everyone of a way to sign in (`source:<id>`), another app
   * (`app:<id>`), an agent (`agt_…`) or a service (`svc_…`). Any other subject gives nobody a right.
   */
  readonly subject: string;
  readonly role: string;
  /** Only for `source:<id>`: the domain of the verified address. */
  readonly mailDomain?: string;
  readonly until?: string;
}

export type PolicyState = 'ready' | 'deploying' | 'needsSetup' | 'paused' | 'off' | 'removed';

export interface PolicyApp {
  readonly id: string;
  readonly environment: string;
  readonly host: string;
  /** Where the gateway finds the app. Exactly one field. A service is `http://<name>.<namespace>:<port>`. */
  readonly route: { readonly binding: string } | { readonly inner: string } | { readonly service: string } | { readonly port: number };
  readonly access: PolicyAccess;
  readonly signIn?: {
    readonly mode: 'identity' | 'headers' | 'oidc' | 'own';
    readonly headers?: { readonly user?: string; readonly email?: string; readonly name?: string; readonly roles?: string };
  };
  readonly grants: readonly PolicyGrant[];
  /** Paths that nobody can call from outside. */
  readonly closedPaths?: readonly string[];
  /** Paths that the platform may call to see whether the app works. */
  readonly checkPaths?: readonly string[];
  /** What the gateway was told. Without it the gateway knows only what it sees. */
  readonly state?: PolicyState;
  /** Only reading requests pass, until the time in `until` if it is there. */
  readonly mode?: 'readOnly';
  readonly until?: string;
  readonly services?: Block;
}

export interface PolicyPerson {
  readonly id: string;
  /** Only `active` has rights. With any other word, such as `paused`, the person is a visitor like everyone else. */
  readonly status: string;
  /** Groups by their id, and the built-in groups `admins` and `members`. */
  readonly groups: readonly string[];
}

export interface PolicyGroup {
  readonly id: string;
  readonly name: string;
  /** Name of the group at the place where people sign in. */
  readonly claim?: string;
}

/** How people sign in at the gateway. What is left out has its default, see `SignInRules`. */
export interface PolicySignIn {
  readonly lifetimes?: { readonly home?: string; readonly app?: string; readonly admin?: string; readonly fresh?: string };
  readonly secondFactor?: SecondFactor;
  readonly failClosed?: boolean;
}

/** Who needs a second proof beside the first one, from nobody to everybody. */
export type SecondFactor = 'off' | 'admins' | 'everyone';

/** Everything that one gateway decides from. */
export interface PolicyDocument {
  readonly protocol: 1;
  /** The gateway that this document is for. */
  readonly gateway: string;
  /** It only goes up. */
  readonly version: number;
  /** The last change made at the gateway that this document has taken in. */
  readonly localSeen?: { readonly number: number; readonly id: string };
  readonly issuedAt: string;
  readonly staleAfter: string;
  readonly refuseAfter: string;
  readonly workspace: string;
  readonly owner: string;
  readonly apps: readonly PolicyApp[];
  readonly people: readonly PolicyPerson[];
  readonly groups: readonly PolicyGroup[];
  readonly signIn?: PolicySignIn;
  readonly limits?: Block;
}

/** The blocks whose fields this package does not know. */
export type OpenBlock = 'limits' | 'services';

/**
 * Say whether you know every field of `limits` or of the `services` of an app, and whether all of them are right. It is
 * asked only about a block that is not empty. Without this function these blocks have to be empty.
 */
export type KnowsBlock = (name: OpenBlock, value: Block) => boolean;

/** An id or a name that a program gives. */
export const name = like(/^[A-Za-z0-9._:-]{1,128}$/);
const id = (prefix: string) => like(new RegExp(`^${prefix}_[A-Za-z0-9_-]{1,64}$`));
const short = text(value => value.length > 0 && Array.from(value).length <= 256);
const time = text(value => timeOf(value) !== undefined);
const span = text(value => spanOf(value) !== undefined);
const host = text(value => normalizeHost(value) === value);
const origin = text(value => normalizeOrigin(value) === value);
const path = like(/^\//);
const header = like(/^[A-Za-z0-9_-]{1,128}$/);

const label = '[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?';
const address = new RegExp(`^http://${label}\\.(${label}):([1-9][0-9]{0,4})$`);
const service = text(value => {
  const [, namespace = '', port] = address.exec(value) ?? [];
  // A host that ends with a number is read as an IP address.
  return Number(port) <= 65_535 && !/^(?:[0-9]+|0x[0-9a-f]*)$/.test(namespace);
});
/** Each route has one spelling, so two of them are the same exactly if their text is. */
const route: Shape = (value, at, found) => {
  block({}, { binding: like(/^[A-Z][A-Z0-9_]{0,63}$/), inner: host, service, port: whole(1, 65_535) })(value, at, found);
  if (isBlock(value) && Object.keys(value).length !== 1) found.push({ reason: 'form', path: at });
};

const grant: Shape = (value, at, found) => {
  block({ subject: short, role: name }, { mailDomain: host, until: time })(value, at, found);
  // On any other subject the domain would narrow nothing, although somebody wrote it for that.
  if (isBlock(value) && Object.hasOwn(value, 'mailDomain') && !(typeof value['subject'] === 'string' && value['subject'].startsWith('source:'))) {
    found.push({ reason: 'form', path: at + '/mailDomain' });
  }
};

/** A duration in one unit, with its limits in minutes. */
const lifetime = (least: number, most: number): Shape => text(value => {
  const minutes = (spanOf(value) ?? 0) / 60_000;
  return /^[^DHM]*[DHM]$/.test(value) && minutes >= least && minutes <= most;
});
const day = 24 * 60;
const signIn = block({}, {
  lifetimes: block({}, { home: lifetime(5, 90 * day), app: lifetime(5, 30 * day), admin: lifetime(5, day), fresh: lifetime(1, 60) }),
  secondFactor: word('off', 'admins', 'everyone'), failClosed: flag,
});

const nothing = block({});
const access = block({
  default: word('invited', 'members', 'signed-in', 'public'),
  publicRoutes: list(block({ path }, { methods: list(like(/^[A-Z-]{1,32}$/)), tokenOnly: flag })),
  roles: list(name),
}, {
  foreignOrigins: list(origin), frameable: list(origin), resourcePolicy: word('same-origin', 'cross-origin'), cors: word('gateway', 'app'),
  adminsMayOpen: flag,
});

function shapeOfDocument(knows: KnowsBlock | undefined): Shape {
  const open = (what: OpenBlock, without: Shape): Shape => (value, at, found) => {
    const problems: Problem[] = [];
    without(value, at, problems);
    if (problems.length > 0 && !(isBlock(value) && knows?.(what, value) === true)) found.push(...problems);
  };
  const app = block({ id: id('app'), environment: name, host, route, access, grants: list(grant) }, {
    signIn: block({ mode: word('identity', 'headers', 'oidc', 'own') }, { headers: block({}, { user: header, email: header, name: header, roles: header }) }),
    closedPaths: list(path), checkPaths: list(path), state: word('ready', 'deploying', 'needsSetup', 'paused', 'off', 'removed'),
    mode: word('readOnly'), until: time, services: open('services', block({}, { ai: nothing, connections: empty, tools: empty })),
  });
  return block({
    protocol: whole(1, 1), gateway: name, version: whole(1), issuedAt: time, staleAfter: span, refuseAfter: span, workspace: name, owner: name, apps: list(app),
    people: list(block({ id: id('per'), status: name, groups: list(name) })),
    groups: list(block({ id: id('grp'), name: short }, { claim: short })),
  }, { localSeen: block({ number: whole(1), id: name }), signIn, limits: open('limits', nothing) });
}

/** Entries with a name that an entry before them has. */
function twice<T>(entries: readonly T[], nameOf: (entry: T) => string, place: (at: number) => string): Problem[] {
  const seen = new Set<string>();
  return entries.flatMap((entry, at) => seen.size === seen.add(nameOf(entry)).size ? [{ reason: 'form', path: place(at) }] : []);
}

/** The first problem of a document, or undefined if it has none. */
export function checkPolicy(value: unknown, knows?: KnowsBlock): Problem | undefined {
  const problem = firstProblem(shapeOfDocument(knows), value);
  if (problem) return problem;
  const { apps, people, groups } = value as PolicyDocument;
  return [
    ...twice(apps, app => app.id + ' ' + app.environment, at => `/apps/${at}/id`),
    ...twice(apps, app => app.host, at => `/apps/${at}/host`),
    ...twice(people, person => person.id, at => `/people/${at}/id`),
    ...twice(groups, group => group.id, at => `/groups/${at}/id`),
  ][0];
}
