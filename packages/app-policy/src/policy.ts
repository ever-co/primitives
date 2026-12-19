// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import type { PolicyApp, PolicyDocument, PolicyGrant, PolicyPerson } from './document.js';
import { spanOf, timeOf } from './time.js';

/** Who wants to open an app. */
export type PolicyCaller =
  | {
    readonly kind: 'person';
    readonly id: string;
    /** Id of the way in which the person signed in this time. */
    readonly source?: string;
    /** The address that this source states as verified. */
    readonly verifiedMail?: string;
  }
  | { readonly kind: 'agent' | 'service'; readonly id: string }
  /** Somebody who did not sign in. */
  | { readonly kind: 'nobody' };

export interface PolicyRight {
  /**
   * `user` first, then `admin`, then the roles of the app in its own order. Empty for a visitor of a public app: tell
   * the app no person, also if you know one.
   */
  readonly roles: readonly string[];
  /** The role `admin` comes from the group `admins` and from no grant. Write down that the app was opened this way. */
  readonly viaAdmins: boolean;
}

/**
 * `fresh`, or `stale`: show a warning, or `expired`: nothing new is offered, such as invitations and wider rights. People
 * keep working, unless the workspace wants it otherwise.
 */
export type PolicyAge = 'expired' | 'fresh' | 'stale';

/** Whether an end has come. Nobody reads an end that is no time, so it counts as over. */
const isOver = (until: string | undefined, now: number): boolean => until !== undefined && !(now < (timeOf(until) ?? 0));

/** The domain of an address with exactly one `@`. */
function domainOf(mail: string | undefined): string | undefined {
  const parts = mail?.split('@') ?? [];
  return parts.length === 2 && parts[0] !== '' ? parts[1]!.replace(/[A-Z]/g, letter => letter.toLowerCase()) : undefined;
}

/** A policy document with its lookups. It never changes: make a new one for each version and each change at the gateway. */
export class Policy {
  readonly document: PolicyDocument;
  readonly #hosts: ReadonlyMap<string, PolicyApp>;
  readonly #apps: ReadonlyMap<string, PolicyApp>;
  readonly #people: ReadonlyMap<string, PolicyPerson>;

  /** Take a document that was read by this package, or checked by `checkPolicy`. */
  constructor(document: PolicyDocument) {
    this.document = document;
    this.#hosts = new Map(document.apps.map(app => [app.host, app]));
    this.#apps = new Map(document.apps.map(app => [app.id + ' ' + app.environment, app]));
    this.#people = new Map(document.people.map(person => [person.id, person]));
  }

  /** The app at a host in its normal form. */
  appAt(host: string): PolicyApp | undefined {
    return this.#hosts.get(host);
  }

  app(id: string, environment: string): PolicyApp | undefined {
    return this.#apps.get(id + ' ' + environment);
  }

  /** A person who is not in the document may still have signed in, for example to an app that is open to everyone. */
  person(id: string): PolicyPerson | undefined {
    return this.#people.get(id);
  }

  /**
   * What somebody may do in an app at this time, in milliseconds since 1970. All grants add up. Undefined: nothing. The
   * state of the app does not count here.
   */
  rightOf(app: PolicyApp, caller: PolicyCaller, now: number): PolicyRight | undefined {
    const { access } = app;
    const person = caller.kind === 'person' ? this.person(caller.id) : undefined;
    // Who is not active gets the same answer as somebody who did not sign in.
    if (caller.kind === 'nobody' || person && person.status !== 'active') {
      return access.default === 'public' ? { roles: [], viaAdmins: false } : undefined;
    }
    const groups = person?.groups ?? [];
    const mayOpen = access.adminsMayOpen !== false;
    const fits = ({ subject, mailDomain }: PolicyGrant): boolean => {
      if (caller.kind !== 'person') return subject === caller.id && subject.startsWith(caller.kind === 'agent' ? 'agt_' : 'svc_');
      if (subject === 'admins') return mayOpen && groups.includes(subject);
      if (subject === 'members' || subject.startsWith('grp_')) return groups.includes(subject);
      if (subject.startsWith('per_')) return subject === caller.id;
      return !!caller.source && subject === 'source:' + caller.source
        && (mailDomain === undefined || mailDomain === domainOf(caller.verifiedMail));
    };
    const given = new Set(app.grants.filter(grant => !isOver(grant.until, now) && fits(grant)).map(({ role }) => role));
    const viaAdmins = mayOpen && groups.includes('admins') && !given.has('admin');
    const isOpen = caller.kind === 'person'
      && (access.default === 'public' || access.default === 'signed-in' || access.default === 'members' && groups.includes('members'));
    if (given.size === 0 && !viaAdmins && !isOpen) return undefined;
    if (viaAdmins) given.add('admin');
    // A role that the app does not have gives no more than `user`.
    const others = new Set(['admin', ...access.roles].filter(role => role !== 'user' && given.has(role)));
    return { roles: ['user', ...others], viaAdmins };
  }

  /**
   * Whether the app at a host has a grant to call this app. Undefined: there is no app of this gateway. A grant to an app
   * counts for the same environment only, so that a preview cannot call the app that people use.
   */
  peer(app: PolicyApp, host: string, now: number): boolean | undefined {
    const other = this.appAt(host);
    return other && other.environment === app.environment
      && app.grants.some(({ subject, until }) => subject === 'app:' + other.id && !isOver(until, now));
  }

  /** Whether any other app has a grant to call this app. */
  hasPeer(app: PolicyApp, now: number): boolean {
    return app.grants.some(({ subject, until }) => subject.startsWith('app:') && !isOver(until, now)
      && this.app(subject.slice(4), app.environment) !== undefined);
  }

  /** Whether only reading requests pass. */
  isReadOnly(app: PolicyApp, now: number): boolean {
    return app.mode === 'readOnly' && !(app.until !== undefined && now >= (timeOf(app.until) ?? Infinity));
  }

  age(now: number): PolicyAge {
    const { issuedAt, staleAfter, refuseAfter } = this.document;
    const age = Math.max(0, now - (timeOf(issuedAt) ?? 0));
    if (age >= (spanOf(refuseAfter) ?? 0)) return 'expired';
    return age >= (spanOf(staleAfter) ?? 0) ? 'stale' : 'fresh';
  }
}
