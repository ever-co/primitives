// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_invoice_settlement::{
    InvoiceCurrency, InvoiceError, InvoiceInput, InvoicePosting, InvoiceState,
    confirmed_invoice_amount, settle_invoice,
};
use serde::Deserialize;
use serde_json::{Value, from_value, json, to_value};

type Check = Result<(), Box<dyn std::error::Error>>;

#[derive(Deserialize)]
struct Success {
    name: String,
    input: InvoiceInput,
    expected: Value,
}

#[derive(Deserialize)]
struct Payment {
    name: String,
    invoice: InvoiceCurrency,
    payment: InvoicePosting,
    expected: Option<String>,
}

#[derive(Deserialize)]
struct Failure {
    name: String,
    input: Value,
    code: String,
}

#[derive(Deserialize)]
struct Vectors {
    balances: Vec<Success>,
    incoming: Vec<Payment>,
    errors: Vec<Failure>,
}

#[test]
fn shared_settlement_contract() -> Check {
    let cases: Vectors = serde_json::from_str(include_str!(
        "../../../spec/invoice-settlement/vectors/settlement.json"
    ))?;
    assert_eq!(
        (
            cases.balances.len(),
            cases.incoming.len(),
            cases.errors.len()
        ),
        (16, 14, 26)
    );
    for case in cases.balances {
        let mut input = case.input;
        let balance = settle_invoice(&input)?;
        assert_eq!(to_value(&balance)?, case.expected, "{}", case.name);
        input.payments.reverse();
        assert_eq!(settle_invoice(&input)?, balance, "reverse {}", case.name);
    }
    for case in cases.incoming {
        assert_eq!(
            confirmed_invoice_amount(&case.invoice, &case.payment)?,
            case.expected,
            "{}",
            case.name
        );
    }
    for case in cases.errors {
        let result = from_value::<InvoiceInput>(case.input)
            .map_err(|_| InvoiceError::InvalidInput)
            .and_then(|input| settle_invoice(&input));
        assert_eq!(
            result.err().map(|e| e.code()),
            Some(case.code.as_str()),
            "{}",
            case.name
        );
    }
    Ok(())
}

#[test]
fn named_fields_only() {
    assert!(from_value::<InvoiceCurrency>(json!(["EUR", 2])).is_err());
    assert!(from_value::<InvoiceInput>(json!(["EUR", 2, "10", []])).is_err());
    assert!(
        from_value::<InvoiceInput>(json!({
            "currency":"EUR", "currencyDecimals":2, "total":"10", "payments":[["EUR","1"]]
        }))
        .is_err()
    );
    assert!(
        serde_json::from_str::<InvoicePosting>(r#"{"currency":"EUR","amount":"5","amount":"1"}"#)
            .is_err()
    );
}

#[test]
fn validate_foreign_amounts_and_currency_codes() {
    let terms = InvoiceCurrency {
        currency: "USD".into(),
        currency_decimals: 2,
    };
    for amount in ["\u{feff}2", "1\n", " +1", "2 ", "٠", "-.5", "1e2"] {
        let row = InvoicePosting {
            currency: "EUR".into(),
            amount: amount.into(),
        };
        assert_eq!(
            confirmed_invoice_amount(&terms, &row),
            Err(InvoiceError::InvalidInput)
        );
    }
    let row = InvoicePosting {
        currency: "eUr".into(),
        amount: "0".into(),
    };
    assert_eq!(
        confirmed_invoice_amount(&terms, &row),
        Err(InvoiceError::InvalidInput)
    );
}

#[test]
fn historical_precision_and_signed_ties() -> Check {
    for digits in 0..=12 {
        let terms = InvoiceCurrency {
            currency: "EUR".into(),
            currency_decimals: digits,
        };
        let unit = if digits == 0 {
            "1".into()
        } else {
            format!("0.{}1", "0".repeat(digits as usize - 1))
        };
        let mut payment = InvoicePosting {
            currency: "EUR".into(),
            amount: unit.clone(),
        };
        assert_eq!(
            confirmed_invoice_amount(&terms, &payment)?,
            Some(unit.clone())
        );
        if digits == 12 {
            continue;
        }
        let half = format!("0.{}5", "0".repeat(digits as usize));
        payment.amount = half.clone();
        assert_eq!(confirmed_invoice_amount(&terms, &payment)?, None);
        for sign in ["", "-"] {
            payment.amount = format!("{sign}{unit}");
            let balance = settle_invoice(&InvoiceInput {
                currency: "EUR".into(),
                currency_decimals: digits,
                total: format!("{sign}{half}"),
                payments: vec![payment.clone()],
            })?;
            assert_eq!(balance.rounded_total, payment.amount);
            assert_eq!(balance.state, InvoiceState::Settled);
        }
    }
    Ok(())
}
