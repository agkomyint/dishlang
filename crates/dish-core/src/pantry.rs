//! The pantry: known ingredients and what they contribute to taste.
//!
//! This is what makes dish data cheap. A dish says "soy sauce, 30 g"; the pantry
//! already knows that soy sauce is salty and umami-rich, so no dish has to
//! declare its own taste numbers.
//!
//! Values are **per 100 g** and are approximations from nutrition data, not
//! measurements of a specific product. They exist to compare dishes against each
//! other, not to make absolute claims.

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
    /// Umami potency, 0–10 per 100 g (glutamate + nucleotides + Maillard precursors).
    pub umami: f64,
    /// Fat, g per 100 g.
    pub fat_g: f64,
}

const fn i(
    name: &'static str,
    class: Type,
    tags: &'static [&'static str],
    salt_g: f64,
    acid_g: f64,
    sugar_g: f64,
    umami: f64,
    fat_g: f64,
) -> Item {
    Item {
        name,
        class,
        tags,
        salt_g,
        acid_g,
        sugar_g,
        umami,
        fat_g,
    }
}

pub const PANTRY: &[Item] = &[
    // ---- seasoning & condiments ----
    i("salt", Type::Seasoning, &["salt"], 100.0, 0.0, 0.0, 0.0, 0.0),
    i("soy_sauce", Type::Liquid, &["salt", "umami"], 15.0, 1.0, 3.0, 9.0, 0.0),
    i("fish_sauce", Type::Liquid, &["salt", "umami"], 25.0, 2.0, 5.0, 9.5, 0.0),
    i("miso", Type::Seasoning, &["salt", "umami"], 12.0, 0.5, 6.0, 8.0, 5.0),
    i("vinegar", Type::Acid, &["acidic"], 0.0, 6.0, 1.0, 0.0, 0.0),
    i("lemon", Type::Acid, &["acidic"], 0.0, 5.0, 2.0, 0.0, 0.0),
    i("lime", Type::Acid, &["acidic"], 0.0, 6.0, 1.0, 0.0, 0.0),
    i("tamarind", Type::Acid, &["acidic", "sweet"], 0.0, 4.0, 38.0, 0.2, 0.5),
    // ---- aromatics ----
    i("onion", Type::Vegetable, &[], 0.0, 0.0, 5.0, 2.0, 0.1),
    i("garlic", Type::Vegetable, &[], 0.0, 0.0, 1.0, 4.0, 0.1),
    i("ginger", Type::Vegetable, &["pungent"], 0.0, 0.0, 2.0, 2.0, 0.1),
    i("chili", Type::Vegetable, &["pungent"], 0.0, 0.0, 3.0, 1.0, 0.2),
    i("black_pepper", Type::Seasoning, &["pungent"], 0.0, 0.0, 0.0, 1.0, 3.0),
    // ---- spices ----
    i("cumin", Type::Seasoning, &[], 0.0, 0.0, 0.0, 2.0, 15.0),
    i("coriander", Type::Seasoning, &[], 0.0, 0.0, 0.0, 1.0, 10.0),
    i("turmeric", Type::Seasoning, &["bitter"], 0.0, 0.0, 0.0, 1.0, 5.0),
    i("paprika", Type::Seasoning, &[], 0.0, 0.0, 3.0, 2.0, 10.0),
    i("cinnamon", Type::Seasoning, &["sweet"], 0.0, 0.0, 2.0, 0.0, 2.0),
    i("cardamom", Type::Seasoning, &[], 0.0, 0.0, 0.0, 0.0, 7.0),
    i("saffron", Type::Seasoning, &["bitter"], 0.0, 0.0, 0.0, 1.0, 5.0),
    // ---- spice blends: a combination is itself an ingredient ----
    i("garam_masala", Type::Seasoning, &[], 0.0, 0.0, 2.0, 3.0, 12.0),
    i("curry_powder", Type::Seasoning, &[], 0.1, 0.0, 3.0, 3.0, 10.0),
    i("five_spice", Type::Seasoning, &[], 0.0, 0.0, 2.0, 2.0, 5.0),
    i("zaatar", Type::Seasoning, &["allergen:sesame"], 2.0, 0.5, 1.0, 3.0, 20.0),
    i("ras_el_hanout", Type::Seasoning, &[], 0.0, 0.0, 3.0, 3.0, 8.0),
    i("harissa", Type::Seasoning, &["pungent"], 4.0, 2.0, 3.0, 3.0, 10.0),
    i("chili_powder", Type::Seasoning, &["pungent"], 0.0, 0.0, 4.0, 3.0, 10.0),
    i("baharat", Type::Seasoning, &[], 0.0, 0.0, 2.0, 3.0, 9.0),
    i("herbes_de_provence", Type::Seasoning, &[], 0.0, 0.0, 1.0, 2.0, 4.0),
    i("shichimi", Type::Seasoning, &["pungent"], 0.0, 0.0, 1.0, 2.0, 5.0),
    i("sesame", Type::Seasoning, &["allergen:sesame"], 0.0, 0.0, 0.0, 3.0, 50.0),
    // ---- fats ----
    i("butter", Type::Fat, &["fat"], 0.6, 0.0, 0.1, 2.0, 81.0),
    i("olive_oil", Type::Fat, &["fat"], 0.0, 0.0, 0.0, 0.0, 100.0),
    i("ghee", Type::Fat, &["fat"], 0.5, 0.0, 0.0, 2.0, 100.0),
    i("coconut_milk", Type::Liquid, &["fat"], 0.0, 0.0, 3.0, 1.0, 20.0),
    i("pork_lard", Type::Fat, &["fat"], 0.0, 0.0, 0.0, 0.0, 100.0),
    // ---- dairy & egg ----
    i("milk", Type::Liquid, &["milk_protein"], 0.04, 0.0, 5.0, 0.5, 3.5),
    i("cream", Type::Dairy, &["milk_protein", "fat"], 0.03, 0.0, 3.0, 0.5, 35.0),
    i("yogurt", Type::Dairy, &["milk_protein", "acidic"], 0.05, 1.0, 4.0, 1.0, 3.0),
    i("cheese", Type::Dairy, &["fat", "umami"], 1.5, 0.5, 0.5, 8.0, 30.0),
    i("egg", Type::Egg, &[], 0.14, 0.0, 0.4, 2.0, 10.0),
    // ---- protein ----
    i("chicken", Type::Poultry, &[], 0.08, 0.0, 0.0, 5.0, 5.0),
    i("beef", Type::Meat, &[], 0.07, 0.0, 0.0, 6.0, 12.0),
    i("pork", Type::Meat, &[], 0.06, 0.0, 0.0, 5.0, 20.0),
    i("lamb", Type::Meat, &[], 0.07, 0.0, 0.0, 6.0, 15.0),
    i("fish", Type::Seafood, &[], 0.1, 0.0, 0.0, 5.0, 5.0),
    i("shrimp", Type::Seafood, &[], 0.3, 0.0, 0.0, 7.0, 1.0),
    // ---- starches ----
    i("rice", Type::Grain, &[], 0.0, 0.0, 0.0, 0.0, 0.5),
    i("barley", Type::Grain, &["gluten"], 0.0, 0.0, 2.0, 2.0, 2.0),
    i("hops", Type::Hop, &["bitter"], 0.0, 0.0, 0.0, 0.0, 2.0),
    i("yeast", Type::Yeast, &["live_yeast"], 0.0, 0.0, 0.0, 2.0, 5.0),
    i("flour", Type::Grain, &["gluten"], 0.0, 0.0, 0.0, 0.0, 1.0),
    i("corn", Type::Grain, &[], 0.0, 0.0, 3.0, 0.0, 1.0),
    i("potato", Type::Vegetable, &[], 0.0, 0.0, 1.0, 0.0, 0.1),
    i("chickpea", Type::Grain, &[], 0.0, 0.0, 3.0, 2.0, 2.5),
    i("lentil", Type::Grain, &[], 0.0, 0.0, 2.0, 3.0, 0.4),
    i("bean", Type::Grain, &[], 0.0, 0.0, 2.0, 3.0, 0.5),
    i("noodle", Type::Grain, &["gluten"], 0.5, 0.0, 1.0, 0.5, 1.0),
    // ---- sweeteners ----
    i("sugar", Type::Sweetener, &[], 0.0, 0.0, 100.0, 0.0, 0.0),
    i("honey", Type::Sweetener, &[], 0.0, 0.0, 82.0, 0.0, 0.0),
    i("chocolate", Type::Sweetener, &["fat"], 0.0, 0.0, 50.0, 2.0, 30.0),
    // ---- vegetables & fruit ----
    i("tomato", Type::Fruit, &["acidic", "umami"], 0.0, 0.5, 3.0, 5.0, 0.2),
    i("tomato_paste", Type::Fruit, &["acidic", "umami"], 0.1, 1.0, 8.0, 9.0, 0.5),
    i("bell_pepper", Type::Vegetable, &[], 0.0, 0.0, 4.0, 2.0, 0.3),
    i("eggplant", Type::Vegetable, &[], 0.0, 0.0, 3.0, 1.0, 0.2),
    i("cabbage", Type::Vegetable, &[], 0.0, 0.0, 3.0, 1.0, 0.1),
    i("carrot", Type::Vegetable, &[], 0.0, 0.0, 5.0, 1.0, 0.2),
    i("spinach", Type::Vegetable, &["bitter"], 0.0, 0.0, 0.5, 2.0, 0.4),
    i("mushroom", Type::Vegetable, &["umami"], 0.0, 0.0, 2.0, 9.0, 0.3),
    i("basil", Type::Vegetable, &[], 0.0, 0.0, 0.0, 2.0, 0.5),
    i("cilantro", Type::Vegetable, &[], 0.0, 0.0, 0.0, 1.0, 0.5),
    i("mint", Type::Vegetable, &[], 0.0, 0.0, 0.0, 0.0, 1.0),
    i("avocado", Type::Fruit, &["fat"], 0.0, 0.0, 0.7, 1.0, 15.0),
    i("banana", Type::Fruit, &[], 0.0, 0.0, 12.0, 0.0, 0.3),
    i("mango", Type::Fruit, &["acidic", "sweet"], 0.0, 0.4, 14.0, 0.0, 0.4),
    i("apple", Type::Fruit, &["acidic"], 0.0, 0.5, 10.0, 0.0, 0.2),
    i("grape", Type::Fruit, &["acidic", "sweet"], 0.0, 0.8, 16.0, 0.0, 0.2),
    i("orange", Type::Fruit, &["acidic"], 0.0, 1.0, 9.0, 0.0, 0.1),
    i("date", Type::Fruit, &["sweet"], 0.0, 0.0, 63.0, 1.0, 0.4),
    i("plantain", Type::Fruit, &[], 0.0, 0.0, 15.0, 0.0, 0.4),
    // ---- nuts ----
    i("peanut", Type::Fat, &["allergen:peanut"], 0.0, 0.0, 4.0, 3.0, 49.0),
    i("walnut", Type::Fat, &["allergen:tree_nut"], 0.0, 0.0, 3.0, 2.0, 65.0),
    i("almond", Type::Fat, &["allergen:tree_nut"], 0.0, 0.0, 4.0, 2.0, 50.0),
    // ---- liquids ----
    i("stock", Type::Liquid, &["umami"], 0.5, 0.0, 0.0, 9.0, 0.5),
    i("wine", Type::Liquid, &["acidic"], 0.0, 0.7, 1.0, 2.0, 0.0),
    i("coffee", Type::Liquid, &["bitter"], 0.0, 2.0, 0.0, 2.0, 0.0),
    i("water", Type::Liquid, &[], 0.0, 0.0, 0.0, 0.0, 0.0),
];

