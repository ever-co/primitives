// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod document;
mod policy;
mod shape;
mod signed;
mod time;

pub use document::{
    AppRoute, AppSignIn, HeaderNames, KnowsBlock, Lifetimes, LocalSeen, OpenBlock, PolicyAccess,
    PolicyApp, PolicyCors, PolicyDefault, PolicyDocument, PolicyGrant, PolicyGroup, PolicyMode,
    PolicyPerson, PolicyRoute, PolicySignIn, PolicyState, ResourcePolicy, SecondFactor, SignInMode,
    check_policy,
};
pub use policy::{Policy, PolicyAge, PolicyCaller, PolicyRight, SignInRules};
pub use shape::Problem;
pub use signed::{
    HeadKind, NextKey, PolicyExpected, PolicyHead, PolicyPart, PolicyRead, PolicyReason,
    PolicyRefusal, PolicyWritten, SignedHead, read_policy, read_policy_head, write_policy,
};
