// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use base64::{Engine as _, engine::general_purpose::STANDARD};
use ever_content_screening::{
    Category, Decision, JUDGEMENT_INSTRUCTIONS, Modality, Motion, Policy, Reading, ScreeningError,
    decide, judgement_schema, read_judgement, read_labels, read_likelihoods, read_moderation,
    read_motion,
};
use serde::Deserialize;
use serde_json::{Value, from_str, from_value};
use std::collections::BTreeMap;

type Check = Result<(), Box<dyn std::error::Error>>;

#[derive(Deserialize)]
struct DecisionCase {
    name: String,
    policy: Value,
    readings: Value,
    expected: Option<Decision>,
    code: Option<String>,
}

fn decided(case: &DecisionCase) -> Result<Decision, ScreeningError> {
    let policy: Policy =
        from_value(case.policy.clone()).map_err(|_| ScreeningError::InvalidInput)?;
    let readings: Vec<Reading> =
        from_value(case.readings.clone()).map_err(|_| ScreeningError::InvalidInput)?;
    decide(&policy, &readings)
}

#[test]
fn shared_decisions() -> Check {
    let cases: Vec<DecisionCase> = from_str(include_str!(
        "../../../spec/content-screening/vectors/decisions.json"
    ))?;
    assert_eq!(cases.len(), 33);
    for case in cases {
        match decided(&case) {
            Ok(decision) => assert_eq!(Some(decision), case.expected, "{}", case.name),
            Err(error) => assert_eq!(Some(error.code()), case.code.as_deref(), "{}", case.name),
        }
    }
    Ok(())
}

#[derive(Deserialize)]
struct AnswerCase {
    kind: String,
    name: String,
    modality: Option<Modality>,
    #[serde(default)]
    map: BTreeMap<String, Category>,
    answer: Value,
    expected: Option<BTreeMap<Category, u16>>,
    code: Option<String>,
}

fn read(case: &AnswerCase) -> Result<Reading, ScreeningError> {
    match case.kind.as_str() {
        "moderation" => {
            let modality = case.modality.ok_or(ScreeningError::InvalidInput)?;
            read_moderation("checker", modality, &case.answer)
        }
        "likelihoods" => read_likelihoods("checker", &case.map, &case.answer),
        "labels" => read_labels("checker", &case.map, &case.answer),
        "judgement" => read_judgement("checker", &case.answer),
        _ => Err(ScreeningError::InvalidInput),
    }
}

#[test]
fn shared_answers() -> Check {
    let cases: Vec<AnswerCase> = from_str(include_str!(
        "../../../spec/content-screening/vectors/answers.json"
    ))?;
    assert_eq!(cases.len(), 32);
    for case in cases {
        match read(&case) {
            Ok(reading) => {
                assert_eq!(reading.checker, "checker", "{}", case.name);
                assert_eq!(Some(reading.scores), case.expected, "{}", case.name);
            }
            Err(error) => assert_eq!(Some(error.code()), case.code.as_deref(), "{}", case.name),
        }
    }
    Ok(())
}

#[derive(Deserialize)]
struct PictureCase {
    name: String,
    base64: String,
    motion: Motion,
}

#[test]
fn a_moving_picture_is_told_from_a_still_one() -> Check {
    let cases: Vec<PictureCase> = from_str(include_str!(
        "../../../spec/content-screening/vectors/motion.json"
    ))?;
    for case in cases {
        let bytes = STANDARD.decode(&case.base64)?;
        assert_eq!(read_motion(&bytes), case.motion, "{}", case.name);
    }
    Ok(())
}

#[test]
fn a_model_is_asked_the_same_in_every_language() -> Check {
    let schema: Value = from_str(include_str!(
        "../../../spec/content-screening/vectors/judgement-schema.json"
    ))?;
    assert_eq!(judgement_schema(), schema);
    let text = include_str!("../../../spec/content-screening/vectors/instructions.txt");
    assert_eq!(JUDGEMENT_INSTRUCTIONS, text.replace('\r', "").trim_end());
    Ok(())
}

#[test]
fn the_instructions_explain_every_category_and_level() {
    for category in Category::ALL {
        let explained = format!("\n{}: ", category.name());
        assert!(JUDGEMENT_INSTRUCTIONS.contains(&explained), "{explained}");
    }
}
