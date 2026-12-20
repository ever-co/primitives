# Changelog

## 0.5.1

Refuse a path that only a lenient server reads as one of the gateway, such as `//.ever/x`, `/.EVER/x` and `/.ever;a/x`. Until now such a path went on to the app, and a server behind the gateway that merges slashes, drops parameters or ignores letter case could take it for a path of the gateway. A public route at such a path is no valid route any more.

## 0.5.0

While another app has a grant or an origin is listed, every answer names `Origin` in `Vary`, also an answer to a request without an origin. Until now a cache could give such an answer to a page that may read it, or keep one with the name of a reader from the others.

Upgrade: set `granted` in the origin rules to false for an app to which no other app has a grant. Without the field, rules with `peer` count as rules with a grant. `readableBy` may now give `Vary` alone.

## 0.4.0

Add the decision who may read an answer of the app. An answer that names whatever origin asked no longer opens the app to another one.

## 0.3.0

Add the decision about requests from other origins, the answer to preflights, and the protective fields of an answer.

## 0.2.0

Add the fields of a request that may reach an app, the separation of cookies, and the address of the caller. A public route that lists GET now also covers HEAD.

## 0.1.0

Initial release. One normal form for hosts and paths, refusal of ambiguous forms, and the decision between
reserved, closed, public and private paths.
