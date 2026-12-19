// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::document::{KnowsBlock, NAME, PolicyDocument, check_policy};
use crate::policy::Policy;
use crate::shape::{LARGEST, Problem, Shape};
use Shape::{Block, Check, List, Text, Whole};
use ever_app_package::{read_sorted_json, write_sorted_json};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use std::fmt::{self, Write as _};

const LARGEST_PART: usize = 1_048_576;
const MOST_PARTS: usize = 64;

/// Why a document was refused. The one that is in force stays.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyReason {
    /// It is not signed by the pinned key, or not also by the new one.
    Signature,
    /// It is for another gateway.
    Gateway,
    Workspace,
    Owner,
    /// It is written for a newer gateway.
    Protocol,
    /// It has a field that this crate does not know, so it is written for a newer gateway.
    FieldUnknown,
    /// A document with this number or a higher one was there before.
    Version,
    PartMissing,
    /// A part has other bytes than the head says.
    Hash,
    /// Anything else.
    Form,
}

impl PolicyReason {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Signature => "signature",
            Self::Gateway => "gateway",
            Self::Workspace => "workspace",
            Self::Owner => "owner",
            Self::Protocol => "protocol",
            Self::FieldUnknown => "field_unknown",
            Self::Version => "version",
            Self::PartMissing => "part_missing",
            Self::Hash => "hash",
            Self::Form => "form",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyRefusal {
    pub reason: PolicyReason,
    /// The field of the document, as a JSON Pointer.
    pub path: Option<String>,
}

impl fmt::Display for PolicyRefusal {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.reason.as_str())?;
        match &self.path {
            Some(path) => write!(out, " at {path}"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for PolicyRefusal {}

impl From<PolicyReason> for PolicyRefusal {
    fn from(reason: PolicyReason) -> Self {
        Self { reason, path: None }
    }
}

impl From<Problem> for PolicyRefusal {
    fn from(Problem { reason, path }: Problem) -> Self {
        Self {
            reason,
            path: Some(path),
        }
    }
}

/// The key that signs the next documents.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NextKey {
    /// A public JWK.
    pub key: Map<String, Value>,
    /// The new owner, if the owner changes too.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HeadKind {
    Policy,
}

/// The signed head of a policy document.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PolicyHead {
    pub protocol: u64,
    pub kind: HeadKind,
    pub gateway: String,
    pub version: u64,
    /// Digests of the parts in their order, such as `sha256:…`.
    pub parts: Vec<String>,
    /// Bytes of all parts together.
    pub size: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<NextKey>,
}

#[derive(Clone, Copy, Debug)]
pub struct SignedHead<'a> {
    pub head: &'a [u8],
    /// Signature of the pinned key over the bytes of the head.
    pub signature: &'a [u8],
    /// Signature of the key in `next` over the same bytes, if the head has `next`.
    pub next_signature: Option<&'a [u8]>,
}

/// What a gateway knows before a document comes.
#[derive(Clone, Copy, Debug)]
pub struct PolicyExpected<'a> {
    pub gateway: &'a str,
    pub workspace: &'a str,
    pub owner: &'a str,
    /// The pinned key, as a public JWK.
    pub key: &'a Map<String, Value>,
    /// The highest version that this gateway has ever seen.
    pub newer_than: u64,
}

