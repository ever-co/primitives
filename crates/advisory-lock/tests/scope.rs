// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

//! Conformance for scoped lock keys.
//!
//! Expected values quote `adr/001-tenancy.md` (`workspace/projects/ever-primitives/build/adr/`):
//! - `:11` "Every repository method receives an explicit tenant scope. An organization-scoped
//!   operation requires both tenant and organization. **A missing organization never means all
//!   organizations.** … include scope in updates, deletes, locks and conflict keys."
//! - `:23` "233 core entity classes inherit a nullable scope column … 0 of the 444 migration files ever
//!   tightened a scope column; and 287 `IsNull()` call sites" read the null on purpose.
//! - `:28-29` option A: "give `global` a validation path and a read rule, so a null scope is a declared
//!   case and 'a missing organization never means all organizations' survives unchanged".
//!
//! Nothing here is taken from the crate under test.

use ever_advisory_lock::{Domain, KeySpace, LockError, Member, Scope, Seed, derive_key, lock_name};

type Failure = Box<dyn std::error::Error>;

fn seed() -> Seed {
    Seed::new(0x4556_4552_5f44_3138)
}

fn domain() -> Domain {
    Domain::new("gauzy_table").unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn a_global_scope_is_a_named_case_and_not_an_empty_string() -> Result<(), Failure> {
    // ADR-001:28-29 option A "give `global` a validation path … so a null scope is a declared case".
    let member = Scope::Global.member("orders")?;
    assert_eq!(member.name(), "orders#global");
    assert_eq!(
        lock_name(&domain(), &member),
        "gauzy_table:orders#global",
        "a global lock is visible as a global lock in pg_locks"
    );
    assert_eq!(Scope::Global.render(), "global");
    Ok(())
}

#[test]
fn a_missing_organization_is_the_tenant_alone_and_never_every_organization() -> Result<(), Failure>
{
    // ADR-001:11 "A missing organization never means all organizations."
    let tenant_only = Scope::tenant("T0", None)?;
    assert_eq!(tenant_only.render(), "tenant=T0");
    let member = tenant_only.member("orders")?;
    assert_eq!(member.name(), "orders#tenant=T0");

    // It is not the global lock, and it is not a wildcard: neither name contains a star, a bare
    // separator or the word "all".
    let global_member = Scope::Global.member("orders")?;
    assert_ne!(member, global_member);
    assert_ne!(
        derive_key(&domain(), &member, seed()),
        derive_key(&domain(), &global_member, seed()),
        "a tenant with no organization must not contend on the global lock"
    );
    for forbidden in ["*", "%", "all", "#*"] {
        assert!(
            !member.name().contains(forbidden),
            "{} would match more than one scope",
            member.name()
        );
    }
    Ok(())
}

#[test]
fn both_parts_are_required_for_an_organization_scoped_lock() -> Result<(), Failure> {
    // ADR-001:11 "An organization-scoped operation requires both tenant and organization."
    let scoped = Scope::tenant("T0", Some("o-7"))?;
    assert_eq!(scoped.render(), "tenant=T0,organization=o-7");
    let member = scoped.member("orders")?;
    let tenant_only = Scope::tenant("T0", None)?.member("orders")?;
    assert_ne!(member, tenant_only);
    assert_ne!(
        derive_key(&domain(), &member, seed()),
        derive_key(&domain(), &tenant_only, seed()),
        "an organization lock and a tenant lock are different resources"
    );
    Ok(())
}

#[test]
fn two_tenants_never_share_a_scoped_lock() -> Result<(), Failure> {
    let a = Scope::tenant("T0", Some("o-7"))?.member("orders")?;
    let b = Scope::tenant("t0", Some("o-7"))?.member("orders")?;
    assert_ne!(
        a, b,
        "tenant ids are case-sensitive, as the stored scope is"
    );
    assert_ne!(
        derive_key(&domain(), &a, seed()),
        derive_key(&domain(), &b, seed())
    );
    assert_eq!(derive_key(&domain(), &a, seed()).space(), KeySpace::BigInt);
    Ok(())
}

#[test]
fn a_scope_id_that_could_reach_into_another_scope_is_refused() -> Result<(), Failure> {
    // A tenant or organization id is written straight into the hashed name, so a separator or a
    // delimiter inside it would let one scope describe another resource.
    assert_eq!(
        Scope::tenant("", None).err(),
        Some(LockError::InvalidMember)
    );
    assert_eq!(
        Scope::tenant("T=0", None).err(),
        Some(LockError::InvalidMember),
        "'=' would make the rendered name ambiguous"
    );
    assert_eq!(
        Scope::tenant("T,0", None).err(),
        Some(LockError::InvalidMember),
        "',' separates scope parts"
    );
    assert_eq!(
        Scope::tenant("T#0", None).err(),
        Some(LockError::InvalidMember),
        "'#' separates the resource from the scope"
    );
    assert_eq!(
        Scope::tenant("T:0", None).err(),
        Some(LockError::InvalidMember),
        "':' is the domain separator"
    );
    assert_eq!(
        Scope::tenant("T0", Some("o=7")).err(),
        Some(LockError::InvalidMember)
    );
    let long = "t".repeat(129);
    assert_eq!(
        Scope::tenant(&long, None).err(),
        Some(LockError::InvalidMember),
        "a scope id stays short enough to read in one pg_locks line"
    );
    Ok(())
}

#[test]
fn a_scoped_resource_is_not_the_unscoped_resource() -> Result<(), Failure> {
    // ADR-001:11 puts scope "in … locks and conflict keys": a lock that does not name the scope is a
    // different resource from one that does, so a scoped writer cannot inherit an unscoped lock.
    let scoped = Scope::tenant("T0", None)?.member("orders")?;
    let plain = Member::new("orders").unwrap_or_else(|error| panic!("{error}"));
    assert_ne!(scoped, plain);
    assert_ne!(
        derive_key(&domain(), &scoped, seed()),
        derive_key(&domain(), &plain, seed())
    );
    Ok(())
}
