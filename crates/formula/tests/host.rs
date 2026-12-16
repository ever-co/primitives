// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_formula::*;
use serde_json::{Value, json};
use std::ops::RangeInclusive;

#[derive(Debug)]
struct Choose;
impl Function for Choose {
    fn arity(&self) -> RangeInclusive<usize> {
        2..=2
    }
    fn result_type(&self, args: &[Type]) -> Result<Type, Option<usize>> {
        if args[0] != Type::Boolean {
            return Err(Some(0));
        }
        Ok(args[1].clone())
    }
    fn step(
        &self,
        args: &[Option<Val>],
        _: Option<i32>,
        budget: &mut Budget,
    ) -> Result<Step, &'static str> {
        budget.spend(1)?;
        match &args[0] {
            None => Ok(Step::Read(0)),
            Some(Val::Boolean(true)) => Ok(match &args[1] {
                None => Step::Read(1),
                Some(v) => Step::Return(v.clone()),
            }),
            _ => Ok(Step::Return(Val::Null)),
        }
    }
}

#[derive(Debug)]
struct Bad(bool);
impl Function for Bad {
    fn arity(&self) -> RangeInclusive<usize> {
        1..=1
    }
    fn result_type(&self, _: &[Type]) -> Result<Type, Option<usize>> {
        Ok(Type::Boolean)
    }
    fn step(
        &self,
        _: &[Option<Val>],
        _: Option<i32>,
        _: &mut Budget,
    ) -> Result<Step, &'static str> {
        Ok(if self.0 {
            Step::Read(0)
        } else {
            Step::Return(Val::Text("bad".to_owned()))
        })
    }
}
fn schema() -> Type {
    Type::Record(Default::default())
}

#[test]
fn catalogue_owns_lazy_extensions() -> Result<(), &'static str> {
    let mut functions = Catalogue::default();
    functions.register("choose", Choose)?;
    for invalid in ["choose", "if", "today", "Choose", "a.b", "0start", "or", ""] {
        assert!(functions.register(invalid, Choose).is_err());
    }
    assert!(compile("choose(true, 1)", &schema()).is_err());
    assert!(compile_with("choose(1,2)", &schema(), &functions).is_err());
    assert!(compile_with("choose(true)", &schema(), &functions).is_err());
    for (source, expected) in [
        ("choose(false, 1/0)", Value::Null),
        ("CHOOSE(true, 1+2)", json!("3")),
    ] {
        let checked = compile_with(source, &schema(), &functions).map_err(|_| "compile")?;
        let result = checked
            .evaluate(&json!({}), None, &mut Budget::default())
            .map_err(|_| "extension")?;
        assert_eq!(result.to_plain()?, expected);
    }
    for (name, repeats) in [("repeat", true), ("wrong_type", false)] {
        functions.register(name, Bad(repeats))?;
        let plan =
            compile_with(&format!("{name}(1)"), &schema(), &functions).map_err(|_| "compile")?;
        assert!(matches!(
            plan.evaluate(&json!({}), None, &mut Budget::default()),
            Err(Diagnostic {
                code: "FUNCTION_FAILED",
                ..
            })
        ));
    }
    Ok(())
}

#[test]
fn date_clock_and_budget_are_owned_by_the_caller() -> Result<(), &'static str> {
    let run = |s: &str, today: Option<&str>, b: &mut Budget| {
        let checked = compile(s, &schema()).map_err(|_| "compile")?;
        checked
            .evaluate(&json!({}), today, b)
            .map_err(|e| e.code)?
            .to_plain()
    };
    let mut budget = Budget::default();
    assert_eq!(run("today()", None, &mut budget), Err("INVALID_ARGUMENT"));
    assert_eq!(
        run("1", Some("2026-02-29"), &mut budget),
        Err("INVALID_ARGUMENT")
    );
    assert_eq!(
        run("if(false, today(), date(2024,2,29))", None, &mut budget)?,
        json!("2024-02-29")
    );
    assert_eq!(
        run("today()", Some("2026-01-02"), &mut budget)?,
        json!("2026-01-02")
    );
    assert_eq!(
        run("date(2026,1,257)", None, &mut budget),
        Err("INVALID_DATE")
    );
    assert_eq!(
        run(&format!("{}1", "1+".repeat(999)), None, &mut budget)?,
        json!("1000")
    );
    let mut budget = Budget::new(1);
    assert_eq!(
        run("true or false", None, &mut budget),
        Err("STEP_BUDGET_EXCEEDED")
    );
    assert_eq!(run("1", None, &mut budget), Err("STEP_BUDGET_EXCEEDED"));
    assert!(
        compile("true or 1/0 = 0", &schema())
            .map_err(|_| "compile")?
            .condition(&json!({}), None, &mut Budget::new(2))
            .map_err(|_| "lazy")?
    );
    Ok(())
}

