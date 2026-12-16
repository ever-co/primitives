// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ErrorDetail {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
}

pub type ErrorDetails = BTreeMap<String, ErrorDetail>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidError {
    Code,
    NonFiniteNumber,
}

impl fmt::Display for InvalidError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Code => "invalid domain error code",
            Self::NonFiniteNumber => "error details must contain only finite numbers",
        })
    }
}

impl std::error::Error for InvalidError {}

/// Codes use ASCII uppercase letters and digits, with single underscore separators.
#[must_use]
pub fn is_valid_code(code: &str) -> bool {
    code.len() <= 80
        && code.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
        && code.split('_').all(|segment| {
            !segment.is_empty()
                && segment
                    .bytes()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "WireError")]
pub struct DomainError {
    code: String,
    message: String,
    details: ErrorDetails,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireError {
    code: String,
    message: String,
    details: ErrorDetails,
}

impl TryFrom<WireError> for DomainError {
    type Error = InvalidError;

    fn try_from(raw: WireError) -> Result<Self, Self::Error> {
        Self::new(raw.code, raw.message, raw.details)
    }
}

impl DomainError {
    /// Validate both new errors and payloads decoded by Serde.
    pub fn new(
        code: impl Into<String>,
        message: impl Into<String>,
        details: ErrorDetails,
    ) -> Result<Self, InvalidError> {
        let code = code.into();
        if !is_valid_code(&code) {
            return Err(InvalidError::Code);
        }
        if details
            .values()
            .any(|v| matches!(v, ErrorDetail::Number(n) if !n.is_finite()))
        {
            return Err(InvalidError::NonFiniteNumber);
        }
        Ok(Self {
            code,
            message: message.into(),
            details,
        })
    }

    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    #[must_use]
    pub fn details(&self) -> &ErrorDetails {
        &self.details
    }
}

impl fmt::Display for DomainError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for DomainError {}
