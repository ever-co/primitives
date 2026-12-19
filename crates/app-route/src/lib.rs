// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod address;
mod answers;
mod cookies;
mod headers;
mod host;
mod origins;
mod path;
mod routes;

pub use address::{Peer, TrustedEntry, caller_address, is_address_range};
pub use answers::{AnswerRules, ResourcePolicy, protective_headers};
pub use cookies::{BadCookie, CookieProfile, Cookies, filter_set_cookie, split_cookies};
pub use headers::{Authorization, HeaderRules, filter_request_headers, read_authorization};
pub use host::normalize_host;
pub use origins::{
    AnsweredBy, OriginRefusal, OriginRequest, OriginRules, PeerLookup, Preflight, PreflightRequest,
    answer_preflight, check_origin, check_own_page, normalize_origin, readable_answer, readable_by,
};
pub use path::{BadPath, normalize_path, normalize_return_path};
pub use routes::{
    PathKind, PathRules, PublicRoute, RouteDecision, is_public_route_path, route_path,
};
