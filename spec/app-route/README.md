# Requests to an app behind a gateway

The examples hold synthetic hosts and paths. A null result, or a request without a kind, is a refusal.

## Hosts

[Hosts](vectors/hosts.json) are compared in one form: lower-case ASCII, without port and without one trailing dot. Every label has 1 to 63 letters, digits and hyphens and neither starts nor ends with a hyphen. The whole name has at most 253 characters. A port is a decimal number from 1 to 65535 without leading zeros. Anything else names no app.

## Paths

[Paths](vectors/paths.json) are decided on and forwarded in one form. The input is the path without its query.

1. Hexadecimal digits of escapes are written in upper case. Escapes of letters, digits, `-`, `.`, `_` and `~` are decoded.
2. `.` and `..` segments are removed. Nothing else changes: slashes are not merged and an escaped slash stays escaped.
3. Refused are: a path that does not start with a slash, a raw character outside printable ASCII, a raw `?` or `#`, a zero byte or its escape, a backslash or its escape, a percent sign without two hexadecimal digits, an escaped percent sign followed by two hexadecimal digits in the result, and `..` above the root.
4. Refused is also a dot segment that a reader could find later: one written with escapes, one in front of a path parameter (`..;x`) and one beside an escaped slash.

The normal form of a normal form is the same text.

A return path has the same rules for its path and may have a query. Its normal form has no second slash and no escaped slash after the first one, so that no browser reads it as another host.

## Routes

[Requests](vectors/routes.json) are decided on the normal form, in this order:

1. A path below `/.ever/`, and `/.ever` itself, belongs to the gateway. With an escaped slash it is refused. Refused is also a path that is none of these but one in the most lenient reading, such as `//.ever/x`, `/.EVER/x`, `/.ever;a/x` and `/.ever%2Fx`, because a server behind the gateway could take it for a path of the gateway. That reading decodes every escape once, drops empty segments and path parameters, and ignores the letter case of ASCII letters.
2. A closed path is one that only the gateway itself calls. It is compared in the same lenient reading. So an app that is lenient cannot be reached through another spelling. The method does not matter.
3. A public route is an exact path or a prefix that ends in `/*`. Letter case counts and a prefix ends at a segment border. A path with an escaped slash that a public route covers is refused, whatever the method.
4. The method must be listed, letter for letter. A list that names GET also covers HEAD. Without a list it is GET or HEAD.
5. Of several fitting routes the exact one wins, then the longest prefix, then the first in the list.
6. Every other path is private.

A public route must itself be in normal form, without an escaped slash and without another `*`. It may not be `/`, `/*` or anything at or below `/.ever`, in any letter case. It may hold no empty segment, except after its last slash, and neither `;` nor `%3B`, because a server that drops these reads another path, such as `/admin` for `//admin`. Such a route matches nothing.

## Headers

[Fields](vectors/headers.json) of an outside request are kept or removed. `kept` lists the positions that remain, in their order.

1. Names are compared without letter case and with `_` read as `-`, because some servers give an app both under one key. A name with any character other than letters, digits and `-` is removed, so a name with `_` never passes.
2. Removed are all names that start with `X-Ever-`, except the signed fields between apps: `X-Ever-Client-IP`, `X-Ever-Timestamp`, `X-Ever-Signature`, `X-Ever-Signature-256`, `X-Ever-Delivery`, `X-Ever-Token`, `X-Ever-Email-Signature` and names that start with `X-Ever-Works-`.
3. Removed are `Forwarded`, `X-Real-IP`, all names that start with `X-Forwarded-`, and `X-Original-URL` and `X-Rewrite-URL`, from which some frameworks take another path than the one decided on. So are `CF-Connecting-IP`, `True-Client-IP`, `X-Client-IP`, `X-Cluster-Client-IP` and `Fastly-Client-IP`, from which many apps read the address of the caller, and `Proxy`, from which some programs take their own outgoing proxy.
4. Removed are the names that the caller of the function refuses: those the app trusts from its gateway and those that steer the hosting platform.
5. Removed on a public route are `X-HTTP-Method-Override`, `X-HTTP-Method` and `X-Method-Override`. Otherwise a route that is public for `POST` alone would also reach what the app does on `DELETE`. On a private route they pass.
6. Removed are the fields named in `Connection`, then `Connection` itself, `Keep-Alive`, `Proxy-Connection`, `Proxy-Authorization` and `Transfer-Encoding`. `Upgrade` stays only for an accepted upgrade.
7. A token of the gateway starts with `evg_`. An `Authorization` value that holds one is removed, also when it stands in another scheme or inside a basic sign-in. Only `Bearer` followed by the token alone is a form to verify. Any other form that holds one is answered with 401, like a wrong token. Inside a longer token the prefix has no meaning.