/// Look up an ingredient by name. Underscores and spaces are equivalent, and
/// matching is case-insensitive.
pub fn lookup(name: &str) -> Option<&'static Item> {
    let key: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c == ' ' { '_' } else { c })
        .collect();
    PANTRY.iter().find(|item| item.name == key)
}

/// Volatile-aroma potency, 0–10 per 100 g.
///
/// Aroma is a different axis from umami and from browning: herbs and spices are
/// intensely aromatic while contributing almost nothing else. Only aromatics are
/// listed; everything else returns 0.
pub fn aroma(name: &str) -> f64 {
    let key: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c == ' ' { '_' } else { c })
        .collect();
    match key.as_str() {
        "basil" => 9.0,
        "mint" => 8.0,
        "cilantro" => 7.5,
        "dill" => 8.0,
        "parsley" => 6.0,
        "garlic" => 7.0,
        "onion" => 5.0,
        "ginger" => 6.0,
        "chili" => 4.0,
        "black_pepper" => 6.0,
        "cumin" => 5.0,
        "coriander" => 5.0,
        "cardamom" => 6.0,
        "cinnamon" => 5.0,
        "saffron" => 7.0,
        "paprika" => 4.0,
        "turmeric" => 3.0,
        "tomato_paste" => 6.0,
        "cheese" => 4.0,
        "miso" => 5.0,
        "coffee" => 6.0,
        "wine" => 4.0,
        "sesame" => 4.0,
        "garam_masala" => 9.0,
        "curry_powder" => 8.0,
        "five_spice" => 8.0,
        "zaatar" => 8.5,
        "ras_el_hanout" => 9.0,
        "harissa" => 7.0,
        "chili_powder" => 6.5,
        "baharat" => 8.0,
        "herbes_de_provence" => 9.0,
        "shichimi" => 7.0,
        _ => 0.0,
    }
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
    fn lookup_handles_spaces_and_case() {
        assert!(lookup("soy sauce").is_some());
        assert!(lookup("Soy_Sauce").is_some());
        assert!(lookup("not_a_real_ingredient").is_none());
    }

    #[test]
    fn salt_is_salt() {
        let s = lookup("salt").unwrap();
        assert_eq!(s.salt_g, 100.0);
    }
}
