// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { isPublicRoutePath, routePath, type PublicRoute } from '@ever-co/app-route';
import type {
  PolicyAccess, PolicyApp, PolicyDefault, PolicyDocument, PolicyGrant, PolicyGroup, PolicyPerson, PolicySignIn, SecondFactor,
} from './document.js';
import { defaultLifetimes, signInRules } from './policy.js';
import { timeOf } from './time.js';

/** A change that an administrator made at the gateway itself. */
export interface LocalChange {
  /** It goes up with every change. */
  readonly number: number;
  /** A random id, because a store that began anew counts from the beginning again. */
  readonly id: string;
  /** The person who was removed, or the app that was closed. Left out for any other change, such as the end of all sessions. */
  readonly takes?: { readonly person: string } | { readonly app: string; readonly environment: string };
}

export type WideningKind =
  /** A document gives back what a change at the gateway took. It always waits. */
  | 'person_back' | 'app_back'
  | 'new_admin' | 'group_claim' | 'longer_lifetime' | 'weaker_second_factor' | 'fails_open'
  | 'route_shared' | 'wider_default' | 'public_route' | 'token_route' | 'more_methods' | 'foreign_origin' | 'frame_origin' | 'cross_origin' | 'app_cors'
  | 'source_grant' | 'app_grant' | 'admin_grant' | 'members_grant' | 'admins_may_open' | 'check_path' | 'opened_path';

/** One thing that a document opens. Two of them are the same if all their fields are. */
export interface Widening {
  readonly kind: WideningKind;
  /** False for a check path of a new app: it counts at once, because the first release is tried through it. */
  readonly canWait: boolean;
  readonly app?: string;
  readonly environment?: string;
  readonly person?: string;
  readonly group?: string;
  /** Which lifetime became longer. */
  readonly lifetime?: 'home' | 'app' | 'admin' | 'fresh';
  /** The new default, path, origin, claim, duration or second factor, or the id and environment of the app with the same route. */
  readonly value?: string;
  /** The methods that are public now and were not before. */
  readonly methods?: readonly string[];
  readonly grant?: PolicyGrant;
  /** Number of the last change that took the person or the app. */
  readonly change?: number;
}

export interface TakeOptions {
  /** The document that is in force: the last `document` of this function. Without it nothing is wider than before. */
  readonly inForce?: PolicyDocument;
  /**
   * The entries that earlier calls gave as `former`, the latest at the end. An app that comes back is compared with its
   * last one and is not new, and the route of another app is known after that app is gone or moved away.
   */
  readonly former?: readonly PolicyApp[];
  /** Every change made at this gateway, also those that a document has taken in. */
  readonly changes?: readonly LocalChange[];
  /** Whether what opens more waits until somebody says yes at the gateway. */
  readonly hold?: boolean;
  /** Those that somebody said yes to. */
  readonly accepted?: readonly Widening[];
}

export interface PolicyTaken {
  /** What is in force now. */
  readonly document: PolicyDocument;
  /** What opens more than before. Show it to the administrators. */
  readonly opened: readonly Widening[];
  /** What would open more, and is not in force. */
  readonly waiting: readonly Widening[];
  /** Apps that were in force and are gone or have another route now, as they were. Keep them for a while. */
  readonly former: readonly PolicyApp[];
  /** The document names a change that this gateway did not make, so it has taken in none of them. Report that. */
  readonly localChangesUnknown: boolean;
}

type Waits = (entry: Omit<Widening, 'canWait'>) => boolean;

const defaults: readonly PolicyDefault[] = ['invited', 'members', 'signed-in', 'public'];
const secondFactors: readonly SecondFactor[] = ['off', 'admins', 'everyone'];
const appKey = (id: string, environment: string) => `${id} ${environment}`;
const isThere = ({ state }: PolicyApp) => state !== 'removed';
const isOpen = (app: PolicyApp) => isThere(app) && app.state !== 'off';

/** Where the route of an app leads. */
const targetOf = ({ route }: PolicyApp): string => Object.entries(route).flat().join(' ');

function keyOf({ kind, canWait, app, environment, person, group, lifetime, value, methods, grant, change }: Widening): string {
  const fields = grant && [grant.subject, grant.role, grant.mailDomain, grant.until];
  return JSON.stringify([kind, canWait, app, environment, person, group, lifetime, value, methods, fields, change]);
}

/** Replace each entry that waits by what it has in common with the old ones. */
function keep<T>(next: readonly T[], old: readonly T[], waits: (entry: T) => boolean, common: (a: T, b: T) => T | undefined, covers: (a: T, b: T) => boolean): T[] {
  const found = next.flatMap(entry => {
    if (!waits(entry)) return [{ entry, isOwn: true }];
    return old.flatMap(before => {
      const both = common(entry, before);
      return both === undefined ? [] : [{ entry: both, isOwn: false }];
    });
  });
  // What another entry covers is left out, if the document does not say it itself. Of two that give the same the first one stays.
  return found.filter(({ entry, isOwn }, at) => isOwn || !found.some((one, place) =>
    place !== at && covers(one.entry, entry) && (one.isOwn || place < at || !covers(entry, one.entry)))).map(({ entry }) => entry);
}

