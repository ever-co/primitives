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

Take the host from the connection, never from a forwarding header of a client. Decide on the returned path and forward that path with the unchanged query. Answer a `Gateway` path yourself and a `Closed` path as if nothing were there. A `Private` path needs a session, a `Public` one does not. `token_only` marks a public route whose callers the app checks itself.

Give hosts and paths as text. A request head that is not ASCII is refused by every function.
