# API report

## dist/index.d.cts

```ts
/** The programs in front of the gateway whose forwarding header is believed. */
interface TrustedEntry {
  /** Addresses, or ranges such as `10.0.0.0/8`. A range in a wrong form is ignored. */
  readonly ranges?: readonly string[];
  /** Believe a peer without an address, on a local socket that only the entry can open. */
  readonly localSocket?: boolean;
}
/** Check one entry of `TrustedEntry.ranges` at configuration time. A range that covers everybody is refused. */
export declare function isAddressRange(text: string): boolean;
/**
 * Name the one address a request came from: the peer, or the last address that a trusted entry added to
 * `X-Forwarded-For`. A header from any other peer is never believed. Null means that no address is known.
 */
export declare function callerAddress(peer: string | null, forwardedFor: readonly string[], entry?: TrustedEntry): string | null;
type CookieDecision = {
  readonly ok: false;
  readonly code: 'bad_cookie';
} | {
  readonly ok: true;
  /** The session of this app, the session of the home and the running sign-in. Null when absent. */
  readonly app: string | null;
  readonly home: string | null;
  readonly state: string | null;
  /** The cookies of the app, as one header value. Null when there are none. */
  readonly forward: string | null;
};
/** Plain HTTP on one computer has no `__Host-` cookies, so a local gateway uses names of its own. */
type CookieProfile = 'web' | 'local';
/** Separate the cookies of the gateway from those of the app. A doubled gateway cookie is refused. */
export declare function splitCookies(headers: readonly string[], profile?: CookieProfile): CookieDecision;
/**
 * Check one `Set-Cookie` value of an app. Null means that it must be dropped, because the name belongs to the
 * gateway. A `Domain` attribute is removed, so that the cookie stays on the host of the app.
 */
export declare function filterSetCookie(value: string): string | null;
type HeaderField = readonly [name: string, value: string];
interface HeaderRules {
  /**
   * More names that never come from outside: those the app trusts from its gateway, and those that steer
   * the hosting platform.
   */
  readonly refusedNames?: readonly string[];
  /** The gateway accepted the upgrade of this request, so `Upgrade` is forwarded. */
  readonly upgrade?: boolean;
  /** The route is public, so a field that names another method than the one decided on is removed. */
  readonly publicRoute?: boolean;
}
interface Authorization {
  readonly owner: 'gateway' | 'app';
  /** The token to verify. Null for a value of the app, and for a gateway token in a form that is never accepted. */
  readonly token: string | null;
}
/** Tell a token of this gateway from a value of the app. A gateway token is never forwarded, in any form. */
export declare function readAuthorization(value: string): Authorization;
/**
 * Keep the fields of an outside request that the app may see, in their order. Cookies are handled separately.
 * Add the fields of the gateway afterwards.
 */
export declare function filterRequestHeaders<Field extends HeaderField>(fields: readonly Field[], rules?: HeaderRules): Field[];
/**
 * Reduce a host to the form used for an exact lookup: lower case, without port and without one trailing dot.
 * Null means that the value can name no app. A bracketed address is never the host of an app.
 */
export declare function normalizeHost(raw: string): string | null;
type PathDecision = {
  readonly ok: true;
  readonly path: string;
} | {
  readonly ok: false;
  readonly code: 'bad_path';
};
/**
 * Bring the path of a request, without its query, to the one form that is decided on and forwarded.
 * Raw characters outside printable ASCII, a query and a fragment are refused.
 */
export declare function normalizePath(raw: string): PathDecision;
/**
 * Accept the place to return to after a sign-in: a path of the same host with an optional query.
 * Null means that a browser could read it as another host, or that the path is refused.
 */
export declare function normalizeReturnPath(raw: string): string | null;
interface PublicRoute {
  /** An exact path, or a prefix that ends in `/*`. */
  readonly path: string;
  /** Method names in upper case. GET also covers HEAD. Defaults to GET. */
  readonly methods?: readonly string[];
  /** The app checks the caller itself, so no session is looked at. */
  readonly tokenOnly?: boolean;
}
interface PathRules {
  readonly publicRoutes?: readonly PublicRoute[];
  /** Paths that only the gateway may call, such as those of events, incoming mail and schedules. */
  readonly closedPaths?: readonly string[];
}
type RouteDecision = {
  readonly ok: false;
  readonly code: 'bad_path';
} | {
  readonly ok: true;
  /** The one form to decide on and to forward. */
  readonly path: string;
  /** `gateway` is answered here and `closed` as if nothing were there. The others go to the app. */
  readonly kind: 'gateway' | 'closed' | 'public' | 'private';
  readonly tokenOnly: boolean;
};
/**
 * Check the form of a public route. The root, everything below it and the reserved paths are never public.
 * An empty segment and a path parameter are refused, because some servers drop them and so read another path.
 */