/** The end that comes first. */
function earlier(a: string | undefined, b: string | undefined): string | undefined {
  if (a === undefined || b === undefined) return a ?? b;
  return (timeOf(a) ?? 0) <= (timeOf(b) ?? 0) ? a : b;
}

/** What two grants both give. `admin` may do everything that another role may, and every role may open the app. */
function commonGrant(grant: PolicyGrant, old: PolicyGrant): PolicyGrant | undefined {
  if (grant.subject !== old.subject) return undefined;
  if (grant.mailDomain !== undefined && old.mailDomain !== undefined && grant.mailDomain !== old.mailDomain) return undefined;
  const mailDomain = grant.mailDomain ?? old.mailDomain;
  const until = earlier(grant.until, old.until);
  let role = 'user';
  if (grant.role === old.role || old.role === 'admin') role = grant.role;
  else if (grant.role === 'admin') role = old.role;
  return { subject: grant.subject, role, ...(mailDomain !== undefined && { mailDomain }), ...(until !== undefined && { until }) };
}

function coversGrant(old: PolicyGrant, grant: PolicyGrant): boolean {
  const both = commonGrant(grant, old);
  return both !== undefined && both.role === grant.role && both.mailDomain === grant.mailDomain && both.until === grant.until;
}

const methodsOf = (route: PublicRoute): readonly string[] => route.methods ?? ['GET'];
const allows = (route: PublicRoute, method: string): boolean =>
  methodsOf(route).includes(method) || method === 'HEAD' && methodsOf(route).includes('GET');
const coversPath = (old: PublicRoute, route: PublicRoute): boolean =>
  old.path.endsWith('/*') ? route.path.startsWith(old.path.slice(0, -1)) : route.path === old.path;
/** Of several routes that fit, an exact one counts first and then the longest, so it says in which way a path is open. */
const compareRoutes = (a: PublicRoute, b: PublicRoute): number =>
  Number(a.path.endsWith('/*')) - Number(b.path.endsWith('/*')) || b.path.length - a.path.length;
const isSameKind = (a: PublicRoute, b: PublicRoute): boolean => (a.tokenOnly === true) === (b.tokenOnly === true);

/** What two routes both open, in the way of the old one. */
function commonRoute(route: PublicRoute, old: PublicRoute): PublicRoute | undefined {
  const narrow = [route, old].find(one => coversPath(route, one) && coversPath(old, one));
  const all = new Set([...methodsOf(route), ...methodsOf(old)]);
  const methods = [...all].filter(method => allows(route, method) && allows(old, method));
  return narrow && methods.length > 0 ? { path: narrow.path, methods, ...(old.tokenOnly === true && { tokenOnly: true }) } : undefined;
}

/** A path that is never public covers nothing. */
const coversRoute = (old: PublicRoute, route: PublicRoute): boolean =>
  isPublicRoutePath(old.path) && isSameKind(old, route) && coversPath(old, route) && methodsOf(route).every(method => allows(old, method));

function takeRoutes(next: readonly PublicRoute[], old: readonly PublicRoute[], waits: Waits): PublicRoute[] {
  // Any other path matches nothing, so it opens nothing and covers nothing.
  const before = old.filter(({ path }) => isPublicRoutePath(path)).sort(compareRoutes);
  return keep(next, before, route => {
    if (!isPublicRoutePath(route.path)) return false;
    const around = before.filter(one => isSameKind(one, route) && coversPath(one, route));
    const all = [...new Set(methodsOf(route))];
    const methods = all.filter(method => !around.some(one => allows(one, method)));
    if (methods.length === 0) return false;
    const kind = route.tokenOnly === true ? 'token_route' : 'public_route';
    return waits({ kind: methods.length < all.length ? 'more_methods' : kind, value: route.path, methods });
  }, commonRoute, coversRoute);
}

function takeGrants(next: readonly PolicyGrant[], old: readonly PolicyGrant[], isInvited: boolean, waits: Waits): PolicyGrant[] {
  const isOld = (grant: PolicyGrant): boolean => old.some(one => coversGrant(one, grant));
  return keep(next, old, grant => {
    const { subject, role } = grant;
    if (isOld(grant)) return false;
    if (subject.startsWith('app:')) return waits({ kind: 'app_grant', grant });
    if (role === 'admin') return waits({ kind: 'admin_grant', grant });
    if (subject.startsWith('source:')) return waits({ kind: 'source_grant', grant });
    // To let in a person or a group is the usual way. This one does the same as the default `members`.
    return isInvited && subject === 'members' && !isOld({ ...grant, role: 'user' }) && waits({ kind: 'members_grant', grant });
  }, commonGrant, coversGrant);
}

