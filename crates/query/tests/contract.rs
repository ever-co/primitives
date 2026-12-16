// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_query::{
    DynamicField, DynamicFields, FieldSelection, Kind, Resolver, Schema, Scope, apply_projection,
    format_sort_keys, page_number_from_offset, parse_legacy_order, parse_query,
    validate_query_string_length,
};
use serde_json::{Value, json};
type Result = std::result::Result<(), Box<dyn std::error::Error>>;

const EXAMPLES: &str = include_str!("../../../spec/query/vectors/queries.json");
const STRICT: &str = include_str!("../../../spec/query/vectors/validation.json");
const MORE: &str = include_str!("../../../spec/query/vectors/extended.json");

fn schema() -> std::result::Result<Schema, serde_json::Error> {
    let v: Value = serde_json::from_str(EXAMPLES)?;
    serde_json::from_value(v["schema"].clone())
}

#[test]
fn shared_queries() -> Result {
    let schema = schema()?;
    let data: Value = serde_json::from_str(EXAMPLES)?;
    let strict: Vec<Value> = serde_json::from_str(STRICT)?;
    let more: Vec<Value> = serde_json::from_str(MORE)?;
    let cases = data["cases"].as_array().ok_or("cases")?;
    assert_eq!(cases.len() + strict.len(), 119);
    assert_eq!(more.len(), 926);
    for case in cases.iter().chain(&strict).chain(&more) {
        let params = &case["params"];
        match parse_query(params, Scope::new(&schema)) {
            Ok(q) => {
                assert_eq!(serde_json::to_value(&q)?, case["expected"], "{params}");
                assert_eq!(json!(q.skip()), case["skip"], "{params}");
            }
            Err(error) => assert_eq!(json!(error.code), case["error"], "{params}"),
        }
    }
    Ok(())
}

#[test]
fn request_scoped_resolvers() -> Result {
    struct Custom(bool);
    impl Resolver for Custom {
        fn resolve(&self, resource: &str, key: &str) -> Option<DynamicField> {
            assert_eq!(resource, "sample");
            assert_eq!(key, "rank");
            Some(DynamicField {
                kind: Kind::Number,
                filterable: self.0,
                sortable: !self.0,
            })
        }
    }
    let schema = schema()?;
    let mut left = DynamicFields::default();
    let mut right = DynamicFields::default();
    left.register("cf", &Custom(true))?;
    right.register("cf", &Custom(false))?;
    assert!(left.register("cf", &Custom(false)).is_err());
    assert!(left.register("CF", &Custom(false)).is_err());
    let a = Scope {
        schema: &schema,
        fields: Some(&left),
    };
    let b = Scope {
        schema: &schema,
        fields: Some(&right),
    };
    let request = json!({"filter":{"cf.rank":"3"}});
    let sort = json!({"sort":"-cf.rank"});
    let condition = serde_json::to_value(parse_query(&request, a)?)?;
    assert_eq!(condition["filter"]["value"], 3);
    assert_eq!(
        condition["filter"]["dynamic"],
        json!({"prefix":"cf","key":"rank","resource":"sample"})
    );
    assert!(parse_query(&request, b).is_err());
    assert!(parse_query(&sort, a).is_err());
    assert!(parse_query(&json!({"sort":"cf.9bad"}), a).is_err());
    assert_eq!(format_sort_keys(&parse_query(&sort, b)?.sort), "-cf.rank");
    assert!(left.remove("cf").is_some());
    assert!(left.get("cf").is_none());
    assert!(right.get("cf").is_some());
    Ok(())
}

#[test]
fn selection_and_limits() -> Result {
    let fields = FieldSelection {
        paths: ["lines.sku", "customer.name", "customer", "__proto__.data"]
            .map(str::to_owned)
            .to_vec(),
    };
    let row = json!({"lines":[{"sku":"A","cost":1},null,{"sku":"B"}],"customer":{"name":"A","id":"a"},"__proto__":{"data":true}});
    let rows = apply_projection(std::slice::from_ref(&row), Some(&fields))?;
    assert_eq!(
        rows,
        vec![json!({"lines":[{"sku":"A"},null,{"sku":"B"}],"customer":{"name":"A","id":"a"}})]
    );
    assert_eq!(row["lines"][0]["cost"], 1);
    assert_eq!(page_number_from_offset(&json!(100), 10)?, 11);
    assert!(page_number_from_offset(&json!("12abc"), 10).is_err());
    assert!(page_number_from_offset(&json!(10000), 10).is_err());
    validate_query_string_length(&"é".repeat(4096))?;
    assert!(validate_query_string_length(&"é".repeat(4097)).is_err());
    let keys = parse_legacy_order(
        &json!({"createdAt":"DESC","name":"ASC","unknown":"ASC"}),
        &schema()?,
    )?;
    assert_eq!(format_sort_keys(&keys), "-createdAt,name");
    Ok(())
}