#[test]
fn stored_values_and_paths() -> Result<(), &'static str> {
    let schema = Type::from_schema(&json!({"kind":"record","fields":{
        "when":{"kind":"datetime"},"quantity":{"kind":"number"},
        "customer":{"kind":"record","fields":{"name":{"kind":"text"}}},
        "tags":{"kind":"list","element":{"kind":"text"}}
    }}))
    .ok_or("schema")?;
    let run = |s: &str, record: Value| {
        let checked = compile(s, &schema).map_err(|_| "compile")?;
        checked
            .evaluate(&record, None, &mut Budget::default())
            .map_err(|e| e.code)?
            .to_plain()
    };
    assert_eq!(
        run("when", json!({"when":"0001-01-01T00:00Z"}))?,
        json!("0001-01-01T00:00:00.000Z")
    );
    assert_eq!(
        run("when", json!({"when":"2024-02-29T22:30:45.1-02:00"}))?,
        json!("2024-03-01T00:30:45.100Z")
    );
    assert_eq!(
        run("when", json!({"when":"2026-01-01T09:00"})),
        Err("INVALID_FIELD_VALUE")
    );
    assert_eq!(
        run("when", json!({"when":"2026-01-01T09:00+24:00"})),
        Err("INVALID_FIELD_VALUE")
    );
    assert_eq!(
        run("when", json!({"when":"💡💡💡"})),
        Err("INVALID_FIELD_VALUE")
    );
    assert_eq!(
        run(
            "quantity",
            json!({"quantity": "  +000000000000000000000000000000001.0000000000000000000000000 "})
        )?,
        json!("1")
    );
    assert_eq!(
        run("quantity", json!({"quantity":"1e-8"})),
        Err("INVALID_FIELD_VALUE")
    );
    assert_eq!(run("customer.name", json!({"customer":null}))?, Value::Null);
    assert_eq!(
        run("customer.name", json!({"customer":false})),
        Err("INVALID_FIELD_VALUE")
    );
    assert_eq!(
        run("tags", json!({"tags":["x".repeat(65_537)]})),
        Err("TEXT_TOO_LONG")
    );
    Ok(())
}

struct Unavailable;
impl PatternHost for Unavailable {
    fn matches(&self, _: &str, _: &str) -> Option<bool> {
        None
    }
}
#[test]
fn conditions_preserve_slots_and_traces() {
    let rows = json!([
        {"attribute":"at","operator":"EQ","valueType":"DATE","value":"2026-01-15T10:00:00+01:00"},
        {"attribute":"at","operator":"EQ","value":"2026-01-15T09:00:00"},
        {"attribute":"missing","operator":"EQ","value":1,"isActive":false},
        {"attribute":"v","operator":"MATCHES","value":"(x+)+","isNegated":true,"isActive":false}
    ]);
    let record = json!({"at":"2026-01-15T09:00:00","v":"x"});
    let input = rows.as_array().map(Vec::as_slice).unwrap_or_default();
    let result = evaluate_conditions(input, &record, false, &Unavailable);
    assert!(result.matched);
    assert_eq!(result.matched_rules, ["at", "at"]);
    let trace = evaluate_conditions(input, &record, true, &Unavailable);
    assert!(!trace.matched);
    assert_eq!(trace.unresolved_attributes, ["missing"]);
    assert_eq!(trace.coercion_failures, ["v"]);
}
