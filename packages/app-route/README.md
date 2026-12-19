# @ever-co/app-route

Decide what a request is when one gateway stands in front of several web apps. The package has no I/O and no types of a web framework. Two programs that use it read a host and a path in the same way.

```ts
import { normalizeHost, routePath, type PathRules } from '@ever-co/app-route';

const rules: PathRules = {
  publicRoutes: [{ path: '/share/*', methods: ['GET'] }, { path: '/hooks/billing', methods: ['POST'], tokenOnly: true }],
  closedPaths: ['/events/member-removed'],
};

function classify(hostHeader: string, target: string, method: string) {
  const host = normalizeHost(hostHeader);
  if (host === null) return 'unknown host';
  const decision = routePath(target.split('?', 1)[0]!, method, rules);
  return decision.ok ? decision.kind : decision.code;
}
```

`normalizeHost` gives the key for an exact lookup. Take the host from the connection, never from a forwarding header of a client.

`normalizePath` gives the one form of a path. Decide on that form and forward that form, together with the unchanged query. It refuses with `bad_path` whatever two programs could read differently.

`routePath` answers one of four kinds. `gateway` is a path below `/.ever/`, which the gateway answers itself. `closed` is a path that only the gateway may call: answer it as if nothing were there. `public` needs no session. `private` needs one. `tokenOnly` marks a public route whose callers the app checks itself.

A public route is an exact path or a prefix that ends in `/*`. `/share/*` covers `/share/` and everything below it, and not `/share`. An exact path wins over a prefix and a longer prefix wins over a shorter one. A route in a form that `isPublicRoutePath` refuses matches nothing. Without `methods` a route is public for GET and HEAD.

`normalizeReturnPath` checks the place to return to after a sign-in, so that a link cannot lead to another host.

See the [rules and examples](https://github.com/ever-co/primitives/tree/develop/spec/app-route).
