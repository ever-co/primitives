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
interface AnswerRules {
  /** `https` origins whose pages may show the app in a frame, besides its own. */
  readonly frameable?: readonly string[];
  readonly resourcePolicy?: 'same-origin' | 'cross-origin';
}
/** The fields to add to an answer on a route that is not public. What the app set itself stays as it is. */
export declare function protectiveHeaders(fields: readonly HeaderField[], rules?: AnswerRules): HeaderField[];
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
/**
 * Reduce a host to the form used for an exact lookup: lower case, without port and without one trailing dot.
 * Null means that the value can name no app. A bracketed address is never the host of an app.
 */
export declare function normalizeHost(raw: string): string | null;
interface OriginRules {
  /** The web origin of the app, such as `https://notes.example.com`. */
  readonly self: string;
  /**
   * Look up another app of the same gateway by its host. True and false tell whether it has a grant to this
   * app. Undefined means that the host is no app.
   */
  readonly peer?: (host: string) => boolean | undefined;
  /**
   * Whether any other app has a grant to this app. Every answer then says that it depends on the origin. Unless you
   * say false, this is so as soon as there is a `peer`.
   */
  readonly granted?: boolean | undefined;
  /** `https` origins of other sites whose pages may call the app. */
  readonly listed?: readonly string[];
}
interface OriginRequest {
  readonly method: string;
  /** The request asks for a WebSocket or another upgrade. */
  readonly upgrade?: boolean;
  /** The values as received. Null when the field is absent. */
  readonly origin: string | null;
  readonly fetchSite: string | null;
  /** The gateway acts on a bearer token and not on a cookie. */
  readonly bearer: boolean;
}
type OriginRefusal = 'origin_refused' | 'cross_app_denied';
type OriginDecision = {
  readonly ok: true;
} | {
  readonly ok: false;
  readonly code: OriginRefusal;
};
interface PreflightRequest {
  readonly method: string;
  readonly origin: string | null;
  /** `Access-Control-Request-Method` and `Access-Control-Request-Headers`. Null when absent. */
  readonly requestMethod: string | null;
  readonly requestHeaders: string | null;
}
type PreflightDecision =
/** This is an ordinary request. */
{
  readonly kind: 'none';
} |
/** The app answers preflights itself. Forward this one without a person. */
{
  readonly kind: 'forward';
} | {
  readonly kind: 'allow';
  readonly status: 204;
  readonly headers: readonly HeaderField[];
} | {
  readonly kind: 'refuse';
  readonly status: 403;
  readonly code: OriginRefusal;
};
/**
 * Write a web origin in the form used for comparison: lower case, without the standard port of its scheme.
 * Null stands for anything else, also for the opaque origin `null`.
 */
export declare function normalizeOrigin(raw: string): string | null;
/**
 * Decide whether a page may send this request to the app. Apply it to every request before a session is used.
 * Being on the same site is never a reason to pass.
 */
export declare function checkOrigin(request: OriginRequest, rules: OriginRules): OriginDecision;
/**
 * Check a request to a page of the gateway itself. A change is accepted only from a page of the same origin that
 * sent the form token of the session.
 */
export declare function checkOwnPage(method: string, origin: string | null, self: string, validFormToken: boolean): OriginDecision;
/**
 * The fields that let an allowed origin read an answer of the gateway itself. For any other origin, and without one,
 * only `Vary`, and only if other origins may read the answers of the app.
 */
export declare function readableBy(origin: string | null, rules: OriginRules): HeaderField[];
/**
 * Give the fields of an answer of the app after the decision who may read it. Apply it to every answer, whatever
 * the method was and also without an origin. An app may say `*`, but only the gateway names an origin or lets the
 * session be used. When the app answers such questions itself, its fields stay as they are.
 */
export declare function readableAnswer(fields: readonly HeaderField[], origin: string | null, rules: OriginRules, answeredBy?: 'gateway' | 'app'): HeaderField[];
/** Answer the question a browser asks before a request to another origin. It needs no session. */
export declare function answerPreflight(request: PreflightRequest, rules: OriginRules, answeredBy?: 'gateway' | 'app'): PreflightDecision;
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
export type { AnswerRules, Authorization, CookieDecision, CookieProfile, HeaderField, HeaderRules, OriginDecision, OriginRefusal, OriginRequest, OriginRules, PathDecision, PathRules, PreflightDecision, PreflightRequest, PublicRoute, RouteDecision, TrustedEntry };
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
interface AnswerRules {
  /** `https` origins whose pages may show the app in a frame, besides its own. */
  readonly frameable?: readonly string[];
  readonly resourcePolicy?: 'same-origin' | 'cross-origin';
}
/** The fields to add to an answer on a route that is not public. What the app set itself stays as it is. */
export declare function protectiveHeaders(fields: readonly HeaderField[], rules?: AnswerRules): HeaderField[];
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
/**
 * Reduce a host to the form used for an exact lookup: lower case, without port and without one trailing dot.
 * Null means that the value can name no app. A bracketed address is never the host of an app.
 */
