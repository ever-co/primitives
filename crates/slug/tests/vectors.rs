// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_slug::{SlugProfile, SlugViolation, slug_hash, slug_violation, slugify, truncate_slug};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
enum Vector {
    Normalize {
        profile: Profile,
        input: String,
        expected: String,
    },
    Check {
        input: String,
        #[serde(rename = "minLength")]
        min_length: usize,
        #[serde(rename = "maxLength")]
        max_length: usize,
        expected: Option<String>,
    },
    Truncate {
        input: String,
        #[serde(rename = "maxLength")]
        max_length: usize,
        expected: String,
    },
    Hash {
        input: String,
        expected: String,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Profile {
    Fold,
    Identifier,
    Compact,
    International,
    Separated,
}

impl From<Profile> for SlugProfile {
    fn from(p: Profile) -> Self {
        match p {
            Profile::Fold => SlugProfile::Fold,
            Profile::Identifier => SlugProfile::Identifier,
            Profile::Compact => SlugProfile::Compact,
            Profile::International => SlugProfile::International,
            Profile::Separated => SlugProfile::Separated,
        }
    }
}

#[test]
fn slug_vectors() -> Result<(), Box<dyn std::error::Error>> {
    let data = include_str!("../../../spec/slug/vectors/slug.json");
    let vectors: Vec<Vector> = serde_json::from_str(data)?;

    assert_eq!(vectors.len(), 130);
    for vector in vectors {
        match vector {
            Vector::Normalize {
                profile,
                input,
                expected,
            } => {
                let result = slugify(&input, profile.into());
                assert_eq!(result, expected);
            }
            Vector::Check {
                input,
                min_length,
                max_length,
                expected,
            } => {
                let violation = slug_violation(&input, min_length, max_length)?;
                assert_eq!(violation.map(SlugViolation::as_str), expected.as_deref());
            }
            Vector::Truncate {
                input,
                max_length,
                expected,
            } => {
                let result = truncate_slug(&input, max_length)?;
                assert_eq!(result, expected);
            }
            Vector::Hash { input, expected } => {
                let result = slug_hash(&input);
                assert_eq!(result, expected);
            }
        }
    }

    Ok(())
}

#[test]
fn rejects_bad_bounds_and_noncanonical_text() {
    for value in ["a--b", "--", "É", "🌍", "a_"] {
        assert_eq!(
            truncate_slug(value, 1).err().map(|error| error.code()),
            Some("VALIDATION_FAILED")
        );
    }
    assert!(truncate_slug("", 0).is_err());
    assert!(slug_violation("a", 3, 1).is_err());
    assert!(slug_violation("a", 0, 3).is_err());
}
