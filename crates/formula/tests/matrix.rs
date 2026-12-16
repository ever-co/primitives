// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_formula::*;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[derive(Deserialize)]
struct Matrix {
    operands: Vec<String>,
    single: Vec<String>,
    operators: Vec<String>,
    pair: Vec<String>,
    total: usize,
    sha256: String,
}
impl Matrix {
    fn sources(&self) -> Vec<String> {
        let mut sources = Vec::new();
        for a in &self.operands {
            for name in &self.single {
                sources.push(format!("{name}({a})"));
            }
            for b in &self.operands {
                for op in &self.operators {
                    sources.push(format!("{a} {op} {b}"));
                }
                for name in &self.pair {
                    sources.push(format!("{name}({a}, {b})"));
                }
                sources.push(format!("if(done, {a}, {b})"));
                sources.push(format!("if(unknown, {a}, {b})"));
            }
        }
        sources
    }
}
fn diagnostic(d: Diagnostic) -> Value {
    let mut tuple = vec![
        json!(d.code),
        json!(d.position.start),
        json!(d.position.end),
    ];
    if let Some(path) = d.path {
        tuple.push(json!(path));
    }
    Value::Array(tuple)
}

fn outcome(source: &str, schema: &Type, input: &Value) -> Result<Value, &'static str> {
    let checked = match compile(source, schema) {
        Ok(checked) => checked,
        Err(errors) => {
            return Ok(json!({"compile":errors.into_iter().map(diagnostic).collect::<Vec<_>>()}));
        }
    };
    let mut result = json!({"kind":checked.result_type().kind(),"references":checked.references()});
    match checked.evaluate(
        &input["values"],
        input["today"].as_str(),
        &mut Budget::default(),
    ) {
        Ok(value) => result["value"] = value.to_plain()?,
        Err(error) => result["evaluate"] = json!([diagnostic(error)]),
    }
    Ok(result)
}
#[test]
fn operator_matrix() -> Result<(), Box<dyn std::error::Error>> {
    let matrix: Matrix =
        serde_json::from_str(include_str!("../../../spec/formula/vectors/matrix.json"))?;
    let input: Value =
        serde_json::from_str(include_str!("../../../spec/formula/vectors/examples.json"))?;
    let schema = Type::from_schema(&input["schema"]).ok_or("schema")?;
    let sources = matrix.sources();
    assert_eq!(sources.len(), matrix.total);
    let mut results = sources
        .iter()
        .map(|s| outcome(s, &schema, &input))
        .collect::<Result<Vec<_>, _>>()?;
    for value in &mut results {
        value.sort_all_objects();
    }
    let hash = Sha256::digest(serde_json::to_vec(&results)?);
    let hex: String = hash.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, matrix.sha256);
    Ok(())
}
