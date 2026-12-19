// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::document::{
    PolicyApp, PolicyDefault, PolicyDocument, PolicyGrant, PolicyMode, PolicyPerson,
};
use crate::time::{span_of, time_of};
use std::collections::{HashMap, HashSet};

/// Who wants to open an app.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PolicyCaller<'a> {
    Person {
        id: &'a str,
        /// Id of the way in which the person signed in this time.
        source: Option<&'a str>,
        /// The address that this source states as verified.
        verified_mail: Option<&'a str>,
    },
    Agent(&'a str),
    Service(&'a str),
    /// Somebody who did not sign in.
    Nobody,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyRight<'a> {
    /// `user` first, then `admin`, then the roles of the app in its own order. Empty for a visitor of a public
    /// app: tell the app no person, also if you know one.
    pub roles: Vec<&'a str>,
    /// The role `admin` comes from the group `admins` and from no grant. Write down that the app was opened
    /// this way.
    pub via_admins: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PolicyAge {
    Fresh,
    /// Show a warning.
    Stale,
    /// Nothing new is offered, such as invitations and wider rights. People keep working, unless the workspace
    /// wants it otherwise.
    Expired,
}

/// Whether an end has come. Nobody reads an end that is no time, so it counts as over.
fn is_over(until: Option<&str>, now: u64) -> bool {
    until.is_some_and(|until| now >= time_of(until).unwrap_or_default())
}

/// The domain of an address with exactly one `@`.
fn domain_of(mail: &str) -> Option<String> {
    let (name, domain) = mail.split_once('@')?;
    (!name.is_empty() && !domain.contains('@')).then(|| domain.to_ascii_lowercase())
}

impl PolicyGrant {
    fn is_for(&self, caller: PolicyCaller<'_>, groups: &[String], admins_may_open: bool) -> bool {
        let subject = self.subject.as_str();
        let (id, source, mail) = match caller {
            PolicyCaller::Nobody => return false,
            PolicyCaller::Agent(id) => return subject == id && subject.starts_with("agt_"),
            PolicyCaller::Service(id) => return subject == id && subject.starts_with("svc_"),
            PolicyCaller::Person {
                id,
                source,
                verified_mail,
            } => (id, source, verified_mail),
        };
        if subject == "admins" && !admins_may_open {
            return false;
        }
        if matches!(subject, "admins" | "members") || subject.starts_with("grp_") {
            return groups.contains(&self.subject);
        }
        if subject.starts_with("per_") {
            return subject == id;
        }
        let source = source.filter(|source| !source.is_empty());
        source.is_some_and(|source| subject.strip_prefix("source:") == Some(source))
            && (self.mail_domain.is_none() || self.mail_domain == mail.and_then(domain_of))
    }
}

/// A policy document with its lookups. It never changes: make a new one for each version and each change at the
/// gateway.
#[derive(Clone, Debug)]
pub struct Policy {
    document: PolicyDocument,
    hosts: HashMap<String, usize>,
    apps: HashMap<String, usize>,
    people: HashMap<String, usize>,
}

fn index<T>(entries: &[T], name_of: impl Fn(&T) -> String) -> HashMap<String, usize> {
    let names = entries.iter().map(name_of);
    names.enumerate().map(|(at, name)| (name, at)).collect()
}

fn app_name(id: &str, environment: &str) -> String {
    format!("{id} {environment}")
}

impl Policy {
    /// Take a document that was read by this crate, or given by `check_policy`.
    #[must_use]
    pub fn new(document: PolicyDocument) -> Self {
        Self {
            hosts: index(&document.apps, |app| app.host.clone()),
            apps: index(&document.apps, |app| app_name(&app.id, &app.environment)),
            people: index(&document.people, |person| person.id.clone()),
            document,
        }
    }

    #[must_use]
    pub const fn document(&self) -> &PolicyDocument {
        &self.document
    }

    /// The app at a host in its normal form.
    #[must_use]
    pub fn app_at(&self, host: &str) -> Option<&PolicyApp> {
        self.document.apps.get(*self.hosts.get(host)?)
    }

    #[must_use]
    pub fn app(&self, id: &str, environment: &str) -> Option<&PolicyApp> {
        let at = self.apps.get(&app_name(id, environment))?;
        self.document.apps.get(*at)
    }

    /// A person who is not in the document may still have signed in, for example to an app that is open to
    /// everyone.
    #[must_use]
    pub fn person(&self, id: &str) -> Option<&PolicyPerson> {
        self.document.people.get(*self.people.get(id)?)
    }

    /// What somebody may do in an app at this time, in milliseconds since 1970. All grants add up. `None`:
    /// nothing. The state of the app does not count here.
    #[must_use]
    pub fn right_of<'a>(
        &self,
        app: &'a PolicyApp,
        caller: PolicyCaller<'_>,
        now: u64,
    ) -> Option<PolicyRight<'a>> {
        let (is_person, person) = match caller {
            PolicyCaller::Person { id, .. } => (true, self.person(id)),
            _ => (false, None),
        };
        // Who is not active gets the same answer as somebody who did not sign in.
        let is_active = person.is_none_or(|person| person.status == "active");
        if caller == PolicyCaller::Nobody || !is_active {
            let is_public = app.access.default == PolicyDefault::Public;
            return is_public.then(|| PolicyRight {
                roles: Vec::new(),
                via_admins: false,
            });
        }
        let groups = person.map_or(&[][..], |person| &person.groups);
        let is_in = |group: &str| groups.iter().any(|one| one == group);
        let may_open = app.access.admins_may_open != Some(false);
        let given: HashSet<&str> = app
            .grants
            .iter()
            .filter(|grant| !is_over(grant.until.as_deref(), now))
            .filter(|grant| grant.is_for(caller, groups, may_open))
            .map(|grant| grant.role.as_str())
            .collect();
        let via_admins = may_open && is_in("admins") && !given.contains("admin");
        let is_open = is_person
            && match app.access.default {
                PolicyDefault::Public | PolicyDefault::SignedIn => true,
                PolicyDefault::Members => is_in("members"),
                PolicyDefault::Invited => false,
            };
        if given.is_empty() && !via_admins && !is_open {
            return None;
        }
        let mut roles = vec!["user"];
        if via_admins || given.contains("admin") {
            roles.push("admin");
        }
        // A role that the app does not have gives no more than `user`.
        for role in app.access.roles.iter().map(String::as_str) {
            if given.contains(role) && !roles.contains(&role) {
                roles.push(role);
            }
        }
        Some(PolicyRight { roles, via_admins })
    }

    /// Whether the app at a host has a grant to call this app. `None`: there is no app of this gateway. A grant
    /// to an app counts for the same environment only, so that a preview cannot call the app that people use.
    #[must_use]
    pub fn peer(&self, app: &PolicyApp, host: &str, now: u64) -> Option<bool> {
        let other = self.app_at(host)?;
        let mut callers = callers_of(app, now);
        Some(other.environment == app.environment && callers.any(|id| id == other.id))
    }

    /// Whether any other app has a grant to call this app.
    #[must_use]
    pub fn has_peer(&self, app: &PolicyApp, now: u64) -> bool {
        callers_of(app, now).any(|id| self.app(id, &app.environment).is_some())
    }

    /// Whether only reading requests pass.
    #[must_use]
    pub fn is_read_only(&self, app: &PolicyApp, now: u64) -> bool {
        let end = app.until.as_deref().and_then(time_of);
        app.mode == Some(PolicyMode::ReadOnly) && end.is_none_or(|end| now < end)
    }

    #[must_use]
    pub fn age(&self, now: u64) -> PolicyAge {
        let age = now.saturating_sub(time_of(&self.document.issued_at).unwrap_or_default());
        if age >= span_of(&self.document.refuse_after).unwrap_or_default() {
            PolicyAge::Expired
        } else if age >= span_of(&self.document.stale_after).unwrap_or_default() {
            PolicyAge::Stale
        } else {
            PolicyAge::Fresh
        }
    }
}

/// Ids of the apps that have a grant to call this one.
fn callers_of(app: &PolicyApp, now: u64) -> impl Iterator<Item = &str> {
    let grants = app.grants.iter();
    let grants = grants.filter(move |grant| !is_over(grant.until.as_deref(), now));
    grants.filter_map(|grant| grant.subject.strip_prefix("app:"))
}
