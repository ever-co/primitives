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

`routePath` answers one of four kinds. `gateway` is a path below `/.ever/`, which the gateway answers itself. A path that only a lenient server reads as one of these, such as `//.ever/x` or `/.EVER/x`, is refused. `closed` is a path that only the gateway may call: answer it as if nothing were there. `public` needs no session. `private` needs one. `tokenOnly` marks a public route whose callers the app checks itself.

A public route is an exact path or a prefix that ends in `/*`. `/share/*` covers `/share/` and everything below it, and not `/share`. An exact path wins over a prefix and a longer prefix wins over a shorter one. A route in a form that `isPublicRoutePath` refuses matches nothing. A list that names GET also covers HEAD, and without `methods` a route is public for both.

`normalizeReturnPath` checks the place to return to after a sign-in, so that a link cannot lead to another host.

## Headers, cookies and the caller

```ts
import {
  callerAddress, filterRequestHeaders, filterSetCookie, readAuthorization, splitCookies, type HeaderField,
} from '@ever-co/app-route';

function forward(fields: HeaderField[], cookies: string[], peer: string, forwardedFor: string[], publicRoute: boolean) {
  const session = splitCookies(cookies);
  if (!session.ok) return session.code;
  const caller = callerAddress(peer, forwardedFor, { ranges: ['10.0.0.0/8'] });
  const kept = filterRequestHeaders(fields, { refusedNames: ['Remote-User'], publicRoute })
    .filter(([name]) => name.toLowerCase() !== 'cookie');
  if (session.forward !== null) kept.push(['Cookie', session.forward]);
  if (caller !== null) kept.push(['X-Forwarded-For', caller]);
  return { session: session.app, kept };
}
```

`filterRequestHeaders` drops every field that an app could take for a word of its gateway, the fields of one connection and those named in `Connection`. Name the fields the app trusts and those that steer your hosting platform in `refusedNames`. Set `publicRoute` on a public route, so that no field names another method than the one you decided on. Read the address of the caller and the authorization first, and add the fields of the gateway last. For an accepted upgrade write a new `Connection: Upgrade`.

`readAuthorization` finds tokens of the gateway, which start with `evg_`. Verify the given token. Answer 401 when the owner is the gateway and the token is null.

`splitCookies` takes the cookies of the gateway out of the request and refuses a doubled one with `bad_cookie`. Pass each `Set-Cookie` of an answer through `filterSetCookie`.

`callerAddress` believes a forwarding header only from an entry that you name. Check its ranges with `isAddressRange` when they are configured. Use `localSocket` only when nothing but the entry can open the socket.

## Requests from other origins

```ts
import {
  answerPreflight, checkOrigin, protectiveHeaders, readableAnswer, type OriginRules,
} from '@ever-co/app-route';

const grants = new Map([['tasks.example.com', true], ['other.example.com', false]]);
const rules: OriginRules = {
  self: 'https://notes.example.com',
  peer: host => grants.get(host),
  granted: [...grants.values()].includes(true),
  listed: ['https://partner.example'],
};

answerPreflight({
  method: 'OPTIONS', origin: 'https://partner.example', requestMethod: 'POST', requestHeaders: null,
}, rules).kind; // 'allow'
checkOrigin({
  method: 'POST', origin: 'https://other.example.com', fetchSite: 'same-site', bearer: false,
}, rules); // { ok: false, code: 'cross_app_denied' }
readableAnswer(
  [['Access-Control-Allow-Origin', 'https://other.example.com']], 'https://other.example.com', rules,
); // [['Vary', 'Origin']]
protectiveHeaders([['Content-Type', 'text/html']]).length; // 3
```

Answer preflights before you look for a session. Call `checkOrigin` for every request, before you use a cookie. Set `bearer` only when the request is decided by a bearer token alone. `checkOwnPage` guards the forms of the gateway itself. `readableBy` gives the fields that let an allowed page read an answer that the gateway writes. `protectiveHeaders` gives the fields to append to an answer of the app. Append them, and never replace a field of the app by one of them.

Send every answer of the app through `readableAnswer`, also one to `GET` and one on a public route, because requests that only read are not refused. It takes away the fields with which an app names its readers itself, and names an origin only when `checkOrigin` would let it change something. An app keeps its own fields only when its document says that it answers such questions itself.

Set `granted` to false only when no other app has a grant to this one. While one has, or while an origin is listed, every answer says in `Vary` that it depends on the origin, so that no cache gives the answer for one page to another.

See the [rules and examples](https://github.com/ever-co/primitives/tree/develop/spec/app-route).
