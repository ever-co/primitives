// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::shape::{LARGEST, Problem, Shape};
use crate::time::{span_of, time_of};
use Shape::{Block, Check, List, Open, Text, Whole, With};
use ever_app_route::{normalize_host, normalize_origin};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::hash::Hash;

/// A block of the document. A field after `?` may be left out.
macro_rules! block {
    ($(#[$doc:meta])* $name:ident {
        $($(#[$field_doc:meta])* $field:ident: $kind:ty,)*
        ? $($(#[$optional_doc:meta])* $optional:ident: $optional_kind:ty,)*
    }) => {
        $(#[$doc])*
        #[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        pub struct $name {
            $($(#[$field_doc])* pub $field: $kind,)*
            $(
                $(#[$optional_doc])*
                #[serde(skip_serializing_if = "Option::is_none")]
                pub $optional: Option<$optional_kind>,
            )*
        }
    };
}

pub(crate) use block;

/// Who may open an app without a grant, from the fewest people to everybody.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PolicyDefault {
    Invited,
    Members,
    SignedIn,
    Public,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResourcePolicy {
    SameOrigin,
    CrossOrigin,
}

/// Who answers the question of a browser before a request from another site.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PolicyCors {
    Gateway,
    App,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PolicyState {
    Ready,
    Deploying,
    NeedsSetup,
    Paused,
    Off,
    Removed,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PolicyMode {
    /// Only reading requests pass.
    ReadOnly,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SignInMode {
    Identity,
    Headers,
    Oidc,
    Own,
}

/// Where the gateway finds the app. A service is `http://<name>.<namespace>:<port>`.
#[derive(Clone, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AppRoute {
    Binding(String),
    Inner(String),
    Service(String),
    Port(u16),
}

block! {
    PolicyRoute {
        /// An exact path, or a prefix that ends in `/*`.
        path: String,
        ?
        /// Method names in upper case. GET also covers HEAD. `None` stands for GET.
        methods: Vec<String>,
        /// The app checks the caller itself, so no session is looked at.
        token_only: bool,
    }
}

block! {
    PolicyAccess {
        default: PolicyDefault,
        public_routes: Vec<PolicyRoute>,
        /// Names of the roles that the app declares, without `user` and `admin`.
        roles: Vec<String>,
        ?
        foreign_origins: Vec<String>,
        frameable: Vec<String>,
        resource_policy: ResourcePolicy,
        cors: PolicyCors,
        admins_may_open: bool,
    }
}

block! {
    #[derive(Eq, Hash)]
    PolicyGrant {
        /// A person (`per_…`), a group (`grp_…`), `admins`, `members`, everyone of a way to sign in
        /// (`source:<id>`), another app (`app:<id>`), an agent (`agt_…`) or a service (`svc_…`). Any other
        /// subject gives nobody a right.
        subject: String,
        role: String,
        ?
        /// Only for `source:<id>`: the domain of the verified address.
        mail_domain: String,
        until: String,
    }
}

block! {
    #[derive(Default)]
    HeaderNames {
        ?
        user: String,
        email: String,
        name: String,
        roles: String,
    }
}

block! {
    AppSignIn {
        mode: SignInMode,
        ?
        headers: HeaderNames,
    }
}

block! {
    PolicyApp {
        id: String,
        environment: String,
        host: String,
        route: AppRoute,
        access: PolicyAccess,
        grants: Vec<PolicyGrant>,
        ?
        sign_in: AppSignIn,
        /// Paths that nobody can call from outside.
        closed_paths: Vec<String>,
        /// Paths that the platform may call to see whether the app works.
        check_paths: Vec<String>,
        /// What the gateway was told. Without it the gateway knows only what it sees.
        state: PolicyState,
        /// It counts until the time in `until`, if that is there.
        mode: PolicyMode,
        until: String,
        services: Map<String, Value>,
    }
}

block! {
    PolicyPerson {
        id: String,
        /// Only `active` has rights. With any other word, such as `paused`, the person is a visitor like
        /// everyone else.
        status: String,
        /// Groups by their id, and the built-in groups `admins` and `members`.
        groups: Vec<String>,
        ?
    }
}

block! {
    PolicyGroup {
        id: String,
        name: String,
        ?
        /// Name of the group at the place where people sign in.
        claim: String,
    }
}

block! {
    /// The last change made at the gateway that a document has taken in.
    LocalSeen {
        number: u64,
        id: String,
        ?
    }
}

/// Who needs a second proof beside the first one, from nobody to everybody.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SecondFactor {
    Off,
    #[default]
    Admins,
    Everyone,
}

impl PolicyDefault {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Invited => "invited",
            Self::Members => "members",
            Self::SignedIn => "signed-in",
            Self::Public => "public",
        }
    }
}

impl SecondFactor {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Admins => "admins",
            Self::Everyone => "everyone",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LifetimeName {
    Home,
    App,
    Admin,
    Fresh,
}

impl Lifetimes {
    pub(crate) const fn get(&self, name: LifetimeName) -> Option<&String> {
        match name {
            LifetimeName::Home => self.home.as_ref(),
            LifetimeName::App => self.app.as_ref(),
            LifetimeName::Admin => self.admin.as_ref(),
            LifetimeName::Fresh => self.fresh.as_ref(),
        }
    }

    pub(crate) const fn get_mut(&mut self, name: LifetimeName) -> &mut Option<String> {
        match name {
            LifetimeName::Home => &mut self.home,
            LifetimeName::App => &mut self.app,
            LifetimeName::Admin => &mut self.admin,
            LifetimeName::Fresh => &mut self.fresh,
        }
    }
}

block! {
    #[derive(Default)]
    Lifetimes {
        ?
        home: String,
        app: String,
        admin: String,
        fresh: String,
    }
}

block! {
    /// How people sign in at the gateway. What is left out has its default, see `SignInRules`.
    #[derive(Default)]
    PolicySignIn {
        ?
        lifetimes: Lifetimes,
        second_factor: SecondFactor,
        fail_closed: bool,
    }
}

block! {
    /// Everything that one gateway decides from.
    PolicyDocument {
        protocol: u64,
        /// The gateway that this document is for.
        gateway: String,
        /// It only goes up.
        version: u64,
        issued_at: String,
        stale_after: String,
        refuse_after: String,
        workspace: String,
        owner: String,
        apps: Vec<PolicyApp>,
        people: Vec<PolicyPerson>,
        groups: Vec<PolicyGroup>,
        ?
        local_seen: LocalSeen,
        sign_in: PolicySignIn,
        limits: Map<String, Value>,
    }
}

/// The blocks whose fields this crate does not know.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OpenBlock {
    Limits,
    Services,
}

/// Say whether you know every field of `limits` or of the `services` of an app, and whether all of them are
/// right. It is asked only about a block that is not empty. Without this function these blocks have to be empty.
pub type KnowsBlock<'a> = &'a dyn Fn(OpenBlock, &Map<String, Value>) -> bool;

fn is_made_of(text: &str, most: usize, is_right: fn(&u8) -> bool) -> bool {
    (1..=most).contains(&text.len()) && text.as_bytes().iter().all(is_right)
}

fn is_name(text: &str) -> bool {
    is_made_of(text, 128, |c| {
        c.is_ascii_alphanumeric() || b"._:-".contains(c)
    })
}

fn is_id(text: &str, prefix: &str) -> bool {
    let rest = text.strip_prefix(prefix).unwrap_or_default();
    is_made_of(rest, 64, |c| c.is_ascii_alphanumeric() || b"_-".contains(c))
}

fn is_binding(text: &str) -> bool {
    let is_right = |c: &u8| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == b'_';
    text.starts_with(|c: char| c.is_ascii_uppercase()) && is_made_of(text, 64, is_right)
}

fn is_label(text: &str) -> bool {
    let is_right = |c: &u8| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-';
    is_made_of(text, 63, is_right) && !text.starts_with('-') && !text.ends_with('-')
}

/// `http://<name>.<namespace>:<port>`.
fn is_service(text: &str) -> bool {
    let address = text.strip_prefix("http://");
    let Some((host, port)) = address.and_then(|address| address.split_once(':')) else {
        return false;
    };
    let is_one = |number: u16| number > 0 && number.to_string() == port;
    let is_port = port.parse().is_ok_and(is_one);
    // A host that ends with a number is read as an IP address.
    let is_number = |text: &str| match text.strip_prefix("0x") {
        Some(hex) => hex.bytes().all(|c| c.is_ascii_hexdigit()),
        None => text.bytes().all(|c| c.is_ascii_digit()),
    };
    let names = host.split_once('.');
    is_port
        && names.is_some_and(|(name, namespace)| {
            is_label(name) && is_label(namespace) && !is_number(namespace)
        })
}

fn is_header(text: &str) -> bool {
    is_made_of(text, 128, |c| {
        c.is_ascii_alphanumeric() || b"_-".contains(c)
    })
}

/// A duration in one unit, with its limits in minutes.
fn lasts(text: &str, least: u64, most: u64) -> bool {
    let is_one = text.find(['D', 'H', 'M']) == text.len().checked_sub(1);
    let is_right = |span| (least * 60_000..=most * 60_000).contains(&span);
    is_one && span_of(text).is_some_and(is_right)
}

/// An id or a name that a program gives.
pub const NAME: Shape = Text(is_name);
const SHORT: Shape = Text(|text| (1..=256).contains(&text.chars().count()));
const TIME: Shape = Text(|text| time_of(text).is_some());
const SPAN: Shape = Text(|text| span_of(text).is_some());
const HOST: Shape = Text(|text| normalize_host(text).as_deref() == Some(text));
const ORIGINS: Shape = List(&Text(|text| {
    normalize_origin(text).as_deref() == Some(text)
}));
const PATH: Shape = Text(|text| text.starts_with('/'));
const HEADER: Shape = Text(is_header);
const FLAG: Shape = Check(Value::is_boolean);
const NAMES: Shape = List(&NAME);

/// Each route has one spelling, so two of them are the same exactly if their text is.
const ROUTE: Shape = With(
    &Block(
        &[],
        &[
            ("binding", Text(is_binding)),
            ("inner", HOST),
            ("service", Text(is_service)),
            ("port", Whole(1, 65_535)),
        ],
    ),
    |route| (route.len() != 1).then_some(""),
);

const GRANT: Shape = With(
    &Block(
        &[("subject", SHORT), ("role", NAME)],
        &[("mailDomain", HOST), ("until", TIME)],
    ),
    // On any other subject the domain would narrow nothing, although somebody wrote it for that.
    |grant| {
        let subject = grant.get("subject").and_then(Value::as_str);
        let is_source = subject.is_some_and(|subject| subject.starts_with("source:"));
        (grant.contains_key("mailDomain") && !is_source).then_some("/mailDomain")
    },
);

const ACCESS: Shape = Block(
    &[
        (
            "default",
            Text(|text| matches!(text, "invited" | "members" | "signed-in" | "public")),
        ),
        (
            "publicRoutes",
            List(&Block(
                &[("path", PATH)],
                &[
                    (
                        "methods",
                        List(&Text(|text| {
                            is_made_of(text, 32, |c| c.is_ascii_uppercase() || *c == b'-')
                        })),
                    ),
                    ("tokenOnly", FLAG),
                ],
            )),
        ),
        ("roles", NAMES),
    ],
    &[
        ("foreignOrigins", ORIGINS),
        ("frameable", ORIGINS),
        (
            "resourcePolicy",
            Text(|text| matches!(text, "same-origin" | "cross-origin")),
        ),
        ("cors", Text(|text| matches!(text, "gateway" | "app"))),
        ("adminsMayOpen", FLAG),
    ],
);

const APP_SIGN_IN: Shape = Block(
    &[(
        "mode",
        Text(|text| matches!(text, "identity" | "headers" | "oidc" | "own")),
    )],
    &[(
        "headers",
        Block(
            &[],
            &[
                ("user", HEADER),
                ("email", HEADER),
                ("name", HEADER),
                ("roles", HEADER),
            ],
        ),
    )],
);

const NOTHING: Shape = Block(&[], &[]);
const SERVICES: Shape = Block(
    &[],
    &[
        ("ai", NOTHING),
        ("connections", Shape::Empty),
        ("tools", Shape::Empty),
    ],
);

const APP: Shape = Block(
    &[
        ("id", Text(|text| is_id(text, "app_"))),
        ("environment", NAME),
        ("host", HOST),
        ("route", ROUTE),
        ("access", ACCESS),
        ("grants", List(&GRANT)),
    ],
    &[
        ("signIn", APP_SIGN_IN),
        ("closedPaths", List(&PATH)),
        ("checkPaths", List(&PATH)),
        (
            "state",
            Text(|text| {
                let states = [
                    "ready",
                    "deploying",
                    "needsSetup",
                    "paused",
                    "off",
                    "removed",
                ];
                states.contains(&text)
            }),
        ),
        ("mode", Text(|text| text == "readOnly")),
        ("until", TIME),
        ("services", Open(OpenBlock::Services, &SERVICES)),
    ],
);

const PERSON: Shape = Block(
    &[
        ("id", Text(|text| is_id(text, "per_"))),
        ("status", NAME),
        ("groups", NAMES),
    ],
    &[],
);

const GROUP: Shape = Block(
    &[("id", Text(|text| is_id(text, "grp_"))), ("name", SHORT)],
    &[("claim", SHORT)],
);

const DAY: u64 = 24 * 60;
const SIGN_IN: Shape = Block(
    &[],
    &[
        (
            "lifetimes",
            Block(
                &[],
                &[
                    ("home", Text(|text| lasts(text, 5, 90 * DAY))),
                    ("app", Text(|text| lasts(text, 5, 30 * DAY))),
                    ("admin", Text(|text| lasts(text, 5, DAY))),
                    ("fresh", Text(|text| lasts(text, 1, 60))),
                ],
            ),
        ),
        (
            "secondFactor",
            Text(|text| matches!(text, "off" | "admins" | "everyone")),
        ),
        ("failClosed", FLAG),
    ],
);

static DOCUMENT: Shape = Block(
    &[
        ("protocol", Whole(1, 1)),
        ("gateway", NAME),
        ("version", Whole(1, LARGEST)),
        ("issuedAt", TIME),
        ("staleAfter", SPAN),
        ("refuseAfter", SPAN),
        ("workspace", NAME),
        ("owner", NAME),
        ("apps", List(&APP)),
        ("people", List(&PERSON)),
        ("groups", List(&GROUP)),
    ],
    &[
        (
            "localSeen",
            Block(&[("number", Whole(1, LARGEST)), ("id", NAME)], &[]),
        ),
        ("signIn", SIGN_IN),
        ("limits", Open(OpenBlock::Limits, &NOTHING)),
    ],
);

/// The first entry with a name that an entry before it has.
fn twice<K: Eq + Hash>(names: impl Iterator<Item = K>) -> Option<usize> {
    let mut seen = HashSet::new();
    names
        .enumerate()
        .find_map(|(at, name)| (!seen.insert(name)).then_some(at))
}

/// Read a document, or give its first problem.
///
/// # Errors
///
/// The document has a problem.
pub fn check_policy(
    value: &Value,
    knows: Option<KnowsBlock<'_>>,
) -> Result<PolicyDocument, Problem> {
    if let Some(problem) = DOCUMENT.first_problem(value, knows) {
        return Err(problem);
    }
    let document = PolicyDocument::deserialize(value).map_err(|_| Problem::form(""))?;
    let PolicyDocument {
        apps,
        people,
        groups,
        ..
    } = &document;
    let places = apps.iter().map(|app| (&app.id, &app.environment));
    let found = [
        ("apps", "id", twice(places)),
        ("apps", "host", twice(apps.iter().map(|app| &app.host))),
        ("people", "id", twice(people.iter().map(|one| &one.id))),
        ("groups", "id", twice(groups.iter().map(|one| &one.id))),
    ];
    let mut found = found
        .into_iter()
        .filter_map(|(list, name, at)| Some(format!("/{list}/{}/{name}", at?)));
    match found.next() {
        Some(path) => Err(Problem::form(path)),
        None => Ok(document),
    }
}