/** Whether a path goes on to the app although it is in the old list. In another spelling it is the same path. */
function isReopened(path: string, closedPaths: readonly string[]): boolean {
  const found = routePath(path, 'GET', { closedPaths });
  return !closedPaths.includes(path) && (!found.ok || found.kind === 'private');
}

/** A new app is compared with one that has the default `members` and nothing else. `shared` is another app at its route. */
function takeApp(app: PolicyApp, old: PolicyApp | undefined, shared: string | undefined, answer: (entry: Widening) => boolean): PolicyApp {
  if (!isThere(app)) return app;
  const waits: Waits = entry =>
    answer({ ...entry, canWait: old !== undefined || entry.kind !== 'check_path', app: app.id, environment: app.environment });
  const access: Record<string, unknown> = { ...app.access };
  const restore = (field: keyof PolicyAccess): void => {
    if (old && Object.hasOwn(old.access, field)) access[field] = old.access[field];
    else delete access[field];
  };
  const only = (kind: WideningKind, next: readonly string[], before: readonly string[] = []) =>
    next.filter(value => before.includes(value) || !waits({ kind, value }));

  const isShut = shared !== undefined && waits({ kind: 'route_shared', value: shared });
  const before = old?.access.default ?? 'members';
  const { foreignOrigins, frameable, resourcePolicy, cors, adminsMayOpen } = app.access;
  if (defaults.indexOf(app.access.default) > defaults.indexOf(before) && waits({ kind: 'wider_default', value: app.access.default })) access['default'] = before;
  access['publicRoutes'] = takeRoutes(app.access.publicRoutes, old?.access.publicRoutes ?? [], waits);
  if (foreignOrigins) access['foreignOrigins'] = only('foreign_origin', foreignOrigins, old?.access.foreignOrigins);
  if (frameable) access['frameable'] = only('frame_origin', frameable, old?.access.frameable);
  if (resourcePolicy === 'cross-origin' && old?.access.resourcePolicy !== resourcePolicy && waits({ kind: 'cross_origin' })) restore('resourcePolicy');
  if (cors === 'app' && old?.access.cors !== cors && waits({ kind: 'app_cors' })) restore('cors');
  const grants = takeGrants(app.grants, old?.grants ?? [], before === 'invited', waits);
  if (old?.access.adminsMayOpen === false && adminsMayOpen !== false && waits({ kind: 'admins_may_open' })) restore('adminsMayOpen');
  const checkPaths = app.checkPaths && only('check_path', app.checkPaths, old?.checkPaths);
  const closed = app.closedPaths ?? [];
  const reopened = [...new Set(old?.closedPaths)].filter(value => isReopened(value, closed) && waits({ kind: 'opened_path', value }));
  return {
    ...app, access: access as unknown as PolicyAccess, grants, ...(checkPaths && { checkPaths }),
    ...(reopened.length > 0 && { closedPaths: [...closed, ...reopened] }), ...(isShut && { state: 'off' as const }),
  };
}

function takeSignIn(next: PolicySignIn | undefined, old: PolicySignIn | undefined, waits: Waits): PolicySignIn | undefined {
  const [rules, before] = [signInRules(next), signInRules(old)];
  const lifetimes: Record<string, string | undefined> = { ...next?.lifetimes };
  const result: Record<string, unknown> = { ...next };
  for (const lifetime of ['home', 'app', 'admin', 'fresh'] as const) {
    const value = next?.lifetimes?.[lifetime] ?? defaultLifetimes[lifetime];
    if (rules[lifetime] <= before[lifetime] || !waits({ kind: 'longer_lifetime', lifetime, value })) continue;
    lifetimes[lifetime] = old?.lifetimes?.[lifetime] ?? defaultLifetimes[lifetime];
    result['lifetimes'] = lifetimes;
  }
  const isWeaker = secondFactors.indexOf(rules.secondFactor) < secondFactors.indexOf(before.secondFactor);
  if (isWeaker && waits({ kind: 'weaker_second_factor', value: rules.secondFactor })) result['secondFactor'] = before.secondFactor;
  if (before.failClosed && !rules.failClosed && waits({ kind: 'fails_open' })) result['failClosed'] = true;
  return next || Object.keys(result).length > 0 ? result : undefined;
}

const isAdmin = (person: PolicyPerson | undefined): boolean => person?.status === 'active' && person.groups.includes('admins');

/**
 * Put a document in force that was read by this package: lay the changes made at the gateway over it, and say what it opens
 * that was closed before. What waits keeps only what the old and the new document both give, and everything else of the
 * document counts at once. Call it again with the same document after a yes and after each change at the gateway.
 */