export declare function normalizeHost(raw: string): string | null;
interface OriginRules {
  /** The web origin of the app, such as `https://notes.example.com`. */
  readonly self: string;
  /**
   * Look up another app of the same gateway by its host. True and false tell whether it has a grant to this
   * app. Undefined means that the host is no app.
   */
  readonly peer?: (host: string) => boolean | undefined;
  /**
   * Whether any other app has a grant to this app. Every answer then says that it depends on the origin. Unless you
   * say false, this is so as soon as there is a `peer`.
   */
  readonly granted?: boolean | undefined;
  /** `https` origins of other sites whose pages may call the app. */
  readonly listed?: readonly string[];
}
interface OriginRequest {
  readonly method: string;
  /** The request asks for a WebSocket or another upgrade. */
  readonly upgrade?: boolean;
  /** The values as received. Null when the field is absent. */
  readonly origin: string | null;
  readonly fetchSite: string | null;
  /** The gateway acts on a bearer token and not on a cookie. */
  readonly bearer: boolean;
}
type OriginRefusal = 'origin_refused' | 'cross_app_denied';
type OriginDecision = {
  readonly ok: true;
} | {
  readonly ok: false;
  readonly code: OriginRefusal;
};
interface PreflightRequest {
  readonly method: string;
  readonly origin: string | null;
  /** `Access-Control-Request-Method` and `Access-Control-Request-Headers`. Null when absent. */
  readonly requestMethod: string | null;
  readonly requestHeaders: string | null;
}
type PreflightDecision =
/** This is an ordinary request. */
{
  readonly kind: 'none';
} |
/** The app answers preflights itself. Forward this one without a person. */
{
  readonly kind: 'forward';
} | {
  readonly kind: 'allow';
  readonly status: 204;
  readonly headers: readonly HeaderField[];
} | {
  readonly kind: 'refuse';
  readonly status: 403;
  readonly code: OriginRefusal;
};
/**
 * Write a web origin in the form used for comparison: lower case, without the standard port of its scheme.
 * Null stands for anything else, also for the opaque origin `null`.
 */
export declare function normalizeOrigin(raw: string): string | null;
/**
 * Decide whether a page may send this request to the app. Apply it to every request before a session is used.
 * Being on the same site is never a reason to pass.
 */
export declare function checkOrigin(request: OriginRequest, rules: OriginRules): OriginDecision;
/**
 * Check a request to a page of the gateway itself. A change is accepted only from a page of the same origin that
 * sent the form token of the session.
 */
export declare function checkOwnPage(method: string, origin: string | null, self: string, validFormToken: boolean): OriginDecision;
/**
 * The fields that let an allowed origin read an answer of the gateway itself. For any other origin, and without one,
 * only `Vary`, and only if other origins may read the answers of the app.
 */
export declare function readableBy(origin: string | null, rules: OriginRules): HeaderField[];
/**
 * Give the fields of an answer of the app after the decision who may read it. Apply it to every answer, whatever
 * the method was and also without an origin. An app may say `*`, but only the gateway names an origin or lets the
 * session be used. When the app answers such questions itself, its fields stay as they are.
 */
export declare function readableAnswer(fields: readonly HeaderField[], origin: string | null, rules: OriginRules, answeredBy?: 'gateway' | 'app'): HeaderField[];
/** Answer the question a browser asks before a request to another origin. It needs no session. */
export declare function answerPreflight(request: PreflightRequest, rules: OriginRules, answeredBy?: 'gateway' | 'app'): PreflightDecision;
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
export type { AnswerRules, Authorization, CookieDecision, CookieProfile, HeaderField, HeaderRules, OriginDecision, OriginRefusal, OriginRequest, OriginRules, PathDecision, PathRules, PreflightDecision, PreflightRequest, PublicRoute, RouteDecision, TrustedEntry };
```
