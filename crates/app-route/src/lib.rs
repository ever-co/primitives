// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod host;
mod path;
mod routes;

pub use host::normalize_host;
pub use path::{BadPath, normalize_path, normalize_return_path};
pub use routes::{
    PathKind, PathRules, PublicRoute, RouteDecision, is_public_route_path, route_path,
};