export declare function isPublicRoutePath(path: string): boolean;
/** Decide what the path of a request is before any session or policy is read. */
export declare function routePath(raw: string, method: string, rules?: PathRules): RouteDecision;
export type { Authorization, CookieDecision, CookieProfile, HeaderField, HeaderRules, PathDecision, PathRules, PublicRoute, RouteDecision, TrustedEntry };
```

## dist/index.d.ts

```ts
/** The programs in front of the gateway whose forwarding header is believed. */
interface TrustedEntry {
  /** Addresses, or ranges such as `10.0.0.0/8`. A range in a wrong form is ignored. */
  readonly ranges?: readonly string[];
  /** Believe a peer without an address, on a local socket that only the entry can open. */
  readonly localSocket?: boolean;
}
/** Check one entry of `TrustedEntry.ranges` at configuration time. A range that covers everybody is refused. */
export declare function isAddressRange(text: string): boolean;
/**
 * Name the one address a request came from: the peer, or the last address that a trusted entry added to
 * `X-Forwarded-For`. A header from any other peer is never believed. Null means that no address is known.
 */
export declare function callerAddress(peer: string | null, forwardedFor: readonly string[], entry?: TrustedEntry): string | null;
type CookieDecision = {
  readonly ok: false;
  readonly code: 'bad_cookie';
} | {
  readonly ok: true;
  /** The session of this app, the session of the home and the running sign-in. Null when absent. */
  readonly app: string | null;
  readonly home: string | null;
  readonly state: string | null;
  /** The cookies of the app, as one header value. Null when there are none. */
  readonly forward: string | null;
};
/** Plain HTTP on one computer has no `__Host-` cookies, so a local gateway uses names of its own. */
type CookieProfile = 'web' | 'local';
/** Separate the cookies of the gateway from those of the app. A doubled gateway cookie is refused. */
export declare function splitCookies(headers: readonly string[], profile?: CookieProfile): CookieDecision;
/**
 * Check one `Set-Cookie` value of an app. Null means that it must be dropped, because the name belongs to the
 * gateway. A `Domain` attribute is removed, so that the cookie stays on the host of the app.
 */
export declare function filterSetCookie(value: string): string | null;
type HeaderField = readonly [name: string, value: string];
interface HeaderRules {
  /**
   * More names that never come from outside: those the app trusts from its gateway, and those that steer
   * the hosting platform.
   */
  readonly refusedNames?: readonly string[];
  /** The gateway accepted the upgrade of this request, so `Upgrade` is forwarded. */
  readonly upgrade?: boolean;
  /** The route is public, so a field that names another method than the one decided on is removed. */
  readonly publicRoute?: boolean;
}
interface Authorization {
  readonly owner: 'gateway' | 'app';
  /** The token to verify. Null for a value of the app, and for a gateway token in a form that is never accepted. */
  readonly token: string | null;
}
/** Tell a token of this gateway from a value of the app. A gateway token is never forwarded, in any form. */
export declare function readAuthorization(value: string): Authorization;
/**
 * Keep the fields of an outside request that the app may see, in their order. Cookies are handled separately.
 * Add the fields of the gateway afterwards.
 */
export declare function filterRequestHeaders<Field extends HeaderField>(fields: readonly Field[], rules?: HeaderRules): Field[];
/**
 * Reduce a host to the form used for an exact lookup: lower case, without port and without one trailing dot.
 * Null means that the value can name no app. A bracketed address is never the host of an app.
 */
export declare function normalizeHost(raw: string): string | null;
type PathDecision = {
  readonly ok: true;
  readonly path: string;
} | {
  readonly ok: false;
  readonly code: 'bad_path';
};
/**
 * Bring the path of a request, without its query, to the one form that is decided on and forwarded.
 * Raw characters outside printable ASCII, a query and a fragment are refused.
 */
export declare function normalizePath(raw: string): PathDecision;
/**
 * Accept the place to return to after a sign-in: a path of the same host with an optional query.
 * Null means that a browser could read it as another host, or that the path is refused.
 */
export declare function normalizeReturnPath(raw: string): string | null;
interface PublicRoute {
  /** An exact path, or a prefix that ends in `/*`. */
  readonly path: string;
  /** Method names in upper case. GET also covers HEAD. Defaults to GET. */
  readonly methods?: readonly string[];
  /** The app checks the caller itself, so no session is looked at. */
  readonly tokenOnly?: boolean;
}
interface PathRules {
  readonly publicRoutes?: readonly PublicRoute[];
  /** Paths that only the gateway may call, such as those of events, incoming mail and schedules. */
  readonly closedPaths?: readonly string[];
}
type RouteDecision = {
  readonly ok: false;
  readonly code: 'bad_path';
} | {
  readonly ok: true;
  /** The one form to decide on and to forward. */
  readonly path: string;
  /** `gateway` is answered here and `closed` as if nothing were there. The others go to the app. */
  readonly kind: 'gateway' | 'closed' | 'public' | 'private';
  readonly tokenOnly: boolean;
};
/**
 * Check the form of a public route. The root, everything below it and the reserved paths are never public.
 * An empty segment and a path parameter are refused, because some servers drop them and so read another path.
 */
export declare function isPublicRoutePath(path: string): boolean;
/** Decide what the path of a request is before any session or policy is read. */
export declare function routePath(raw: string, method: string, rules?: PathRules): RouteDecision;
export type { Authorization, CookieDecision, CookieProfile, HeaderField, HeaderRules, PathDecision, PathRules, PublicRoute, RouteDecision, TrustedEntry };
```
