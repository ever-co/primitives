# Changelog

## 0.2.1

While a wider document waits, the list of public routes no longer has a route that another one covers. Before, taking the same document again could add one. No request was treated differently.

## 0.2.0

Say what a new document opens that was closed before, such as a public route, a new administrator or a longer session. If you want, each of these waits until somebody says yes at the gateway, while the rest of the document counts at once. The same function lays the changes made at the gateway itself over the document, so an older document does not give a removed person or a closed app back.

To upgrade: write the route of an app in its one spelling, so that two apps with the same route are found. A `service` is `http://<name>.<namespace>:<port>` with two names in small letters and always with the port, `inner` is a host as in `host`, and a `binding` has capital letters, digits and `_`. A document with any other form is refused with `form`.

## 0.1.0

Initial release. The signed document of a gateway: reading and writing it in parts, its checks, a new key or owner, who has which role in an app, calls between apps, and the age of a document.
