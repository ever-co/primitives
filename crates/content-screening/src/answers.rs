// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::ScreeningError::UnreadableAnswer;
use crate::{Category, MAX_SCORE, Reading, ScreeningError};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// What was sent to the checker.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Modality {
    Text,
    Image,
}

impl Modality {
    const fn name(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Image => "image",
        }
    }
}

/// The category of each name a moderation endpoint scores. Any other name is skipped.
const MODERATION_NAMES: [(&str, Category); 13] = [
    ("sexual", Category::Sexual),
    ("sexual/minors", Category::SexualMinors),
    ("harassment", Category::Harassment),
    ("harassment/threatening", Category::Harassment),
    ("hate", Category::Hate),
    ("hate/threatening", Category::Hate),
    ("illicit", Category::Illicit),
    ("illicit/violent", Category::Illicit),
    ("self-harm", Category::SelfHarm),
    ("self-harm/intent", Category::SelfHarm),
    ("self-harm/instructions", Category::SelfHarm),
    ("violence", Category::Violence),
    ("violence/graphic", Category::Graphic),
];

const LIKELIHOODS: [(&str, u16); 5] = [
    ("VERY_UNLIKELY", 0),
    ("UNLIKELY", 250),
    ("POSSIBLE", 500),
    ("LIKELY", 750),
    ("VERY_LIKELY", 1000),
];

/// A probability from 0 to 1 as a score, rounded half up.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the range is checked first"
)]
fn score(value: Option<&Value>) -> Result<u16, ScreeningError> {
    let probability = value.and_then(Value::as_f64).ok_or(UnreadableAnswer)?;
    if !(0.0..=1.0).contains(&probability) {
        return Err(UnreadableAnswer);
    }
    Ok((probability * f64::from(MAX_SCORE) + 0.5).floor() as u16)
}

fn object(value: Option<&Value>) -> Result<&Map<String, Value>, ScreeningError> {
    value.and_then(Value::as_object).ok_or(UnreadableAnswer)
}

fn raise(scores: &mut BTreeMap<Category, u16>, category: Category, score: u16) {
    let highest = scores.entry(category).or_default();
    *highest = score.max(*highest);
}

fn reading(checker: &str, scores: BTreeMap<Category, u16>) -> Result<Reading, ScreeningError> {
    if scores.is_empty() {
        return Err(UnreadableAnswer);
    }
    Ok(Reading {
        checker: checker.to_owned(),
        scores,
    })
}

/// Read the answer of a moderation endpoint: `results[].category_scores`, and in
/// `category_applied_input_types` which of them were judged for this kind of content. A name that
/// was not judged for it is left out, whatever its score says.
///
/// # Errors
///
/// [`ScreeningError::UnreadableAnswer`] when the answer has another shape or judged nothing.
pub fn read_moderation(
    checker: &str,
    modality: Modality,
    answer: &Value,
) -> Result<Reading, ScreeningError> {
    let results = answer
        .get("results")
        .and_then(Value::as_array)
        .filter(|results| !results.is_empty())
        .ok_or(UnreadableAnswer)?;
    let mut scores = BTreeMap::new();
    for result in results {
        let given = object(result.get("category_scores"))?;
        let applied = object(result.get("category_applied_input_types"))?;
        for (name, category) in MODERATION_NAMES {
            let judged = applied
                .get(name)
                .and_then(Value::as_array)
                .is_some_and(|kinds| kinds.iter().any(|kind| kind == modality.name()));
            if judged {
                raise(&mut scores, category, score(given.get(name))?);
            }
        }
    }
    reading(checker, scores)
}

/// Read an answer that gives each of its fields a likelihood from `VERY_UNLIKELY` to
/// `VERY_LIKELY`. `fields` says which category each field stands for. A field the checker could
/// not judge (`UNKNOWN`) is left out.
///
/// # Errors
///
/// [`ScreeningError::UnreadableAnswer`] when a field is missing, holds another word, or when
/// nothing was judged.
pub fn read_likelihoods(
    checker: &str,
    fields: &BTreeMap<String, Category>,
    answer: &Value,
) -> Result<Reading, ScreeningError> {
    let given = object(Some(answer))?;
    let mut scores = BTreeMap::new();
    for (field, category) in fields {
        let word = given
            .get(field)
            .and_then(Value::as_str)
            .ok_or(UnreadableAnswer)?;
        if word == "UNKNOWN" {
            continue;
        }
        let (_, likelihood) = LIKELIHOODS
            .iter()
            .find(|(name, _)| *name == word)
            .ok_or(UnreadableAnswer)?;
        raise(&mut scores, *category, *likelihood);
    }
    reading(checker, scores)
}

/// Read a classifier's answer: a list of `{ label, score }`. `labels` says which category each
/// label stands for, and every one of them has to be in the answer. Other labels are skipped.
///
/// # Errors
///
/// [`ScreeningError::UnreadableAnswer`] when a label is missing or a score is not between 0 and 1.
pub fn read_labels(
    checker: &str,
    labels: &BTreeMap<String, Category>,
    answer: &Value,
) -> Result<Reading, ScreeningError> {
    let given = answer.as_array().ok_or(UnreadableAnswer)?;
    let mut scores = BTreeMap::new();
    for (label, category) in labels {
        let found = given
            .iter()
            .find(|entry| entry.get("label").and_then(Value::as_str) == Some(label))
            .ok_or(UnreadableAnswer)?;
        raise(&mut scores, *category, score(found.get("score"))?);
    }
    reading(checker, scores)
}
