// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]

mod model;
pub use model::*;

use PaymentCollectionChange as Change;
use PaymentCollectionError as Error;
use PaymentCollectionStatus as Status;
use ever_money::{BigInt, Money, MoneyError};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PaymentCollectionError {
    InvalidInput,
    Overflow,
    AuthorizationLimit,
    CaptureLimit,
    RefundLimit,
    CancellationLimit,
}

impl PaymentCollectionError {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidInput => "PAYMENT_COLLECTION_INVALID_INPUT",
            Self::Overflow => "MONEY_AMOUNT_OVERFLOW",
            Self::AuthorizationLimit => "PAYMENT_AMOUNT_EXCEEDS_AUTHORIZED",
            Self::CaptureLimit => "PAYMENT_OVER_CAPTURE",
            Self::RefundLimit => "REFUND_AMOUNT_EXCEEDS_CAPTURED",
            Self::CancellationLimit => "PAYMENT_CANCEL_EXCEEDS_AUTHORIZED",
        }
    }
}

impl fmt::Display for PaymentCollectionError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.code())
    }
}

impl std::error::Error for PaymentCollectionError {}

impl From<MoneyError> for PaymentCollectionError {
    fn from(error: MoneyError) -> Self {
        match error {
            MoneyError::AmountOverflow => Self::Overflow,
            _ => Self::InvalidInput,
        }
    }
}

struct Balances {
    total: Money,
    authorized: Money,
    captured: Money,
    refunded: Money,
    canceled: Money,
    status: Status,
}

fn positive(money: &Money) -> bool {
    money.amount().units() > &BigInt::from(0)
}

fn amount(text: &str, currency: &str) -> Result<Money, Error> {
    if !text.is_ascii() || text.trim() != text {
        return Err(Error::InvalidInput);
    }
    let money = Money::new(text, currency)?;
    if money.amount().units() < &BigInt::from(0) {
        return Err(Error::InvalidInput);
    }
    Ok(money)
}

impl Balances {
    fn read(input: &PaymentCollectionSnapshot) -> Result<Self, Error> {
        let code = input.currency.as_str();
        if code.len() != 3 || !code.bytes().all(|c| c.is_ascii_uppercase()) {
            return Err(Error::InvalidInput);
        }
        let total = amount(&input.amount, code)?;
        if !positive(&total) {
            return Err(Error::InvalidInput);
        }
        Ok(Self {
            total,
            authorized: amount(&input.authorized_amount, code)?,
            captured: amount(&input.captured_amount, code)?,
            refunded: amount(&input.refunded_amount, code)?,
            canceled: amount(&input.canceled_amount, code)?,
            status: input.status,
        })
    }

    fn active(&self) -> bool {
        [
            &self.authorized,
            &self.captured,
            &self.refunded,
            &self.canceled,
        ]
        .into_iter()
        .any(positive)
    }

    fn derive(&self) -> Status {
        if positive(&self.captured) {
            let due = self.total.amount().subtract(self.canceled.amount());
            return if self.captured.amount().compare(&due).is_ge() {
                Status::Completed
            } else {
                Status::PartiallyCaptured
            };
        }
        if self.canceled.amount().compare(self.total.amount()).is_ge() {
            return Status::Canceled;
        }
        if positive(&self.authorized) {
            return if self
                .authorized
                .amount()
                .compare(self.total.amount())
                .is_ge()
            {
                Status::Authorized
            } else {
                Status::PartiallyAuthorized
            };
        }
        match self.status {
            Status::Awaiting | Status::Failed => self.status,
            _ => Status::NotPaid,
        }
    }
}

fn increase(current: &mut Money, by: &str, ceiling: &Money, limit: Error) -> Result<String, Error> {
    let delta = amount(by, current.currency())?;
    // Check the ceiling before constructing a sum that could exceed the money width.
    if current.amount().compare(ceiling.amount()).is_gt()
        || delta
            .amount()
            .compare(ceiling.subtract(current)?.amount())
            .is_gt()
    {
        return Err(limit);
    }
    *current = current.add(&delta)?;
    Ok(current.amount().to_string())
}

/// A positive counter prevents a late session hint from overwriting the status.
pub fn payment_collection_has_activity(
    input: &PaymentCollectionSnapshot,
) -> Result<bool, PaymentCollectionError> {
    Ok(Balances::read(input)?.active())
}

/// Classify the gross balances. Refunds do not reopen captured capacity.
pub fn derive_payment_collection_status(
    input: &PaymentCollectionSnapshot,
) -> Result<PaymentCollectionStatus, PaymentCollectionError> {
    Ok(Balances::read(input)?.derive())
}

/// Check one aggregate movement or session hint. None means no write.
pub fn plan_payment_collection_change(
    input: &PaymentCollectionSnapshot,
    change: &PaymentCollectionChange,
) -> Result<Option<PaymentCollectionPatch>, PaymentCollectionError> {
    let mut b = Balances::read(input)?;
    let mut patch = PaymentCollectionPatch {
        status: b.status,
        authorized_amount: None,
        captured_amount: None,
        refunded_amount: None,
        canceled_amount: None,
    };
    match change {
        Change::Await {} | Change::Fail {} => {
            if b.active() {
                return Ok(None);
            }
            patch.status = if matches!(change, Change::Await {}) {
                Status::Awaiting
            } else {
                Status::Failed
            };
            return Ok(Some(patch));
        }
        Change::Authorize { amount } => {
            patch.authorized_amount = Some(increase(
                &mut b.authorized,
                amount,
                &b.total,
                Error::AuthorizationLimit,
            )?);
        }
        Change::Capture { amount } => {
            patch.captured_amount = Some(increase(
                &mut b.captured,
                amount,
                &b.total,
                Error::CaptureLimit,
            )?);
        }
        Change::Refund { amount } => {
            patch.refunded_amount = Some(increase(
                &mut b.refunded,
                amount,
                &b.captured,
                Error::RefundLimit,
            )?);
        }
        Change::Cancel { amount } => {
            let remaining = b.authorized.subtract(&b.captured)?;
            patch.canceled_amount = Some(increase(
                &mut b.canceled,
                amount,
                &remaining,
                Error::CancellationLimit,
            )?);
        }
    }
    patch.status = b.derive();
    Ok(Some(patch))
}
