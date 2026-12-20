# ever-app-route

Decide what a request is when one gateway stands in front of several web apps. The crate has no dependencies, no I/O and no types of a web framework. It gives the same answers as `@ever-co/app-route` on the [shared examples](https://github.com/ever-co/primitives/tree/develop/spec/app-route).

```rust
use ever_app_route::{PathKind, PathRules, PublicRoute, normalize_host, route_path};
# fn example() -> Result<(), ever_app_route::BadPath> {
let public = [PublicRoute::new("/share/*", &["GET"])];
let rules = PathRules { public_routes: &public, closed_paths: &["/events/member-removed"] };

assert_eq!(normalize_host("Notes.Example.com.:443").as_deref(), Some("notes.example.com"));
let decision = route_path("/%73hare/./abc", "GET", &rules)?;
assert_eq!((decision.path.as_str(), decision.kind), ("/share/abc", PathKind::Public));
assert!(route_path("/share/%2e%2e/admin", "GET", &rules).is_err());
# Ok(())
# }
# example().unwrap();
```

Take the host from the connection, never from a forwarding header of a client. Decide on the returned path and forward that path with the unchanged query. Answer a `Gateway` path yourself and a `Closed` path as if nothing were there. A path that only a lenient server reads as one of the gateway, such as `//.ever/x` or `/.EVER/x`, is refused. A `Private` path needs a session, a `Public` one does not. `token_only` marks a public route whose callers the app checks itself.

## Headers, cookies and the caller

```rust
use ever_app_route::{
    CookieProfile, HeaderRules, Peer, TrustedEntry, caller_address, filter_request_headers, split_cookies,
};
# fn example() -> Result<(), ever_app_route::BadCookie> {
let cookies = split_cookies(&["theme=dark; __Host-ever_app=s1"], CookieProfile::Web)?;
assert_eq!((cookies.app, cookies.forward.as_deref()), (Some("s1"), Some("theme=dark")));

let fields = [("Accept", "*/*"), ("X-Ever-Identity", "forged"), ("Remote_User", "admin")];
let rules = HeaderRules { refused_names: &["Remote-User"], ..HeaderRules::default() };
assert_eq!(filter_request_headers(&fields, &rules), [&fields[0]]);

let entry = TrustedEntry { ranges: &["10.0.0.0/8"], local_socket: false };
let caller = caller_address(Peer::Address("10.0.0.2"), &["192.0.2.1, 203.0.113.9"], &entry);
assert_eq!(caller.map(|address| address.to_string()).as_deref(), Some("203.0.113.9"));
# Ok(())
# }
# example().unwrap();
```

Read the caller and the authorization first, filter the fields, and add the fields of the gateway last. Set `public_route` on a public route, so that no field names another method than the one you decided on. For an accepted upgrade write a new `Connection: Upgrade`. Verify the token of `Authorization::Gateway` and answer 401 to `Misplaced`. Pass each `Set-Cookie` of an answer through `filter_set_cookie`. Use `local_socket` only when nothing but the entry can open the socket.

## Requests from other origins

```rust
use ever_app_route::{OriginRefusal, OriginRequest, OriginRules, check_origin};

let rules = OriginRules {
    own: "https://notes.example.com",
    peer: &|host| (host == "tasks.example.com").then_some(false),
    granted: false,
    listed: &["https://partner.example"],
};
let send = |origin| {
    let origin = Some(origin);
    check_origin(&OriginRequest { method: "POST", origin, ..OriginRequest::default() }, &rules)
};
assert_eq!(send("https://partner.example"), Ok(()));
assert_eq!(send("https://tasks.example.com"), Err(OriginRefusal::CrossAppDenied));
assert_eq!(send("https://elsewhere.example"), Err(OriginRefusal::OriginRefused));
```

Answer preflights with `answer_preflight` before you look for a session. Call `check_origin` for every request, before you use a cookie. Set `bearer` only when the request is decided by a bearer token alone. `check_own_page` guards the forms of the gateway itself. `readable_by` gives the fields that let an allowed page read an answer that the gateway writes. `protective_headers` gives the fields to append to an answer of the app. Append them, and never replace a field of the app by one of them.

Send every answer of the app through `readable_answer`, also one to `GET` and one on a public route, because requests that only read are not refused. It takes away the fields with which an app names its readers itself, and names an origin only when `check_origin` would let it change something. An app keeps its own fields only when its document says that it answers such questions itself.

Set `granted` to false only when no other app has a grant to this one. While one has, or while an origin is listed, every answer says in `Vary` that it depends on the origin, so that no cache gives the answer for one page to another.

Give hosts and paths as text. A request head that is not ASCII is refused by every function.
