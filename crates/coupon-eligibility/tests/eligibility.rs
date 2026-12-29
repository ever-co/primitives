// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_coupon_eligibility::{
    CouponDecision, CouponInputError, CouponTerms, CustomerUsage, coupon_eligibility,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Input {
    coupon: Option<CouponTerms>,
    at: i64,
    customer: CustomerUsage,
}

impl Input {
    fn check(&self) -> Result<CouponDecision, CouponInputError> {
        coupon_eligibility(self.coupon.as_ref(), self.at, self.customer)
    }
}

#[derive(Deserialize)]
struct Case {
    name: String,
    #[serde(flatten)]
    input: Input,
    result: String,
}

#[derive(Deserialize)]
struct Vectors {
    cases: Vec<Case>,
    invalid: Vec<Input>,
}

#[test]
fn shared_examples() -> Result<(), Box<dyn std::error::Error>> {
    let v: Vectors = serde_json::from_str(include_str!(
        "../../../spec/coupon-eligibility/vectors/eligibility.json"
    ))?;
    assert_eq!(v.cases.len(), 23);
    assert_eq!(v.invalid.len(), 13);
    for case in v.cases {
        let result = case.input.check()?;
        assert_eq!(serde_json::to_value(result)?, case.result, "{}", case.name);
    }
    for bad in v.invalid {
        assert_eq!(bad.check(), Err(CouponInputError));
    }
    assert_eq!(CouponInputError.code(), "COUPON_ELIGIBILITY_INVALID_INPUT");
    Ok(())
}

#[test]
fn customer_count_wire_format() -> Result<(), serde_json::Error> {
    for s in [r#""anonymous""#, r#""pending""#, "0", "42"] {
        let usage: CustomerUsage = serde_json::from_str(s)?;
        assert_eq!(serde_json::to_string(&usage)?, s);
    }
    for bad in ["null", "true", r#""0""#, "1.5", r#""unknown""#] {
        assert!(serde_json::from_str::<CustomerUsage>(bad).is_err());
    }
    Ok(())
}
