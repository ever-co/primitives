// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_app_policy::OpenBlock;
use serde::Deserialize;
use serde_json::{Map, Value};

pub type Failure = Box<dyn std::error::Error>;

/// The changes of a row: values to set and fields to remove, by their JSON Pointer.
#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Change {
    pub set: Map<String, Value>,
    pub remove: Vec<String>,
}

pub fn edited(document: &Value, change: &Change) -> Result<Value, Failure> {
    let mut document = document.clone();
    for (path, value) in &change.set {
        if let Some(at) = document.pointer_mut(path) {
            *at = value.clone();
            continue;
        }
        let (parent, name) = path.rsplit_once('/').ok_or("no place")?;
        match document.pointer_mut(parent) {
            Some(Value::Object(block)) => {
                let name = name.replace("~1", "/").replace("~0", "~");
                block.insert(name, value.clone());
            }
            Some(Value::Array(list)) if name == list.len().to_string() => list.push(value.clone()),
            _ => return Err("no such place".into()),
        }
    }
    for path in &change.remove {
        let (parent, name) = path.rsplit_once('/').ok_or("no place")?;
        match document.pointer_mut(parent) {
            Some(Value::Object(block)) => drop(block.remove(name).ok_or("no such field")?),
            Some(Value::Array(list)) => drop(list.remove(name.parse()?)),
            _ => return Err("no such place".into()),
        }
    }
    Ok(document)
}

/// A function that knows these blocks.
pub fn knows(known: &[String]) -> impl Fn(OpenBlock, &Map<String, Value>) -> bool {
    move |name, _| {
        let name = match name {
            OpenBlock::Limits => "limits",
            OpenBlock::Services => "services",
            OpenBlock::SignIn => "signIn",
        };
        known.iter().any(|known| known == name)
    }
}
