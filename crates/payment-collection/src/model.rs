// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PaymentCollectionStatus {
    NotPaid,
    Awaiting,
    Failed,
    PartiallyAuthorized,
    Authorized,
    PartiallyCaptured,
    Completed,
    Canceled,
}

/// All amounts belong to one collection in a single currency.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentCollectionSnapshot {
    pub currency: String,
    pub amount: String,
    pub authorized_amount: String,
    pub captured_amount: String,
    pub refunded_amount: String,
    pub canceled_amount: String,
    pub status: PaymentCollectionStatus,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "SCREAMING_SNAKE_CASE", deny_unknown_fields)]
pub enum PaymentCollectionChange {
    Authorize { amount: String },
    Capture { amount: String },
    Refund { amount: String },
    Cancel { amount: String },
    Await {},
    Fail {},
}

/// Only the changed counter and the resulting status are returned.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentCollectionPatch {
    pub status: PaymentCollectionStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorized_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captured_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refunded_amount: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canceled_amount: Option<String>,
}
