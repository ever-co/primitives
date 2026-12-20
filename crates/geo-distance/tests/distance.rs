// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use ever_geo_distance::{GeoError, Point};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Distance {
    id: String,
    a: [f64; 2],
    b: [f64; 2],
    mm: u64,
}

#[test]
fn distances_and_boundaries() -> Result<(), Box<dyn std::error::Error>> {
    let rows: Vec<Distance> = serde_json::from_str(include_str!(
        "../../../spec/geo-distance/vectors/distances.json"
    ))?;
    assert_eq!(rows.len(), 34);
    for Distance { id, a, b, mm } in rows {
        let x = Point::new(a[0], a[1])?;
        let y = Point::new(b[0], b[1])?;
        assert_eq!(x.distance_millimeters(y), mm, "{id}");
        assert_eq!(y.distance_millimeters(x), mm, "{id}");
        assert!(x.within_radius(y, mm)?, "{id}");
        if mm > 0 {
            assert!(!x.within_radius(y, mm - 1)?, "{id}");
        }
        assert_eq!(x.within_radius(y, 50_000_000)?, mm <= 50_000_000, "{id}");
    }
    Ok(())
}

#[test]
fn parse_geojson() -> Result<(), serde_json::Error> {
    let inputs: Vec<Value> = serde_json::from_str(include_str!(
        "../../../spec/geo-distance/vectors/points.json"
    ))?;
    assert_eq!(inputs.len(), 31);
    for row in inputs {
        let decoded = serde_json::from_value::<Point>(row["input"].clone());
        assert_eq!(decoded.is_ok(), row["valid"] == true, "{}", row["id"]);
        if let Ok(p) = decoded {
            assert_eq!(Some(p.longitude()), row["input"]["coordinates"][0].as_f64());
            assert_eq!(Some(p.latitude()), row["input"]["coordinates"][1].as_f64());
            let serialized = serde_json::to_value(p)?;
            assert_eq!(serialized["type"], "Point");
            assert_eq!(serialized.as_object().map(|o| o.len()), Some(2));
            assert_eq!(serde_json::from_value::<Point>(serialized)?, p);
        }
    }
    Ok(())
}

#[test]
fn invalid_inputs() -> Result<(), GeoError> {
    for n in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        assert_eq!(Point::new(n, 0.0), Err(GeoError::InvalidPoint));
        assert_eq!(Point::new(0.0, n), Err(GeoError::InvalidPoint));
    }
    let p = Point::new(0.0, 0.0)?;
    assert_eq!(p.within_radius(p, 1 << 53), Err(GeoError::InvalidRadius));
    assert!(p.within_radius(p, (1 << 53) - 1)?);
    Ok(())
}