export function takePolicy(next: PolicyDocument, options: TakeOptions = {}): PolicyTaken {
  const { inForce, former = [], changes = [], hold = false, accepted = [] } = options;
  const seen = next.localSeen;
  const isKnown = seen !== undefined && changes.some(({ number, id }) => number === seen.number && id === seen.id);
  const people = new Map<string, number>(), apps = new Map<string, number>();
  for (const { number, takes } of changes) {
    if (!takes) continue;
    const [taken, key] = 'person' in takes ? [people, takes.person] : [apps, appKey(takes.app, takes.environment)];
    taken.set(key, Math.max(number, taken.get(key) ?? 0));
  }
  const waiting: Widening[] = [], opened: Widening[] = [];
  /** The document has taken the change in and gives the thing back. Otherwise it does not know the change yet. */
  const isBack = (change: number): boolean => isKnown && change <= seen.number;

  const yes = new Set(accepted.map(keyOf));
  const answers = new Map<string, boolean>();
  const waits = (entry: Widening): boolean => {
    const key = keyOf(entry);
    const known = answers.get(key);
    if (known !== undefined) return known;
    const answer = hold && entry.canWait && !yes.has(key);
    answers.set(key, answer);
    (answer ? waiting : opened).push(entry);
    return answer;
  };

  const oldPeople = new Map(inForce?.people.map(person => [person.id, person]));
  const byKey = (list: readonly PolicyApp[]) => new Map(list.map(app => [appKey(app.id, app.environment), app]));
  const [oldApps, nextApps] = [byKey(inForce?.apps.filter(isThere) ?? []), byKey(next.apps.filter(isThere))];
  const formerApps = byKey(former);
  /** Every app that has or had a route, in the order of their names. */
  const users = new Map<string, Set<string>>();
  for (const app of [...former, ...oldApps.values(), ...next.apps]) {
    const target = targetOf(app);
    users.set(target, (users.get(target) ?? new Set()).add(appKey(app.id, app.environment)));
  }
  function sharedWith(app: PolicyApp, key: string): string | undefined {
    const [old, target] = [oldApps.get(key), targetOf(app)];
    if (!isOpen(app) || old && isOpen(old) && targetOf(old) === target) return undefined;
    return [...users.get(target) ?? []].filter(other => other !== key).sort()[0];
  }

  const gone = (id: string): PolicyPerson => ({ id, status: 'removed', groups: [] });
  const named = next.people.map((person): PolicyPerson => {
    const change = people.get(person.id);
    if (change !== undefined) {
      if (person.status === 'active' && isBack(change)) waiting.push({ kind: 'person_back', canWait: true, person: person.id, change });
      people.delete(person.id);
      return gone(person.id);
    }
    const isNew = inForce !== undefined && isAdmin(person) && !isAdmin(oldPeople.get(person.id));
    if (!isNew || !waits({ kind: 'new_admin', canWait: true, person: person.id })) return person;
    return { ...person, groups: person.groups.filter(group => group !== 'admins') };
  });
  const claims = new Map(inForce?.groups.map(({ id, claim }) => [id, claim]));
  const groups = next.groups.map((group): PolicyGroup => {
    const { claim: value, ...rest } = group;
    const isNew = inForce !== undefined && value !== undefined && value !== claims.get(group.id);
    return isNew && waits({ kind: 'group_claim', canWait: true, group: group.id, value }) ? rest : group;
  });
  const signIn = inForce ? takeSignIn(next.signIn, inForce.signIn, entry => waits({ ...entry, canWait: true })) : next.signIn;
  const document: PolicyDocument = {
    ...next,
    // Without an entry such a person could still open an app for everyone who signed in.
    people: [...named, ...[...people.keys()].map(gone)],
    groups, ...(signIn && { signIn }),
    apps: next.apps.map((app): PolicyApp => {
      const key = appKey(app.id, app.environment);
      const change = apps.get(key);
      const isShut = app.state === 'off' || app.state === 'removed';
      if (change !== undefined && !isShut && app.state !== 'paused' && isBack(change)) {
        waiting.push({ kind: 'app_back', canWait: true, app: app.id, environment: app.environment, change });
      }
      const closed: PolicyApp = change === undefined || isShut ? app : { ...app, state: 'off' };
      return inForce ? takeApp(closed, oldApps.get(key) ?? formerApps.get(key), sharedWith(closed, key), waits) : closed;
    }),
  };
  const moved = [...oldApps].flatMap(([key, app]) => {
    const now = nextApps.get(key);
    return now && targetOf(now) === targetOf(app) ? [] : [app];
  });
  return { document, opened, waiting, former: moved, localChangesUnknown: seen !== undefined && !isKnown };
}
