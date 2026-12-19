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

1. A path below `/.ever/`, and `/.ever` itself, belongs to the gateway. With an escaped slash it is refused, also when the escaped slash would be the border of the reserved name.
2. A closed path is one that only the gateway itself calls. It is compared in the most lenient reading: every escape decoded once, empty segments and path parameters dropped, letter case of ASCII letters ignored. So an app that is lenient cannot be reached through another spelling. The method does not matter.
3. A public route is an exact path or a prefix that ends in `/*`. Letter case counts and a prefix ends at a segment border. A path with an escaped slash that a public route covers is refused, whatever the method.
4. The method must be listed, letter for letter. Without a list it is GET or HEAD.
5. Of several fitting routes the exact one wins, then the longest prefix, then the first in the list.
6. Every other path is private.

A public route must itself be in normal form, without an escaped slash and without another `*`. It may not be `/`, `/*` or anything at or below `/.ever`. It may hold no empty segment, except after its last slash, and neither `;` nor `%3B`, because a server that drops these reads another path, such as `/admin` for `//admin`. Such a route matches nothing.
