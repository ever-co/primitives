// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_migration_ownership::{
    Applied, Kind, Ledger, LedgerError, Migration, Product, ProductClaim,
};
use serde_json::{Value, json};

type Failure = Box<dyn std::error::Error>;

fn text(value: &Value) -> &str {
    value
        .as_str()
        .unwrap_or_else(|| panic!("expected string, got {value}"))
}

fn list(value: &Value) -> &[Value] {
    value
        .as_array()
        .unwrap_or_else(|| panic!("expected array, got {value}"))
}

fn number(value: &Value) -> i64 {
    value
        .as_i64()
        .unwrap_or_else(|| panic!("expected integer, got {value}"))
}

fn step(ledger: &mut Ledger, row: &Value, checksum: &str) -> Result<Value, LedgerError> {
    match text(&row[0]) {
        "register" => {
            let tables: Vec<&str> = list(&row[3]).iter().map(text).collect();
            let budget = match row.get(5) {
                None => Some(1),
                Some(Value::Null) => None,
                Some(n) => Some(i128::from(number(n))),
            };
            let migration = Migration::new(
                number(&row[1]),
                Product::new(text(&row[2]))?,
                &tables,
                Kind::CreateTable,
                row.get(6).map(text).unwrap_or(checksum),
                budget,
            )?;
            ledger.register(migration)?;
        }
        "map" => ledger.map_concept(text(&row[1]), &Product::new(text(&row[2]))?)?,
        "history" => {
            let mut records = vec![];
            for id in list(&row[1]) {
                let order = number(id);
                let mut product = ledger
                    .owner_of_migration(order)
                    .cloned()
                    .unwrap_or(Product::new("unknown")?);
                if row[3] == "owner" {
                    product = Product::new("unknown")?;
                }
                let checksum = if row[3] == "checksum" {
                    "b".repeat(64)
                } else {
                    checksum.to_owned()
                };
                records.push(Applied {
                    order,
                    product,
                    checksum,
                });
            }
            return Ok(json!(
                ledger
                    .missing(&records)?
                    .iter()
                    .map(Migration::order)
                    .collect::<Vec<_>>()
            ));
        }
        unknown => panic!("unexpected operation {unknown}"),
    }
    Ok(Value::Null)
}

#[test]
fn shared_ledger_examples() -> Result<(), Failure> {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../spec/migration-ownership/vectors/ledger.json"
    ))?;
    let mut claims = vec![];
    for claim in list(&fixture["claims"]) {
        let tables: Vec<&str> = list(&claim["tables"]).iter().map(text).collect();
        claims.push(ProductClaim::new(
            Product::new(text(&claim["product"]))?,
            &tables,
        )?);
    }
    let checksum = "a".repeat(64);
    let mut count = 0;
    for case in list(&fixture["cases"]) {
        let mut ledger = Ledger::new(&claims)?;
        for row in list(&case["steps"]) {
            let before = ledger.report();
            let expected = match text(&row[0]) {
                "register" => &row[4],
                "map" => &row[3],
                _ => &row[2],
            };
            let actual = step(&mut ledger, row, &checksum);
            if let Some(code) = expected.as_str() {
                let error = actual.err().ok_or("expected refusal")?;
                assert_eq!(error.code(), format!("MIGRATION_LEDGER_{code}"), "{row}");
                assert_eq!(before, ledger.report(), "{row}");
            } else {
                assert_eq!(&actual?, expected, "{row}");
            }
            count += 1;
        }
    }
    assert_eq!(count, 51);
    Ok(())
}