## Cookies

[Cookies](vectors/cookies.json) of the gateway are `__Host-ever_app`, `__Host-ever_home` and `__Host-ever_state`. A gateway on plain HTTP on one computer uses `ever_app_local`, `ever_home_local` and `ever_state_local`. Each profile reads only its own names.

1. A request with two cookies of one such name is refused with `bad_cookie`, in one header or in several, with equal values or different ones.
2. The app gets all cookies except those names and any name that starts with `__Host-ever_` or `__Secure-ever_` in any letter case.
3. A `Set-Cookie` of the app with such a name is dropped, also when the name is empty and the value starts like one. From every other one the `Domain` attribute is removed.

## Address of the caller

[Addresses](vectors/addresses.json) come from the peer of the connection. When the peer lies in a named range, the last address of the last `X-Forwarded-For` counts instead. If that is no address, the peer counts. A header from any other peer changes nothing.

An IPv4 address in its mapped form is written as IPv4. A long address is written in its short form in lower case, without a zone. A range covers one family only. A range of length zero, or any other that covers all of IPv4, is invalid and ignored. A port after the address and brackets around a long address are accepted.

## Requests from other origins

[Origins](vectors/origins.json) are compared as scheme, host and port, without letter case and without the standard port of the scheme. The text `null`, a list, or a value with a path, a user or an address in brackets is no origin.

1. `GET`, `HEAD` and `OPTIONS`, written exactly so, need no check. Every other method and every upgrade is checked.
2. The own origin passes.
3. A host of another app of the same gateway, with the same scheme and port, passes only with a grant to this app. Without one the answer is `cross_app_denied`, also when its origin is listed.
4. Any other origin passes only when it is listed. A listed value counts only as an `https` origin, and covers no host below it. Otherwise the answer is `origin_refused`.
5. Without `Origin`, `Sec-Fetch-Site` decides: only `same-origin` and `none` pass. `same-site` never does, because other customers can stand on the same site.
6. Without both, only a request that is decided by a bearer token passes.

A change on a page of the gateway itself needs the same origin and the form token of the session.

A preflight is an `OPTIONS` request with `Access-Control-Request-Method`. Steps 2 to 4 decide it. The answer is 204 with the origin, the method and the names as asked, or 403 with the code. A method or a name that is no token is refused with `origin_refused`. An app may answer preflights itself.

### Who may read an answer

Requests that only read are not refused, and all apps of one domain are one site to a browser. So the gateway decides about every answer of the app, whatever the method was:

1. `Access-Control-Allow-Origin` and `Access-Control-Allow-Credentials` of the app are removed.
2. If steps 2 to 4 allow the origin of the request, both are set, with that origin and `true`.
3. For any other origin, and without one, only a single field with the value `*` stays, without credentials. Two such fields, or `*` among other values, do not.
4. `Origin` is added to `Vary` when the second rule named an origin. It is also added to every other answer, with and without an origin in the request, while at least one other app has a grant to this one or at least one origin is listed. It goes into the first `Vary`, or into a new one, unless a `Vary` holds it or `*`. Otherwise a cache could give the answer for one page to another.

All other fields pass, also `Access-Control-Expose-Headers`. When the app answers such questions itself, all its fields pass.

## Protective fields

[Answers](vectors/answers.json) of an app get `Cross-Origin-Resource-Policy: same-origin`, `X-Content-Type-Options: nosniff` and `Content-Security-Policy: frame-ancestors 'self'`, each only when the app did not set its own. Any policy with `frame-ancestors`, and an `X-Frame-Options` value that browsers follow, counts as its own rule for frames. A policy without that rule stays, and the added one stands beside it. The app can open itself to named `https` origins and to resource requests from other origins.
