//! Physical units.
//!
//! Every number in a recipe carries a dimension, so the checker can reject
//! `250 g + 20 °C` before a single joule is spent. Base units are
//! g, ml, °C, W and s.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dim {
    Mass,
    Volume,
    Temperature,
    Power,
    Time,
    Dimensionless,
}

impl Dim {
    pub fn name(self) -> &'static str {
        match self {
            Dim::Mass => "mass",
            Dim::Volume => "volume",
            Dim::Temperature => "temperature",
            Dim::Power => "power",
            Dim::Time => "time",
            Dim::Dimensionless => "number",
        }
    }
}

/// Resolve a unit name to its dimension and its factor to the base unit.
pub fn unit(name: &str) -> Option<(Dim, f64)> {
    let u = match name {
        "g" => (Dim::Mass, 1.0),
        "kg" => (Dim::Mass, 1000.0),
        "ml" => (Dim::Volume, 1.0),
        "l" | "L" => (Dim::Volume, 1000.0),
        "°C" | "degC" | "c" => (Dim::Temperature, 1.0),
        "W" | "w" => (Dim::Power, 1.0),
        "kW" | "kw" => (Dim::Power, 1000.0),
        "s" => (Dim::Time, 1.0),
        "min" => (Dim::Time, 60.0),
        "h" => (Dim::Time, 3600.0),
        "d" | "day" | "days" => (Dim::Time, 86400.0),
        _ => return None,
    };
    Some(u)
}
