// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_json_list_budget::{JsonListRange, Keep, fit_json_list};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Range {
    start: usize,
    end: usize,
    bytes: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    sizes: Vec<i64>,
    budget: Option<i64>,
    keep: String,
    expected: Option<Range>,
    code: Option<String>,
}

#[test]
fn shared_cases() -> Result<(), serde_json::Error> {
    let cases: Vec<Case> = serde_json::from_str(include_str!(
        "../../../spec/json-list-budget/vectors/ranges.json"
    ))?;
    assert_eq!(cases.len(), 30);
    for case in cases {
        let keep = match case.keep.as_str() {
            "head" => Keep::Head,
            "tail" => Keep::Tail,
            _ => panic!("unknown list end"),
        };
        let actual = fit_json_list(&case.sizes, case.budget, keep).map_err(|error| error.code());
        let expected = case.expected.map(|r| JsonListRange {
            start: r.start,
            end: r.end,
            bytes: r.bytes,
        });
        match case.code {
            Some(code) => assert_eq!(actual, Err(code.as_str()), "{}", case.name),
            None => assert_eq!(actual, Ok(expected), "{}", case.name),
        }
    }
    Ok(())
}

#[test]
fn every_short_list_matches_the_largest_fitting_slice() {
    let mut cases = 0;
    for len in 0..=5 {
        for mask in 0_i64..(1_i64 << (len * 2)) {
            let sizes: Vec<i64> = (0..len)
                .map(|pos| 1 + ((mask >> (2 * pos)) & 3_i64))
                .collect();
            for keep in [Keep::Head, Keep::Tail] {
                for budget in 0..=26 {
                    let expected = (1..=len).rev().find_map(|count| {
                        let start = if keep == Keep::Head { 0 } else { len - count };
                        let end = start + count;
                        let bytes = sizes[start..end].iter().sum::<i64>() + count as i64 + 1;
                        (bytes <= budget).then_some(JsonListRange { start, end, bytes })
                    });
                    assert_eq!(fit_json_list(&sizes, Some(budget), keep), Ok(expected));
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 73710);
}
