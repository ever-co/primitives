// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::document::{
    AppRoute, LifetimeName, PolicyApp, PolicyCors, PolicyDefault, PolicyDocument, PolicyGrant,
    PolicyPerson, PolicyRoute, PolicySignIn, PolicyState, ResourcePolicy, block,
};
use crate::policy::{SignInRules, lifetime_of};
use crate::time::time_of;
use ever_app_route::{PathKind, PathRules, is_public_route_path, route_path};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};

/// What a change at the gateway took away.
#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Taken {
    /// The person was removed.
    Person { person: String },
    /// The app was closed.
    App { app: String, environment: String },
}

block! {
    /// A change that an administrator made at the gateway itself.
    LocalChange {
        /// It goes up with every change.
        number: u64,
        /// A random id, because a store that began anew counts from the beginning again.
        id: String,
        ?
        /// `None` for a change that takes nothing, such as the end of all sessions.
        takes: Taken,
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WideningKind {
    /// A document gives back what a change at the gateway took. It always waits.
    PersonBack,
    /// The same for an app.
    AppBack,
    NewAdmin,
    GroupClaim,
    LongerLifetime,
    WeakerSecondFactor,
    FailsOpen,
    RouteShared,
    WiderDefault,
    PublicRoute,
    TokenRoute,
    MoreMethods,
    ForeignOrigin,
    FrameOrigin,
    CrossOrigin,
    AppCors,
    SourceGrant,
    AppGrant,
    AdminGrant,
    MembersGrant,
    AdminsMayOpen,
    CheckPath,
    OpenedPath,
}

block! {
    /// One thing that a document opens. Two of them are the same if all their fields are.
    #[derive(Eq, Hash)]
    Widening {
        kind: WideningKind,
        /// False for a check path of a new app: it counts at once, because the first release is tried through
        /// it.
        can_wait: bool,
        ?
        app: String,
        environment: String,
        person: String,
        group: String,
        /// Which lifetime became longer.
        lifetime: LifetimeName,
        /// The new default, path, origin, claim, duration or second factor, or the id and environment of the
        /// app with the same route.
        value: String,
        /// The methods that are public now and were not before.
        methods: Vec<String>,
        grant: PolicyGrant,
        /// Number of the last change that took the person or the app.
        change: u64,
    }
}

impl Widening {
    const fn new(kind: WideningKind) -> Self {
        Self {
            kind,
            can_wait: true,
            app: None,
            environment: None,
            person: None,
            group: None,
            lifetime: None,
            value: None,
            methods: None,
            grant: None,
            change: None,
        }
    }

    fn of(kind: WideningKind, value: impl Into<String>) -> Self {
        Self {
            value: Some(value.into()),
            ..Self::new(kind)
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TakeOptions<'a> {
    /// The document that is in force: the last `document` of this function. Without it nothing is wider than
    /// before.
    pub in_force: Option<&'a PolicyDocument>,
    /// Every entry that earlier calls gave as `former`, the latest at the end. An app that comes back is
    /// compared with its last one and is not new, and the route of another app is known after that app moved
    /// away.
    pub former: &'a [PolicyApp],
    /// Every change made at this gateway, also those that a document has taken in.
    pub changes: &'a [LocalChange],
    /// Whether what opens more waits until somebody says yes at the gateway.
    pub hold: bool,
    /// Those that somebody said yes to.
    pub accepted: &'a [Widening],
}

#[derive(Clone, Debug, PartialEq)]
pub struct PolicyTaken {
    /// What is in force now.
    pub document: PolicyDocument,
    /// What opens more than before. Show it to the administrators.
    pub opened: Vec<Widening>,
    /// What would open more, and is not in force.
    pub waiting: Vec<Widening>,
    /// Apps that were in force and are gone or have another route now, as they were. Keep them for a while.
    pub former: Vec<PolicyApp>,
    /// The document names a change that this gateway did not make, so it has taken in none of them. Report
    /// that.
    pub local_changes_unknown: bool,
}

/// Collects what a document opens, and says what of it waits.
struct Answers<'a> {
    hold: bool,
    accepted: HashSet<&'a Widening>,
    known: HashMap<Widening, bool>,
    opened: Vec<Widening>,
    waiting: Vec<Widening>,
}

impl Answers<'_> {
    fn waits(&mut self, entry: Widening) -> bool {
        if let Some(waits) = self.known.get(&entry) {
            return *waits;
        }
        let waits = self.hold && entry.can_wait && !self.accepted.contains(&entry);
        self.known.insert(entry.clone(), waits);
        if waits {
            self.waiting.push(entry);
        } else {
            self.opened.push(entry);
        }
        waits
    }
}

/// Entries of a list that can be narrowed to what two of them have in common.
trait Narrow: Clone {
    /// What both give.
    fn common(&self, old: &Self) -> Option<Self>;
    /// Whether this one gives everything that the other one gives.
    fn covers(&self, other: &Self) -> bool;
}

/// Replace each entry that waits by what it has in common with the old ones.
fn keep<T: Narrow>(next: &[T], old: &[&T], waits: impl FnMut(&T) -> bool) -> Vec<T> {
    let is_waiting: Vec<bool> = next.iter().map(waits).collect();
    let others = next.iter().zip(&is_waiting);
    let others = others.filter_map(|(entry, waits)| (!waits).then_some(entry));
    let mut added: Vec<T> = Vec::new();
    let mut kept = Vec::new();
    for (entry, waits) in next.iter().zip(&is_waiting) {
        if !waits {
            kept.push(entry.clone());
            continue;
        }
        for both in old.iter().filter_map(|before| entry.common(before)) {
            let is_known = others.clone().any(|one| one.covers(&both))
                || added.iter().any(|one| one.covers(&both));
            if !is_known {
                kept.push(both.clone());
                added.push(both);
            }
        }
    }
    kept
}

/// The end that comes first.
fn earlier<'a>(a: Option<&'a String>, b: Option<&'a String>) -> Option<&'a String> {
    let time = |end: &String| time_of(end).unwrap_or_default();
    match (a, b) {
        (Some(first), Some(second)) if time(first) > time(second) => b,
        (Some(_), _) => a,
        (None, _) => b,
    }
}

impl Narrow for PolicyGrant {
    /// `admin` may do everything that another role may, and every role may open the app.
    fn common(&self, old: &Self) -> Option<Self> {
        let domains = (self.mail_domain.as_ref(), old.mail_domain.as_ref());
        let is_apart = matches!(domains, (Some(new), Some(old)) if new != old);
        if self.subject != old.subject || is_apart {
            return None;
        }
        let role = if self.role == old.role || old.role == "admin" {
            &self.role
        } else if self.role == "admin" {
            &old.role
        } else {
            "user"
        };
        Some(Self {
            subject: self.subject.clone(),
            role: role.to_owned(),
            mail_domain: domains.0.or(domains.1).cloned(),
            until: earlier(self.until.as_ref(), old.until.as_ref()).cloned(),
        })
    }

    fn covers(&self, other: &Self) -> bool {
        other.common(self).as_ref() == Some(other)
    }
}

impl PolicyRoute {
    fn methods(&self) -> Vec<&str> {
        let methods = self.methods.as_ref();
        methods.map_or_else(
            || vec!["GET"],
            |all| all.iter().map(String::as_str).collect(),
        )
    }

    fn allows(&self, method: &str) -> bool {
        let methods = self.methods();
        methods.contains(&method) || method == "HEAD" && methods.contains(&"GET")
    }

    fn covers_path(&self, other: &Self) -> bool {
        match self.path.strip_suffix('*') {
            Some(base) if base.ends_with('/') => other.path.starts_with(base),
            _ => other.path == self.path,
        }
    }

    fn is_token_only(&self) -> bool {
        self.token_only == Some(true)
    }
}

impl Narrow for PolicyRoute {
    /// The old route says in which way the path is open.
    fn common(&self, old: &Self) -> Option<Self> {
        let narrow = [self, old];
        let narrow = narrow
            .into_iter()
            .find(|one| self.covers_path(one) && old.covers_path(one))?;
        let methods = once(self.methods().into_iter().chain(old.methods())).into_iter();
        let methods: Vec<String> = methods
            .filter(|method| self.allows(method) && old.allows(method))
            .map(str::to_owned)
            .collect();
        (!methods.is_empty()).then(|| Self {
            path: narrow.path.clone(),
            methods: Some(methods),
            token_only: old.is_token_only().then_some(true),
        })
    }

    fn covers(&self, other: &Self) -> bool {
        self.is_token_only() == other.is_token_only()
            && self.covers_path(other)
            && other.methods().iter().all(|method| self.allows(method))
    }
}

/// The entries without those that an entry before them repeats.
fn once<'a>(entries: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    let mut seen = HashSet::new();
    let entries = entries.into_iter();
    entries.filter(|entry| seen.insert(*entry)).collect()
}

fn take_routes(
    next: &[PolicyRoute],
    old: &[PolicyRoute],
    mut waits: impl FnMut(Widening) -> bool,
) -> Vec<PolicyRoute> {
    // Any other path matches nothing, so it opens nothing and covers nothing.
    let old = old.iter().filter(|route| is_public_route_path(&route.path));
    let old: Vec<&PolicyRoute> = old.collect();
    keep(next, &old, |route| {
        if !is_public_route_path(&route.path) {
            return false;
        }
        let is_around = |one: &&&PolicyRoute| {
            one.is_token_only() == route.is_token_only() && one.covers_path(route)
        };
        let around: Vec<&&PolicyRoute> = old.iter().filter(is_around).collect();
        let all = once(route.methods());
        let methods: Vec<String> = all
            .iter()
            .filter(|method| !around.iter().any(|one| one.allows(method)))
            .map(|&method| method.to_owned())
            .collect();
        if methods.is_empty() {
            return false;
        }
        let kind = match (methods.len() < all.len(), route.is_token_only()) {
            (true, _) => WideningKind::MoreMethods,
            (false, true) => WideningKind::TokenRoute,
            (false, false) => WideningKind::PublicRoute,
        };
        waits(Widening {
            methods: Some(methods),
            ..Widening::of(kind, &route.path)
        })
    })
}

fn take_grants(
    next: &[PolicyGrant],
    old: &[PolicyGrant],
    is_invited: bool,
    mut waits: impl FnMut(Widening) -> bool,
) -> Vec<PolicyGrant> {
    let is_old = |grant: &PolicyGrant| old.iter().any(|one| one.covers(grant));
    let before: Vec<&PolicyGrant> = old.iter().collect();
    keep(next, &before, |grant| {
        let subject = grant.subject.as_str();
        let kind = if subject.starts_with("app:") {
            WideningKind::AppGrant
        } else if grant.role == "admin" {
            WideningKind::AdminGrant
        } else if subject.starts_with("source:") {
            WideningKind::SourceGrant
        } else if is_invited && subject == "members" {
            WideningKind::MembersGrant
        } else {
            // To let in a person or a group is the usual way.
            return false;
        };
        let mut wanted = grant.clone();
        if kind == WideningKind::MembersGrant {
            // It does the same as the default `members`, whatever the role.
            "user".clone_into(&mut wanted.role);
        }
        !is_old(&wanted)
            && waits(Widening {
                grant: Some(grant.clone()),
                ..Widening::new(kind)
            })
    })
}

const fn is_there(app: &PolicyApp) -> bool {
    !matches!(app.state, Some(PolicyState::Removed))
}

const fn is_open(app: &PolicyApp) -> bool {
    !matches!(app.state, Some(PolicyState::Off | PolicyState::Removed))
}

/// Where the route of an app leads. Hosts have no letter case, and a slash at the end changes nothing.
fn target_of(app: &PolicyApp) -> (&'static str, String) {
    let (kind, target) = match &app.route {
        AppRoute::Binding(target) => ("binding", target),
        AppRoute::Inner(target) => ("inner", target),
        AppRoute::Service(target) => ("service", target),
        AppRoute::Port(port) => return ("port", port.to_string()),
    };
    let target = target.trim_end_matches('/').to_ascii_lowercase();
    (kind, target)
}

/// Whether a path goes on to the app although it is in the old list. In another spelling it is the same path.
fn is_reopened(path: &str, closed_paths: &[String]) -> bool {
    let closed_paths: Vec<&str> = closed_paths.iter().map(String::as_str).collect();
    let rules = PathRules {
        closed_paths: &closed_paths,
        ..PathRules::default()
    };
    let found = route_path(path, "GET", &rules);
    !closed_paths.contains(&path) && !found.is_ok_and(|found| found.kind != PathKind::Private)
}

/// A new app is compared with one that has the default `members` and nothing else. `shared` is another app at
/// its route.
fn take_app(
    app: &mut PolicyApp,
    old: Option<&PolicyApp>,
    shared: Option<String>,
    answers: &mut Answers<'_>,
) {
    if !is_there(app) {
        return;
    }
    let was = old.map(|old| &old.access);
    let (id, environment) = (app.id.clone(), app.environment.clone());
    let mut waits = |entry: Widening| {
        answers.waits(Widening {
            can_wait: old.is_some() || entry.kind != WideningKind::CheckPath,
            app: Some(id.clone()),
            environment: Some(environment.clone()),
            ..entry
        })
    };
    let only = |kind,
                next: &mut Option<Vec<String>>,
                old: Option<&Vec<String>>,
                waits: &mut dyn FnMut(Widening) -> bool| {
        let is_old = |value: &String| old.is_some_and(|old| old.contains(value));
        if let Some(next) = next {
            next.retain(|value| is_old(value) || !waits(Widening::of(kind, value)));
        }
    };

    if let Some(other) = shared
        && waits(Widening::of(WideningKind::RouteShared, other))
    {
        app.state = Some(PolicyState::Off);
    }
    let access = &mut app.access;
    let default = was.map_or(PolicyDefault::Members, |was| was.default);
    if access.default > default
        && waits(Widening::of(
            WideningKind::WiderDefault,
            access.default.as_str(),
        ))
    {
        access.default = default;
    }
    let routes = was.map(|was| was.public_routes.as_slice());
    access.public_routes = take_routes(
        &access.public_routes,
        routes.unwrap_or_default(),
        &mut waits,
    );
    let old_origins = was.and_then(|was| was.foreign_origins.as_ref());
    only(
        WideningKind::ForeignOrigin,
        &mut access.foreign_origins,
        old_origins,
        &mut waits,
    );
    let old_origins = was.and_then(|was| was.frameable.as_ref());
    only(
        WideningKind::FrameOrigin,
        &mut access.frameable,
        old_origins,
        &mut waits,
    );
    let before = was.and_then(|was| was.resource_policy);
    if access.resource_policy == Some(ResourcePolicy::CrossOrigin)
        && before != access.resource_policy
        && waits(Widening::new(WideningKind::CrossOrigin))
    {
        access.resource_policy = before;
    }
    let before = was.and_then(|was| was.cors);
    if access.cors == Some(PolicyCors::App)
        && before != access.cors
        && waits(Widening::new(WideningKind::AppCors))
    {
        access.cors = before;
    }
    let grants = old.map(|old| old.grants.as_slice()).unwrap_or_default();
    app.grants = take_grants(
        &app.grants,
        grants,
        default == PolicyDefault::Invited,
        &mut waits,
    );
    let before = was.and_then(|was| was.admins_may_open);
    if before == Some(false)
        && access.admins_may_open != before
        && waits(Widening::new(WideningKind::AdminsMayOpen))
    {
        access.admins_may_open = before;
    }
    let old_paths = old.and_then(|old| old.check_paths.as_ref());
    only(
        WideningKind::CheckPath,
        &mut app.check_paths,
        old_paths,
        &mut waits,
    );
    let old_paths = old.and_then(|old| old.closed_paths.as_ref());
    let old_paths = once(old_paths.into_iter().flatten().map(String::as_str));
    let closed = app.closed_paths.as_deref().unwrap_or_default();
    let reopened = old_paths
        .into_iter()
        .filter(|path| is_reopened(path, closed))
        .filter(|path| waits(Widening::of(WideningKind::OpenedPath, *path)));
    let reopened: Vec<String> = reopened.map(str::to_owned).collect();
    if !reopened.is_empty() {
        app.closed_paths.get_or_insert_default().extend(reopened);
    }
}

fn take_sign_in(
    next: Option<PolicySignIn>,
    old: Option<&PolicySignIn>,
    answers: &mut Answers<'_>,
) -> Option<PolicySignIn> {
    let rules = SignInRules::new(next.as_ref());
    let before = SignInRules::new(old);
    let mut kept = next.clone().unwrap_or_default();
    for (lifetime, time, time_before) in [
        (LifetimeName::Home, rules.home, before.home),
        (LifetimeName::App, rules.app, before.app),
        (LifetimeName::Admin, rules.admin, before.admin),
        (LifetimeName::Fresh, rules.fresh, before.fresh),
    ] {
        let value = lifetime_of(next.as_ref(), lifetime);
        let entry = || Widening {
            lifetime: Some(lifetime),
            ..Widening::of(WideningKind::LongerLifetime, value)
        };
        if time > time_before && answers.waits(entry()) {
            let lifetimes = kept.lifetimes.get_or_insert_default();
            *lifetimes.get_mut(lifetime) = Some(lifetime_of(old, lifetime).to_owned());
        }
    }
    let factor = rules.second_factor;
    if factor < before.second_factor
        && answers.waits(Widening::of(
            WideningKind::WeakerSecondFactor,
            factor.as_str(),
        ))
    {
        kept.second_factor = Some(before.second_factor);
    }
    if before.fail_closed
        && !rules.fail_closed
        && answers.waits(Widening::new(WideningKind::FailsOpen))
    {
        kept.fail_closed = Some(true);
    }
    let is_there = next.is_some() || kept != PolicySignIn::default();
    is_there.then_some(kept)
}

fn is_admin(person: &PolicyPerson) -> bool {
    person.status == "active" && person.groups.iter().any(|group| group == "admins")
}

fn key_of(app: &PolicyApp) -> (&str, &str) {
    (&app.id, &app.environment)
}

fn gone(id: &str) -> PolicyPerson {
    PolicyPerson {
        id: id.to_owned(),
        status: "removed".to_owned(),
        groups: Vec::new(),
    }
}

/// Put a document in force that was read by this crate: lay the changes made at the gateway over it, and say what
/// it opens that was closed before. What waits keeps only what the old and the new document both give, and
/// everything else of the document counts at once. Call it again with the same document after a yes and after
/// each change at the gateway.
#[must_use]
pub fn take_policy(next: &PolicyDocument, options: &TakeOptions<'_>) -> PolicyTaken {
    let seen = next.local_seen.as_ref();
    let is_seen = |change: &LocalChange| {
        seen.is_some_and(|seen| change.number == seen.number && change.id == seen.id)
    };
    let is_known = options.changes.iter().any(is_seen);
    // The document has taken the change in and gives the thing back. Otherwise it does not know the change yet.
    let is_back = |change: u64| is_known && seen.is_some_and(|seen| change <= seen.number);

    let mut last: HashMap<&Taken, u64> = HashMap::new();
    let mut removed = Vec::new();
    for change in options.changes {
        let Some(taken) = &change.takes else { continue };
        let number = last.entry(taken).or_insert_with(|| {
            if let Taken::Person { person } = taken {
                removed.push(person.as_str());
            }
            0
        });
        *number = change.number.max(*number);
    }

    let mut document = next.clone();
    let mut answers = Answers {
        hold: options.hold,
        accepted: options.accepted.iter().collect(),
        known: HashMap::new(),
        opened: Vec::new(),
        waiting: Vec::new(),
    };
    let in_force = options.in_force;
    let people = in_force.into_iter().flat_map(|old| &old.people);
    let admins: HashSet<&str> = people
        .filter(|person| is_admin(person))
        .map(|person| person.id.as_str())
        .collect();
    for person in &mut document.people {
        let taken = Taken::Person {
            person: person.id.clone(),
        };
        if let Some(&change) = last.get(&taken) {
            if person.status == "active" && is_back(change) {
                answers.waiting.push(Widening {
                    person: Some(person.id.clone()),
                    change: Some(change),
                    ..Widening::new(WideningKind::PersonBack)
                });
            }
            *person = gone(&person.id);
        } else if in_force.is_some()
            && is_admin(person)
            && !admins.contains(person.id.as_str())
            && answers.waits(Widening {
                person: Some(person.id.clone()),
                ..Widening::new(WideningKind::NewAdmin)
            })
        {
            person.groups.retain(|group| group != "admins");
        }
    }
    // Without an entry such a person could still open an app for everyone who signed in.
    let listed: HashSet<&str> = next.people.iter().map(|one| one.id.as_str()).collect();
    let missing = removed.into_iter().filter(|id| !listed.contains(id));
    document.people.extend(missing.map(gone));

    if let Some(in_force) = in_force {
        let claims = in_force.groups.iter();
        let claims: HashMap<&str, Option<&String>> = claims
            .map(|group| (group.id.as_str(), group.claim.as_ref()))
            .collect();
        for group in &mut document.groups {
            let old = claims.get(group.id.as_str()).copied().flatten();
            if let Some(claim) = &group.claim
                && old != Some(claim)
                && answers.waits(Widening {
                    group: Some(group.id.clone()),
                    ..Widening::of(WideningKind::GroupClaim, claim)
                })
            {
                group.claim = old.cloned();
            }
        }
        let sign_in = document.sign_in.take();
        document.sign_in = take_sign_in(sign_in, in_force.sign_in.as_ref(), &mut answers);
    }

    let next_apps = next.apps.iter().filter(|app| is_there(app));
    let next_apps: HashMap<(&str, &str), &PolicyApp> =
        next_apps.map(|app| (key_of(app), app)).collect();
    let in_force_apps = in_force.into_iter().flat_map(|old| &old.apps);
    let in_force_apps = in_force_apps.filter(|app| is_there(app));
    let by_key = in_force_apps.clone().map(|app| (key_of(app), app));
    let by_key: HashMap<(&str, &str), &PolicyApp> = by_key.collect();
    let former: HashMap<(&str, &str), &PolicyApp> = options
        .former
        .iter()
        .map(|app| (key_of(app), app))
        .collect();
    // Every app that has or had a route, in the order of their names.
    let mut users: HashMap<_, BTreeSet<(&str, &str)>> = HashMap::new();
    let had = options.former.iter().chain(in_force_apps.clone());
    for app in had.chain(&next.apps) {
        // An app that is gone gives its port free.
        if !matches!(app.route, AppRoute::Port(_)) || next_apps.contains_key(&key_of(app)) {
            users.entry(target_of(app)).or_default().insert(key_of(app));
        }
    }
    let shared_with = |app: &PolicyApp| {
        let target = target_of(app);
        let old = by_key.get(&key_of(app));
        if !is_open(app) || old.is_some_and(|old| is_open(old) && target_of(old) == target) {
            return None;
        }
        let mut others = users.get(&target)?.iter();
        let (id, environment) = others.find(|other| **other != key_of(app))?;
        Some(format!("{id} {environment}"))
    };
    for app in &mut document.apps {
        let taken = Taken::App {
            app: app.id.clone(),
            environment: app.environment.clone(),
        };
        let is_shut = matches!(app.state, Some(PolicyState::Off | PolicyState::Removed));
        if let Some(&change) = last.get(&taken)
            && !is_shut
        {
            if app.state != Some(PolicyState::Paused) && is_back(change) {
                answers.waiting.push(Widening {
                    app: Some(app.id.clone()),
                    environment: Some(app.environment.clone()),
                    change: Some(change),
                    ..Widening::new(WideningKind::AppBack)
                });
            }
            app.state = Some(PolicyState::Off);
        }
        if in_force.is_some() {
            let old = by_key
                .get(&key_of(app))
                .or_else(|| former.get(&key_of(app)));
            let shared = shared_with(app);
            take_app(app, old.copied(), shared, &mut answers);
        }
    }
    let moved = in_force_apps.filter(|app| {
        let now = next_apps.get(&key_of(app));
        now.is_none_or(|now| target_of(now) != target_of(app))
    });
    PolicyTaken {
        opened: answers.opened,
        waiting: answers.waiting,
        former: moved.cloned().collect(),
        document,
        local_changes_unknown: seen.is_some() && !is_known,
    }
}
