# API report

## dist/index.d.cts

```ts
import { PublicRoute } from "@ever-co/app-route";
type Block = Readonly<Record<string, unknown>>;
/** What is wrong with a document, and where, as a JSON Pointer. */
interface Problem {
  /** `protocol` and `field_unknown`: this reader is too old for the document. `form`: anything else. */
  readonly reason: 'field_unknown' | 'form' | 'protocol';
  readonly path: string;
}
/** Who may open an app without a grant, from the fewest people to everybody. */
type PolicyDefault = 'invited' | 'members' | 'signed-in' | 'public';
interface PolicyAccess {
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
interface PolicyGrant {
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
type PolicyState = 'ready' | 'deploying' | 'needsSetup' | 'paused' | 'off' | 'removed';
interface PolicyApp {
  readonly id: string;
  readonly environment: string;
  readonly host: string;
  /** Where the gateway finds the app. Exactly one field. A service is `http://<name>.<namespace>:<port>`. */
  readonly route: {
    readonly binding: string;
  } | {
    readonly inner: string;
  } | {
    readonly service: string;
  } | {
    readonly port: number;
  };
  readonly access: PolicyAccess;
  readonly signIn?: {
    readonly mode: 'identity' | 'headers' | 'oidc' | 'own';
    readonly headers?: {
      readonly user?: string;
      readonly email?: string;
      readonly name?: string;
      readonly roles?: string;
    };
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
interface PolicyPerson {
  readonly id: string;
  /** Only `active` has rights. With any other word, such as `paused`, the person is a visitor like everyone else. */
  readonly status: string;
  /** Groups by their id, and the built-in groups `admins` and `members`. */
  readonly groups: readonly string[];
}
interface PolicyGroup {
  readonly id: string;
  readonly name: string;
  /** Name of the group at the place where people sign in. */
  readonly claim?: string;
}
/** How people sign in at the gateway. What is left out has its default, see `SignInRules`. */
interface PolicySignIn {
  readonly lifetimes?: {
    readonly home?: string;
    readonly app?: string;
    readonly admin?: string;
    readonly fresh?: string;
  };
  readonly secondFactor?: SecondFactor;
  readonly failClosed?: boolean;
}
/** Who needs a second proof beside the first one, from nobody to everybody. */
type SecondFactor = 'off' | 'admins' | 'everyone';
/** Everything that one gateway decides from. */
interface PolicyDocument {
  readonly protocol: 1;
  /** The gateway that this document is for. */
  readonly gateway: string;
  /** It only goes up. */
  readonly version: number;
  /** The last change made at the gateway that this document has taken in. */
  readonly localSeen?: {
    readonly number: number;
    readonly id: string;
  };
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
type OpenBlock = 'limits' | 'services';
/**
 * Say whether you know every field of `limits` or of the `services` of an app, and whether all of them are right. It is
 * asked only about a block that is not empty. Without this function these blocks have to be empty.
 */
type KnowsBlock = (name: OpenBlock, value: Block) => boolean;
/** The first problem of a document, or undefined if it has none. */
export declare function checkPolicy(value: unknown, knows?: KnowsBlock): Problem | undefined;
/** Who wants to open an app. */
type PolicyCaller = {
  readonly kind: 'person';
  readonly id: string;
  /** Id of the way in which the person signed in this time. */
  readonly source?: string;
  /** The address that this source states as verified. */
  readonly verifiedMail?: string;
  /** Names of groups that this source stated this time. Give them only if you trust the source for groups. */
  readonly statedGroups?: readonly string[];
} | {
  readonly kind: 'agent' | 'service';
  readonly id: string;
} |
/** Somebody who did not sign in. */
{
  readonly kind: 'nobody';
};
interface PolicyRight {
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
 * keep working, unless `signIn.failClosed` is true.
 */
type PolicyAge = 'expired' | 'fresh' | 'stale';
/** How people sign in, with every default. Times are in milliseconds. */
interface SignInRules {
  /** A session of the gateway's own pages ends after so long without use. Without a word of the document 30 days. */
  readonly home: number;
  /** A session of an app ends after so long without use. 7 days. */
  readonly app: number;
  /** An administrator signs in again after so long. 24 hours. */
  readonly admin: number;
  /** A dangerous action needs a sign-in that is no older. 10 minutes. */
  readonly fresh: number;
  /** `admins`. */
  readonly secondFactor: SecondFactor;
  /** Whether nobody gets in any more with an expired document. False. */
  readonly failClosed: boolean;
}
/** A policy document with its lookups. It never changes: make a new one for each version and each change at the gateway. */
export declare class Policy {
  #private;
  readonly document: PolicyDocument;
  readonly signIn: SignInRules;
  /** Take a document that was read by this package, or checked by `checkPolicy`. */
  constructor(document: PolicyDocument);
  /** The app at a host in its normal form. */
  appAt(host: string): PolicyApp | undefined;
  app(id: string, environment: string): PolicyApp | undefined;
  /** A person who is not in the document may still have signed in, for example to an app that is open to everyone. */
  person(id: string): PolicyPerson | undefined;
  /**
   * What somebody may do in an app at this time, in milliseconds since 1970. All grants add up. Undefined: nothing. The
   * state of the app does not count here.
   */
  rightOf(app: PolicyApp, caller: PolicyCaller, now: number): PolicyRight | undefined;
  /**
   * Whether the app at a host has a grant to call this app. Undefined: there is no app of this gateway. A grant to an app
   * counts for the same environment only, so that a preview cannot call the app that people use.
   */
  peer(app: PolicyApp, host: string, now: number): boolean | undefined;
  /** Whether any other app has a grant to call this app. */
  hasPeer(app: PolicyApp, now: number): boolean;
  /** Whether only reading requests pass. */
  isReadOnly(app: PolicyApp, now: number): boolean;
  age(now: number): PolicyAge;
}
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
type PolicyReason = 'field_unknown' | 'form' | 'gateway' | 'hash' | 'owner' | 'part_missing' | 'protocol' | 'signature' | 'version' | 'workspace';
interface PolicyRefusal {
  readonly ok: false;
  readonly reason: PolicyReason;
  /** The field of the document, as a JSON Pointer. */
  readonly path?: string;
}
/** The key that signs the next documents. */
interface NextKey {
  /** A public JWK. */
  readonly key: Block;
  /** The new owner, if the owner changes too. */
  readonly owner?: string;
}
/** The signed head of a policy document. */
interface PolicyHead {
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
interface SignedHead {
  readonly head: Uint8Array;
  /** Signature of the pinned key over the bytes of the head. */
  readonly signature: Uint8Array;
  /** Signature of the key in `next` over the same bytes, if the head has `next`. */
  readonly nextSignature?: Uint8Array;
}
/** What a gateway knows before a document comes. */
interface PolicyExpected {
  readonly gateway: string;
  readonly workspace: string;
  readonly owner: string;
  /** The pinned key, as a public JWK. */
  readonly key: Block;
  /** The highest version that this gateway has ever seen. */
  readonly newerThan: number;
}
/** Say whether a signature over these bytes is from this key. An error counts as no. */
type VerifySignature = (key: Block, signature: Uint8Array, bytes: Uint8Array) => boolean | Promise<boolean>;
type HeadRead = {
  readonly ok: true;
  readonly head: PolicyHead;
} | PolicyRefusal;
type PolicyRead = {
  readonly ok: true;
  readonly policy: Policy;
  /** Pin `next` when the document is in force, and from then on no other key. */
  readonly head: PolicyHead;
} | PolicyRefusal;
type PolicyWritten = {
  readonly ok: true;
  /** The bytes to sign. */
  readonly head: Uint8Array;
  readonly parts: readonly {
    readonly digest: string;
    readonly bytes: Uint8Array;
  }[];
} | PolicyRefusal;
/**
 * Read the head of a document, to learn which parts to fetch. A document that cannot be taken is refused before anything
 * is fetched.
 */
export declare function readPolicyHead(signed: SignedHead, expected: PolicyExpected, verify: VerifySignature): Promise<HeadRead>;
/** Read a whole document from its signed head and its parts, or refuse all of it. */
export declare function readPolicy(signed: SignedHead, partOf: (digest: string) => Uint8Array | undefined, expected: PolicyExpected, verify: VerifySignature, knows?: KnowsBlock): Promise<PolicyRead>;
/** Write a document as parts of at most 1 MiB and the head to sign. With `next` sign the head with both keys. */
export declare function writePolicy(document: PolicyDocument, options?: {
  next?: NextKey;
  knows?: KnowsBlock;
}): Promise<PolicyWritten>;
/** A change that an administrator made at the gateway itself. */
interface LocalChange {
  /** It goes up with every change. */
  readonly number: number;
  /** A random id, because a store that began anew counts from the beginning again. */
  readonly id: string;
  /** The person who was removed, or the app that was closed. Left out for any other change, such as the end of all sessions. */
  readonly takes?: {
    readonly person: string;
  } | {
    readonly app: string;
    readonly environment: string;
  };
}
type WideningKind =
/** A document gives back what a change at the gateway took. It always waits. */
'person_back' | 'app_back' | 'new_admin' | 'group_claim' | 'longer_lifetime' | 'weaker_second_factor' | 'fails_open' | 'route_shared' | 'wider_default' | 'public_route' | 'token_route' | 'more_methods' | 'foreign_origin' | 'frame_origin' | 'cross_origin' | 'app_cors' | 'source_grant' | 'app_grant' | 'admin_grant' | 'members_grant' | 'admins_may_open' | 'check_path' | 'opened_path';
/** One thing that a document opens. Two of them are the same if all their fields are. */
interface Widening {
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
interface TakeOptions {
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
interface PolicyTaken {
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
/**
 * Put a document in force that was read by this package: lay the changes made at the gateway over it, and say what it opens
 * that was closed before. What waits keeps only what the old and the new document both give, and everything else of the
 * document counts at once. Call it again with the same document after a yes and after each change at the gateway.
 */
export declare function takePolicy(next: PolicyDocument, options?: TakeOptions): PolicyTaken;
export type { Block, HeadRead, KnowsBlock, LocalChange, NextKey, OpenBlock, PolicyAccess, PolicyAge, PolicyApp, PolicyCaller, PolicyDefault, PolicyDocument, PolicyExpected, PolicyGrant, PolicyGroup, PolicyHead, PolicyPerson, PolicyRead, PolicyReason, PolicyRefusal, PolicyRight, PolicySignIn, PolicyState, PolicyTaken, PolicyWritten, Problem, SecondFactor, SignInRules, SignedHead, TakeOptions, VerifySignature, Widening, WideningKind };
```

## dist/index.d.ts

```ts
import { PublicRoute } from "@ever-co/app-route";
type Block = Readonly<Record<string, unknown>>;
/** What is wrong with a document, and where, as a JSON Pointer. */
interface Problem {
  /** `protocol` and `field_unknown`: this reader is too old for the document. `form`: anything else. */
  readonly reason: 'field_unknown' | 'form' | 'protocol';
  readonly path: string;
}
/** Who may open an app without a grant, from the fewest people to everybody. */
type PolicyDefault = 'invited' | 'members' | 'signed-in' | 'public';
interface PolicyAccess {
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
interface PolicyGrant {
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
type PolicyState = 'ready' | 'deploying' | 'needsSetup' | 'paused' | 'off' | 'removed';
interface PolicyApp {
  readonly id: string;
  readonly environment: string;
  readonly host: string;
  /** Where the gateway finds the app. Exactly one field. A service is `http://<name>.<namespace>:<port>`. */
  readonly route: {
    readonly binding: string;
  } | {
    readonly inner: string;
  } | {
    readonly service: string;
  } | {
    readonly port: number;
  };
  readonly access: PolicyAccess;
  readonly signIn?: {
    readonly mode: 'identity' | 'headers' | 'oidc' | 'own';
    readonly headers?: {
      readonly user?: string;
      readonly email?: string;
      readonly name?: string;
      readonly roles?: string;
    };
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
interface PolicyPerson {
  readonly id: string;
  /** Only `active` has rights. With any other word, such as `paused`, the person is a visitor like everyone else. */
  readonly status: string;
  /** Groups by their id, and the built-in groups `admins` and `members`. */
  readonly groups: readonly string[];
}
interface PolicyGroup {
  readonly id: string;
  readonly name: string;
  /** Name of the group at the place where people sign in. */
  readonly claim?: string;
}
/** How people sign in at the gateway. What is left out has its default, see `SignInRules`. */
interface PolicySignIn {
  readonly lifetimes?: {
    readonly home?: string;
    readonly app?: string;
    readonly admin?: string;
    readonly fresh?: string;
  };
  readonly secondFactor?: SecondFactor;
  readonly failClosed?: boolean;
}
/** Who needs a second proof beside the first one, from nobody to everybody. */
type SecondFactor = 'off' | 'admins' | 'everyone';
/** Everything that one gateway decides from. */
interface PolicyDocument {
  readonly protocol: 1;
  /** The gateway that this document is for. */
  readonly gateway: string;
  /** It only goes up. */
  readonly version: number;
  /** The last change made at the gateway that this document has taken in. */
  readonly localSeen?: {
    readonly number: number;
    readonly id: string;
  };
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
type OpenBlock = 'limits' | 'services';
/**
 * Say whether you know every field of `limits` or of the `services` of an app, and whether all of them are right. It is
 * asked only about a block that is not empty. Without this function these blocks have to be empty.
 */
type KnowsBlock = (name: OpenBlock, value: Block) => boolean;
/** The first problem of a document, or undefined if it has none. */
export declare function checkPolicy(value: unknown, knows?: KnowsBlock): Problem | undefined;
/** Who wants to open an app. */
type PolicyCaller = {
  readonly kind: 'person';
  readonly id: string;
  /** Id of the way in which the person signed in this time. */
  readonly source?: string;
  /** The address that this source states as verified. */
  readonly verifiedMail?: string;
  /** Names of groups that this source stated this time. Give them only if you trust the source for groups. */
  readonly statedGroups?: readonly string[];
} | {
  readonly kind: 'agent' | 'service';
  readonly id: string;
} |
/** Somebody who did not sign in. */
{
  readonly kind: 'nobody';
};
interface PolicyRight {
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
 * keep working, unless `signIn.failClosed` is true.
 */
type PolicyAge = 'expired' | 'fresh' | 'stale';
/** How people sign in, with every default. Times are in milliseconds. */
interface SignInRules {
  /** A session of the gateway's own pages ends after so long without use. Without a word of the document 30 days. */
  readonly home: number;
  /** A session of an app ends after so long without use. 7 days. */
  readonly app: number;
  /** An administrator signs in again after so long. 24 hours. */
  readonly admin: number;
  /** A dangerous action needs a sign-in that is no older. 10 minutes. */
  readonly fresh: number;
  /** `admins`. */
  readonly secondFactor: SecondFactor;
  /** Whether nobody gets in any more with an expired document. False. */
  readonly failClosed: boolean;
}
/** A policy document with its lookups. It never changes: make a new one for each version and each change at the gateway. */
export declare class Policy {
  #private;
  readonly document: PolicyDocument;
  readonly signIn: SignInRules;
  /** Take a document that was read by this package, or checked by `checkPolicy`. */
  constructor(document: PolicyDocument);
  /** The app at a host in its normal form. */
  appAt(host: string): PolicyApp | undefined;
  app(id: string, environment: string): PolicyApp | undefined;
  /** A person who is not in the document may still have signed in, for example to an app that is open to everyone. */
  person(id: string): PolicyPerson | undefined;
  /**
   * What somebody may do in an app at this time, in milliseconds since 1970. All grants add up. Undefined: nothing. The
   * state of the app does not count here.
   */
  rightOf(app: PolicyApp, caller: PolicyCaller, now: number): PolicyRight | undefined;
  /**
   * Whether the app at a host has a grant to call this app. Undefined: there is no app of this gateway. A grant to an app
   * counts for the same environment only, so that a preview cannot call the app that people use.
   */
  peer(app: PolicyApp, host: string, now: number): boolean | undefined;
  /** Whether any other app has a grant to call this app. */
  hasPeer(app: PolicyApp, now: number): boolean;
  /** Whether only reading requests pass. */
  isReadOnly(app: PolicyApp, now: number): boolean;
  age(now: number): PolicyAge;
}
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
type PolicyReason = 'field_unknown' | 'form' | 'gateway' | 'hash' | 'owner' | 'part_missing' | 'protocol' | 'signature' | 'version' | 'workspace';
interface PolicyRefusal {
  readonly ok: false;
  readonly reason: PolicyReason;
  /** The field of the document, as a JSON Pointer. */
  readonly path?: string;
}
/** The key that signs the next documents. */
interface NextKey {
  /** A public JWK. */
  readonly key: Block;
  /** The new owner, if the owner changes too. */
  readonly owner?: string;
}
/** The signed head of a policy document. */
interface PolicyHead {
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
interface SignedHead {
  readonly head: Uint8Array;
  /** Signature of the pinned key over the bytes of the head. */
  readonly signature: Uint8Array;
  /** Signature of the key in `next` over the same bytes, if the head has `next`. */
  readonly nextSignature?: Uint8Array;
}
/** What a gateway knows before a document comes. */
interface PolicyExpected {
  readonly gateway: string;
  readonly workspace: string;
  readonly owner: string;
  /** The pinned key, as a public JWK. */
  readonly key: Block;
  /** The highest version that this gateway has ever seen. */
  readonly newerThan: number;
}
/** Say whether a signature over these bytes is from this key. An error counts as no. */
type VerifySignature = (key: Block, signature: Uint8Array, bytes: Uint8Array) => boolean | Promise<boolean>;
type HeadRead = {
  readonly ok: true;
  readonly head: PolicyHead;
} | PolicyRefusal;
type PolicyRead = {
  readonly ok: true;
  readonly policy: Policy;
  /** Pin `next` when the document is in force, and from then on no other key. */
  readonly head: PolicyHead;
} | PolicyRefusal;
type PolicyWritten = {
  readonly ok: true;
  /** The bytes to sign. */
  readonly head: Uint8Array;
  readonly parts: readonly {
    readonly digest: string;
    readonly bytes: Uint8Array;
  }[];
} | PolicyRefusal;
/**
 * Read the head of a document, to learn which parts to fetch. A document that cannot be taken is refused before anything
 * is fetched.
 */
export declare function readPolicyHead(signed: SignedHead, expected: PolicyExpected, verify: VerifySignature): Promise<HeadRead>;
/** Read a whole document from its signed head and its parts, or refuse all of it. */
export declare function readPolicy(signed: SignedHead, partOf: (digest: string) => Uint8Array | undefined, expected: PolicyExpected, verify: VerifySignature, knows?: KnowsBlock): Promise<PolicyRead>;
/** Write a document as parts of at most 1 MiB and the head to sign. With `next` sign the head with both keys. */
export declare function writePolicy(document: PolicyDocument, options?: {
  next?: NextKey;
  knows?: KnowsBlock;
}): Promise<PolicyWritten>;
/** A change that an administrator made at the gateway itself. */
interface LocalChange {
  /** It goes up with every change. */
  readonly number: number;
  /** A random id, because a store that began anew counts from the beginning again. */
  readonly id: string;
  /** The person who was removed, or the app that was closed. Left out for any other change, such as the end of all sessions. */
  readonly takes?: {
    readonly person: string;
  } | {
    readonly app: string;
    readonly environment: string;
  };
}
type WideningKind =
/** A document gives back what a change at the gateway took. It always waits. */
'person_back' | 'app_back' | 'new_admin' | 'group_claim' | 'longer_lifetime' | 'weaker_second_factor' | 'fails_open' | 'route_shared' | 'wider_default' | 'public_route' | 'token_route' | 'more_methods' | 'foreign_origin' | 'frame_origin' | 'cross_origin' | 'app_cors' | 'source_grant' | 'app_grant' | 'admin_grant' | 'members_grant' | 'admins_may_open' | 'check_path' | 'opened_path';
/** One thing that a document opens. Two of them are the same if all their fields are. */
interface Widening {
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
interface TakeOptions {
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
interface PolicyTaken {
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
/**
 * Put a document in force that was read by this package: lay the changes made at the gateway over it, and say what it opens
 * that was closed before. What waits keeps only what the old and the new document both give, and everything else of the
 * document counts at once. Call it again with the same document after a yes and after each change at the gateway.
 */
export declare function takePolicy(next: PolicyDocument, options?: TakeOptions): PolicyTaken;
export type { Block, HeadRead, KnowsBlock, LocalChange, NextKey, OpenBlock, PolicyAccess, PolicyAge, PolicyApp, PolicyCaller, PolicyDefault, PolicyDocument, PolicyExpected, PolicyGrant, PolicyGroup, PolicyHead, PolicyPerson, PolicyRead, PolicyReason, PolicyRefusal, PolicyRight, PolicySignIn, PolicyState, PolicyTaken, PolicyWritten, Problem, SecondFactor, SignInRules, SignedHead, TakeOptions, VerifySignature, Widening, WideningKind };
```
