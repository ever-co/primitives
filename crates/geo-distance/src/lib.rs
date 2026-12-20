// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#![doc = include_str!("../README.md")]
use serde::de::{Error, MapAccess, Visitor, value::MapAccessDeserializer};
use serde::ser::SerializeStruct;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::f64::consts::PI;
use std::fmt;

/// A validated two-dimensional GeoJSON point. Coordinates are degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    longitude: f64,
    latitude: f64,
}

impl Serialize for Point {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut point = serializer.serialize_struct("Point", 2)?;
        point.serialize_field("type", "Point")?;
        point.serialize_field("coordinates", &[self.longitude, self.latitude])?;
        point.end()
    }
}

// Derived struct decoders can accept positional arrays. Only a map is a GeoJSON geometry.
struct PointVisitor;
impl<'de> Visitor<'de> for PointVisitor {
    type Value = Point;
    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a two-dimensional GeoJSON Point object")
    }
    fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<Point, M::Error> {
        #[derive(Deserialize)]
        struct Geometry {
            #[serde(rename = "type")]
            kind: String,
            coordinates: [f64; 2],
        }
        let geometry = Geometry::deserialize(MapAccessDeserializer::new(map))?;
        if geometry.kind != "Point" {
            return Err(M::Error::custom("Expected a GeoJSON Point"));
        }
        let [lon, lat] = geometry.coordinates;
        Point::new(lon, lat).map_err(M::Error::custom)
    }
}
impl<'de> Deserialize<'de> for Point {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(PointVisitor)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeoError {
    InvalidPoint,
    InvalidRadius,
}

impl fmt::Display for GeoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidPoint => "Invalid geographic point",
            Self::InvalidRadius => "Radius must fit a nonnegative safe integer in millimetres",
        })
    }
}
impl std::error::Error for GeoError {}

const DIAMETER_MM: f64 = 12_742_000_000.0;

// Keep binary64 evaluation order aligned with the portable specification.
// Platform trigonometric functions disagree at some rounding boundaries.
fn sin_half(degrees: f64) -> f64 {
    let x = degrees * (PI / 360.0);
    let square = x * x;
    // Sine through degree 23 on [0, pi/2].
    let mut p = 1.0;
    for n in (3..=23).rev().step_by(2) {
        p = 1.0 - (square * p) / f64::from(n * (n - 1));
    }
    x * p
}

fn squared_sin(degrees: f64) -> f64 {
    let s = sin_half(degrees);
    s * s
}

fn atan_unit(ratio: f64) -> f64 {
    // Two half-angle reductions keep the series argument at most tan(pi/16).
    let half = ratio / (1.0 + (1.0 + ratio * ratio).sqrt());
    let x = half / (1.0 + (1.0 + half * half).sqrt());
    let square = x * x;
    let mut p = 0.0;
    for n in (3..=23).rev().step_by(2) {
        p = 1.0 / f64::from(n) - square * p;
    }
    4.0 * x * (1.0 - square * p)
}

impl Point {
    /// Longitudes span [-180, 180] and latitudes span [-90, 90].
    pub fn new(longitude: f64, latitude: f64) -> Result<Self, GeoError> {
        if !(-180.0..=180.0).contains(&longitude) || !(-90.0..=90.0).contains(&latitude) {
            return Err(GeoError::InvalidPoint);
        }
        Ok(Self {
            longitude,
            latitude,
        })
    }

    pub fn longitude(self) -> f64 {
        self.longitude
    }
    pub fn latitude(self) -> f64 {
        self.latitude
    }

    /// Shortest spherical arc, rounded to the nearest millimetre.
    pub fn distance_millimeters(self, to: Self) -> u64 {
        let delta = (self.longitude - to.longitude).abs();
        let span = if delta <= 180.0 {
            delta
        } else {
            (180.0 - self.longitude.abs()) + (180.0 - to.longitude.abs())
        };
        let weight =
            sin_half(180.0 - 2.0 * self.latitude.abs()) * sin_half(180.0 - 2.0 * to.latitude.abs());
        // Compute both squared half-chords independently to preserve short arcs at both ends.
        let near = squared_sin((self.latitude - to.latitude).abs()) + weight * squared_sin(span);
        let far =
            squared_sin((self.latitude + to.latitude).abs()) + weight * squared_sin(180.0 - span);
        let half_angle = if near <= far {
            atan_unit((near / far).sqrt())
        } else {
            PI / 2.0 - atan_unit((far / near).sqrt())
        };
        (DIAMETER_MM * half_angle).round() as u64
    }

    /// Include the boundary, using the same integer distance exposed to callers.
    pub fn within_radius(self, to: Self, radius_millimeters: u64) -> Result<bool, GeoError> {
        if radius_millimeters > (1_u64 << 53) - 1 {
            return Err(GeoError::InvalidRadius);
        }
        Ok(self.distance_millimeters(to) <= radius_millimeters)
    }
}
