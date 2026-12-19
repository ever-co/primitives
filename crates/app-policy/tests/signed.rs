// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

mod common;

use common::{Change, Failure, edited, knows};
use ever_app_policy::*;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

type Key = Map<String, Value>;

#[derive(Deserialize)]
struct Vectors {
    keys: HashMap<String, Key>,
    expected: Map<String, Value>,
    small: Value,
    parts: HashMap<String, String>,
    reads: Vec<Read>,
    writes: Vec<Write>,
}

#[derive(Deserialize)]
struct Read {
    note: String,
    head: String,
    /// Names of the keys that signed, or other bytes that the first one signed.
    signed: Vec<String>,
    #[serde(default)]
    expected: Map<String, Value>,
    #[serde(default)]
    parts: HashMap<String, Option<String>>,
    known: Option<Vec<String>>,
    refused: Option<Refused>,
}

#[derive(Deserialize)]
struct Refused {
    by: Option<String>,
    reason: PolicyReason,
    path: Option<String>,
}

#[derive(Deserialize)]
struct Write {
    note: String,
    document: String,
    #[serde(flatten)]
    change: Change,
    #[serde(default)]
    groups: usize,
    next: Option<NextKey>,
    known: Option<Vec<String>>,
    head: Option<String>,
    sizes: Option<Vec<usize>>,
    refused: Option<Refused>,
}

/// The vectors show which key signed, so a digest stands for the signature here.
fn sign(key: &Key, head: &[u8]) -> Vec<u8> {
    let name = key.get("x").and_then(Value::as_str).unwrap_or_default();
    let digest = Sha256::new().chain_update(name).chain_update(head);
    digest.finalize().to_vec()
}

fn verify(key: &Key, signature: &[u8], head: &[u8]) -> bool {
    sign(key, head) == signature
}

fn vectors() -> Result<Vectors, Failure> {
    let source = include_str!("../../../spec/app-policy/vectors/signed.json");
    Ok(serde_json::from_str(source)?)
}

impl Refused {
    fn refusal(&self) -> PolicyRefusal {
        PolicyRefusal {
            reason: self.reason,
            path: self.path.clone(),
        }
    }
}

#[test]
fn reads() -> Result<(), Failure> {
    let vectors = vectors()?;
    assert_eq!(vectors.reads.len(), 59);
    for row in &vectors.reads {
        let note = &row.note;
        let head = row.head.as_bytes();
        let signatures = row.signed.iter().map(|name| match vectors.keys.get(name) {
            Some(key) => sign(key, head),
            None => sign(&vectors.keys["old"], name.as_bytes()),
        });
        let signatures: Vec<_> = signatures.collect();
        let signed = SignedHead {
            head,
            signature: signatures.first().map_or(&[], Vec::as_slice),
            next_signature: signatures.get(1).map(Vec::as_slice),
        };
        let field = |name: &str| row.expected.get(name).or(vectors.expected.get(name));
        let text = |name: &str| field(name).and_then(Value::as_str).ok_or("no text");
        let expected = PolicyExpected {
            gateway: text("gateway")?,
            workspace: text("workspace")?,
            owner: text("owner")?,
            key: &vectors.keys[text("key")?],
            newer_than: field("newerThan")
                .and_then(Value::as_u64)
                .ok_or("no number")?,
        };
        let refused = row.refused.as_ref();
        let head = read_policy_head(signed, expected, verify);
        match refused.filter(|refused| refused.by.as_deref() == Some("head")) {
            Some(refused) => assert_eq!(head.as_ref().err(), Some(&refused.refusal()), "{note}"),
            None => {
                let head = head.as_ref().map_err(|found| format!("{note}: {found}"))?;
                let written: Value = serde_json::from_str(&row.head)?;
                assert_eq!(serde_json::to_value(head)?, written, "{note}");
            }
        }
        let part_of = |digest: &str| match row.parts.get(digest) {
            Some(part) => part.as_deref(),
            None => vectors.parts.get(digest).map(String::as_str),
        };
        let known = row.known.as_deref().map(knows);
        let knows = known.as_ref().map(|knows| knows as KnowsBlock<'_>);
        let read = read_policy(signed, part_of, expected, verify, knows);
        if let Some(refused) = refused {
            assert_eq!(read.err(), Some(refused.refusal()), "{note}");
            continue;
        }
        let read = read.map_err(|found| format!("{note}: {found}"))?;
        let text: Option<String> = read
            .head
            .parts
            .iter()
            .map(|digest| part_of(digest))
            .collect();
        let document: Value = serde_json::from_str(&text.ok_or("no part")?)?;
        assert_eq!(
            serde_json::to_value(read.policy.document())?,
            document,
            "{note}"
        );
        assert_eq!(Ok(read.head), head, "{note}");
    }
    Ok(())
}

#[test]
fn writes() -> Result<(), Failure> {
    let vectors = vectors()?;
    assert_eq!(vectors.writes.len(), 10);
    let example = include_str!("../../../spec/app-policy/vectors/example.json");
    let example: Value = serde_json::from_str(example)?;
    for row in &vectors.writes {
        let note = &row.note;
        let is_small = row.document == "small";
        let base = if is_small { &vectors.small } else { &example };
        let mut document = PolicyDocument::deserialize(edited(base, &row.change)?)?;
        for at in 0..row.groups {
            let group = json!({ "id": format!("grp_{at}"), "name": "é".repeat(200) });
            document.groups.push(PolicyGroup::deserialize(group)?);
        }
        let known = row.known.as_deref().map(knows);
        let knows = known.as_ref().map(|knows| knows as KnowsBlock<'_>);
        let written = write_policy(&document, row.next.as_ref(), knows);
        if let Some(refused) = &row.refused {
            assert_eq!(written.err(), Some(refused.refusal()), "{note}");
            continue;
        }
        let PolicyWritten { head, parts } = written.map_err(|found| format!("{note}: {found}"))?;
        assert_eq!(Some(str::from_utf8(&head)?), row.head.as_deref(), "{note}");
        let sizes: Vec<_> = parts.iter().map(|part| part.bytes.len()).collect();
        assert_eq!(Some(sizes), row.sizes, "{note}");

        let [old, new] = ["old", "new"].map(|name| sign(&vectors.keys[name], &head));
        let signed = SignedHead {
            head: &head,
            signature: &old,
            next_signature: Some(&new),
        };
        let part_of = |digest: &str| {
            let part = parts.iter().find(|part| part.digest == digest);
            part.map(|part| part.bytes.as_slice())
        };
        let expected = PolicyExpected {
            gateway: "gtw_home",
            workspace: "wks_north",
            owner: "cp_main",
            key: &vectors.keys["old"],
            newer_than: 0,
        };
        let read = read_policy(signed, part_of, expected, verify, knows);
        let read = read.map_err(|found| format!("{note}: {found}"))?;
        assert_eq!(*read.policy.document(), document, "{note}");
    }
    Ok(())
}

#[test]
fn refusals_have_words() {
    let refusal = PolicyRefusal {
        reason: PolicyReason::FieldUnknown,
        path: Some("/apps/0/extra".into()),
    };
    assert_eq!(refusal.to_string(), "field_unknown at /apps/0/extra");
}
