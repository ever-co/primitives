// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod answers;
mod judgement;
mod motion;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

pub use answers::{Modality, read_labels, read_likelihoods, read_moderation};
pub use judgement::{JUDGEMENT_INSTRUCTIONS, judgement_schema, read_judgement};
pub use motion::{Motion, read_motion};

/// The highest score, and the highest limit.
pub const MAX_SCORE: u16 = 1000;

const MAX_CHECKER: usize = 64;

/// What content can be refused for.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    /// Nudity and sexual acts.
    Sexual,
    /// A minor shown or described in a sexual way.
    SexualMinors,
    /// Revealing or suggestive, without nudity.
    Suggestive,
    Violence,
    /// Blood, injuries and dead bodies.
    Graphic,
    /// Hate symbols and attacks on a protected group.
    Hate,
    Harassment,
    SelfHarm,
    /// Drugs, weapons for sale and other unlawful goods.
    Illicit,
}

impl Category {
    pub const ALL: [Self; 9] = [
        Self::Sexual,
        Self::SexualMinors,
        Self::Suggestive,
        Self::Violence,
        Self::Graphic,
        Self::Hate,
        Self::Harassment,
        Self::SelfHarm,
        Self::Illicit,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Sexual => "sexual",
            Self::SexualMinors => "sexual-minors",
            Self::Suggestive => "suggestive",
            Self::Violence => "violence",
            Self::Graphic => "graphic",
            Self::Hate => "hate",
            Self::Harassment => "harassment",
            Self::SelfHarm => "self-harm",
            Self::Illicit => "illicit",
        }
    }
}

/// What one checker said. A category it cannot judge is absent, which is not a score of 0.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Reading {
    pub checker: String,
    /// From 0 (certainly not) to 1000 (certainly).
    pub scores: BTreeMap<Category, u16>,
}

/// From which score a category is reviewed by a person, and from which it is refused.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refuse: Option<u16>,
}

/// The categories that matter to one surface. Every one of them has to be judged.
pub type Policy = BTreeMap<Category, Limits>;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Allow,
    /// A person has to look before it is shown.
    Review,
    Refuse,
    /// Not every category was judged. Keep the content hidden and ask again.
    Unavailable,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct Decision {
    pub outcome: Outcome,
    /// The categories that led to the outcome: over their limit, or not judged.
    pub categories: Vec<Category>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScreeningError {
    /// A policy or a reading that cannot be used.
    InvalidInput,
    /// A checker's answer that does not say what it should.
    UnreadableAnswer,
}

impl ScreeningError {
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "SCREENING_INVALID_INPUT",
            Self::UnreadableAnswer => "SCREENING_UNREADABLE_ANSWER",
        }
    }
}

impl fmt::Display for ScreeningError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for ScreeningError {}

fn usable_limits(limits: Limits) -> bool {
    let in_range = |limit: u16| (1..=MAX_SCORE).contains(&limit);
    match (limits.review, limits.refuse) {
        (None, None) => false,
        (Some(only), None) | (None, Some(only)) => in_range(only),
        (Some(review), Some(refuse)) => in_range(review) && in_range(refuse) && review < refuse,
    }
}

fn usable_reading(reading: &Reading) -> bool {
    let named = !reading.checker.is_empty() && reading.checker.chars().count() <= MAX_CHECKER;
    named && reading.scores.values().all(|score| *score <= MAX_SCORE)
}

/// Combine the readings of every checker that answered. The highest score of a category counts.
///
/// A refusal stands even when another category was not judged. Anything else waits until every
/// category of the policy was judged, so a checker that is down never lets content through.
///
/// # Errors
///
/// [`ScreeningError::InvalidInput`] for an empty policy, a limit or a score out of range, a review
/// limit that is not below the refusal limit, or a checker without a name.
pub fn decide(policy: &Policy, readings: &[Reading]) -> Result<Decision, ScreeningError> {
    let usable = !policy.is_empty()
        && policy.values().all(|limits| usable_limits(*limits))
        && readings.iter().all(usable_reading);
    if !usable {
        return Err(ScreeningError::InvalidInput);
    }
    let mut refused = Vec::new();
    let mut reviewed = Vec::new();
    let mut unjudged = Vec::new();
    for (category, limits) in policy {
        let highest = readings
            .iter()
            .filter_map(|reading| reading.scores.get(category))
            .max();
        let Some(score) = highest else {
            unjudged.push(*category);
            continue;
        };
        if limits.refuse.is_some_and(|limit| *score >= limit) {
            refused.push(*category);
        } else if limits.review.is_some_and(|limit| *score >= limit) {
            reviewed.push(*category);
        }
    }
    let (outcome, categories) = if !refused.is_empty() {
        (Outcome::Refuse, refused)
    } else if !unjudged.is_empty() {
        (Outcome::Unavailable, unjudged)
    } else if !reviewed.is_empty() {
        (Outcome::Review, reviewed)
    } else {
        (Outcome::Allow, Vec::new())
    };
    Ok(Decision {
        outcome,
        categories,
    })
}
