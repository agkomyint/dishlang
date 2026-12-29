//! The pantry: known ingredients and what they contribute to taste.
//!
//! The data lives in `data/pantry.toml`, not in this file — see ADR 005. A copy is
//! embedded in the binary so `dish` works with no setup; a project file can
//! override it at startup.
//!
//! Values are per 100 g and are approximations from nutrition data, not
//! measurements of a specific product.

use std::sync::OnceLock;

use crate::ast::Type;

pub struct Item {
    pub name: &'static str,
    pub class: Type,
    pub tags: &'static [&'static str],
    /// Salt, g per 100 g.
    pub salt_g: f64,
    /// Acid, g per 100 g (as citric-acid equivalent).
    pub acid_g: f64,
    /// Sugar, g per 100 g.
    pub sugar_g: f64,
    /// Umami potency, 0–10 per 100 g.
    pub umami: f64,
    /// Fat, g per 100 g.
    pub fat_g: f64,
    /// Volatile-aroma potency, 0–10 per 100 g.
    pub aroma: f64,
}

/// The default pantry, embedded at build time.
const EMBEDDED: &str = include_str!("../../../data/pantry.toml");

static PANTRY: OnceLock<Vec<Item>> = OnceLock::new();

fn store() -> &'static [Item] {
    PANTRY.get_or_init(|| {
        crate::toml::parse_pantry(EMBEDDED)
            .unwrap_or_else(|e| panic!("embedded pantry is invalid: {e}"))
    })
}

/// Replace the embedded pantry with a project file. Must be called before any
/// lookup; it fails if the pantry is already in use.
pub fn load(path: &str) -> Result<(), String> {
    let src = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let items = crate::toml::parse_pantry(&src).map_err(|e| format!("{path}: {e}"))?;
    PANTRY.set(items).map_err(|_| {
        "pantry already loaded — call `load` before anything reads it".to_string()
    })
}

/// Every ingredient the pantry knows.
pub fn all() -> &'static [Item] {
    store()
}

/// Look up an ingredient by name. Underscores and spaces are equivalent, and
/// matching is case-insensitive.
pub fn lookup(name: &str) -> Option<&'static Item> {
    let key: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c == ' ' { '_' } else { c })
        .collect();
    store().iter().find(|item| item.name == key)
}

/// Volatile-aroma potency for an ingredient, 0 if unknown.
pub fn aroma(name: &str) -> f64 {
    lookup(name).map(|i| i.aroma).unwrap_or(0.0)
}

/// Fallback markers for an ingredient the pantry does not know, from its class.
/// Returns `(salt_g, acid_g, sugar_g, umami, fat_g)` per 100 g.
pub fn class_defaults(class: Type) -> (f64, f64, f64, f64, f64) {
    match class {
        Type::Meat => (0.07, 0.0, 0.0, 6.0, 12.0),
        Type::Poultry => (0.08, 0.0, 0.0, 5.0, 5.0),
        Type::GroundMeat => (0.07, 0.0, 0.0, 6.0, 15.0),
        Type::Seafood => (0.10, 0.0, 0.0, 5.0, 5.0),
        Type::Egg => (0.14, 0.0, 0.4, 2.0, 10.0),
        Type::Dairy => (0.10, 0.3, 2.0, 3.0, 15.0),
        Type::Grain => (0.0, 0.0, 1.0, 1.0, 1.0),
        Type::Vegetable => (0.0, 0.0, 3.0, 1.0, 0.2),
        Type::Fruit => (0.0, 0.5, 10.0, 0.0, 0.3),
        Type::Liquid => (0.0, 0.0, 0.0, 1.0, 0.5),
        Type::Fat => (0.0, 0.0, 0.0, 0.0, 100.0),
        Type::Acid => (0.0, 6.0, 1.0, 0.0, 0.0),
        Type::Sweetener => (0.0, 0.0, 100.0, 0.0, 0.0),
        Type::Food => (0.05, 0.0, 0.0, 3.0, 5.0),
        _ => (0.0, 0.0, 0.0, 0.0, 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_pantry_parses() {
        assert!(all().len() > 50, "expected a populated pantry");
    }

    #[test]
    fn lookup_handles_spaces_and_case() {
        assert!(lookup("soy sauce").is_some());
        assert!(lookup("Soy_Sauce").is_some());
        assert!(lookup("not_a_real_ingredient").is_none());
    }

    #[test]
    fn salt_is_salt_and_butter_is_fat() {
        assert_eq!(lookup("salt").unwrap().salt_g, 100.0);
        assert_eq!(lookup("butter").unwrap().fat_g, 81.0);
    }

    #[test]
    fn aromatics_have_aroma() {
        assert!(aroma("basil") > 5.0);
        assert_eq!(aroma("water"), 0.0);
    }
}