#[derive(Clone, Debug)]
pub struct PolicyRead {
    pub policy: Policy,
    /// Pin `next` when the document is in force, and from then on no other key.
    pub head: PolicyHead,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyPart {
    pub digest: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyWritten {
    /// The bytes to sign.
    pub head: Vec<u8>,
    pub parts: Vec<PolicyPart>,
}

fn is_digest(text: &str) -> bool {
    let rest = text.strip_prefix("sha256:").unwrap_or_default();
    let is_hex = |c: u8| c.is_ascii_digit() || (b'a'..=b'f').contains(&c);
    rest.len() == 64 && rest.bytes().all(is_hex)
}

/// A public key. With the secret part in it, everybody who sees the head could sign.
fn is_public_key(value: &Value) -> bool {
    value.get("kty").is_some_and(Value::is_string)
        && value.get("d").is_none()
        && value.get("k").is_none()
}

static HEAD: Shape = Block(
    &[
        ("protocol", Whole(1, 1)),
        ("kind", Text(|text| text == "policy")),
        ("gateway", NAME),
        ("version", Whole(1, LARGEST)),
        ("parts", List(&Text(is_digest))),
        ("size", Whole(1, (LARGEST_PART * MOST_PARTS) as u64)),
    ],
    &[(
        "next",
        Block(&[("key", Check(is_public_key))], &[("owner", NAME)]),
    )],
);

fn check_head(value: &Value) -> Result<PolicyHead, PolicyReason> {
    if let Some(problem) = HEAD.first_problem(value, None) {
        return Err(problem.reason);
    }
    let head = PolicyHead::deserialize(value).map_err(|_| PolicyReason::Form)?;
    if (1..=MOST_PARTS).contains(&head.parts.len()) {
        Ok(head)
    } else {
        Err(PolicyReason::Form)
    }
}

fn digest_of(bytes: &[u8]) -> String {
    let mut text = String::from("sha256:");
    for byte in Sha256::digest(bytes) {
        // Writing to a string cannot fail.
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// Read the head of a document, to learn which parts to fetch. A document that cannot be taken is refused before
/// anything is fetched. `verify` gets a key, a signature and the signed bytes.
///
/// # Errors
///
/// The document is refused.
pub fn read_policy_head(
    signed: SignedHead<'_>,
    expected: PolicyExpected<'_>,
    verify: impl Fn(&Map<String, Value>, &[u8], &[u8]) -> bool,
) -> Result<PolicyHead, PolicyRefusal> {
    if !verify(expected.key, signed.signature, signed.head) {
        return Err(PolicyReason::Signature.into());
    }
    let value = read_sorted_json(signed.head).ok_or(PolicyReason::Form)?;
    let head = check_head(&value)?;
    if head.gateway != expected.gateway {
        return Err(PolicyReason::Gateway.into());
    }
    if let Some(NextKey { key, .. }) = &head.next {
        let signature = signed.next_signature.ok_or(PolicyReason::Signature)?;
        if !verify(key, signature, signed.head) {
            return Err(PolicyReason::Signature.into());
        }
    }
    if head.version <= expected.newer_than {
        return Err(PolicyReason::Version.into());
    }
    Ok(head)
}

/// Read a whole document from its signed head and its parts, or refuse all of it. `part_of` gives the bytes of a
/// digest.
///
/// # Errors
///
/// The document is refused.
pub fn read_policy<Part: AsRef<[u8]>>(
    signed: SignedHead<'_>,
    part_of: impl Fn(&str) -> Option<Part>,
    expected: PolicyExpected<'_>,
    verify: impl Fn(&Map<String, Value>, &[u8], &[u8]) -> bool,
    knows: Option<KnowsBlock<'_>>,
) -> Result<PolicyRead, PolicyRefusal> {
    let head = read_policy_head(signed, expected, verify)?;
    let mut bytes = Vec::new();
    for digest in &head.parts {
        let part = part_of(digest).ok_or(PolicyReason::PartMissing)?;
        let part = part.as_ref();
        if digest_of(part) != *digest {
            return Err(PolicyReason::Hash.into());
        }
        if part.len() > LARGEST_PART {
            return Err(PolicyReason::Form.into());
        }
        bytes.extend_from_slice(part);
    }
    if bytes.len() != head.size {
        return Err(PolicyReason::Form.into());
    }
    let value = read_sorted_json(&bytes).ok_or(PolicyReason::Form)?;
    let document = check_policy(&value, knows)?;
    if document.gateway != head.gateway {
        return Err(Problem::form("/gateway").into());
    }
    if document.version != head.version {
        return Err(Problem::form("/version").into());
    }
    if document.workspace != expected.workspace {
        return Err(PolicyReason::Workspace.into());
    }
    let new_owner = head.next.as_ref().and_then(|next| next.owner.as_deref());
    if document.owner != new_owner.unwrap_or(expected.owner) {
        return Err(PolicyReason::Owner.into());
    }
    Ok(PolicyRead {
        policy: Policy::new(document),
        head,
    })
}

/// Write a document as parts of at most 1 MiB and the head to sign. With `next` sign the head with both keys.
///
/// # Errors
///
/// The document has a problem, or it is too large.
pub fn write_policy(
    document: &PolicyDocument,
    next: Option<&NextKey>,
    knows: Option<KnowsBlock<'_>>,
) -> Result<PolicyWritten, PolicyRefusal> {
    let value = serde_json::to_value(document).map_err(|_| PolicyReason::Form)?;
    check_policy(&value, knows)?;
    let new_owner = next.and_then(|next| next.owner.as_ref());
    if new_owner.is_some_and(|owner| *owner != document.owner) {
        return Err(PolicyRefusal {
            reason: PolicyReason::Owner,
            path: Some("/owner".into()),
        });
    }
    let bytes = write_sorted_json(&value).ok_or(PolicyReason::Form)?;
    let parts = bytes.chunks(LARGEST_PART).map(|part| PolicyPart {
        digest: digest_of(part),
        bytes: part.to_vec(),
    });
    let parts: Vec<_> = parts.collect();
    let head = PolicyHead {
        protocol: document.protocol,
        kind: HeadKind::Policy,
        gateway: document.gateway.clone(),
        version: document.version,
        parts: parts.iter().map(|part| part.digest.clone()).collect(),
        size: bytes.len(),
        next: next.cloned(),
    };
    let head = serde_json::to_value(head).map_err(|_| PolicyReason::Form)?;
    check_head(&head)?;
    let head = write_sorted_json(&head).ok_or(PolicyReason::Form)?;
    Ok(PolicyWritten { head, parts })
}
