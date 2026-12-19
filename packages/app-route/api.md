# API report

## dist/index.d.cts

```ts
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
  /** Method names in upper case. Defaults to GET and HEAD. */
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
export type { PathDecision, PathRules, PublicRoute, RouteDecision };
```

## dist/index.d.ts

```ts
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
  /** Method names in upper case. Defaults to GET and HEAD. */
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
export type { PathDecision, PathRules, PublicRoute, RouteDecision };
```
