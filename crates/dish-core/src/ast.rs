//! The abstract syntax tree a recipe parses into.

use crate::unit::Dim;

/// A literal value written in a recipe.
#[derive(Clone, Debug)]
pub enum Value {
    /// A number with a unit, e.g. `250 g` or `1.2 kW`.
    /// `base` is already converted to the base unit.
    Quantity {
        value: f64,
        unit: String,
        dim: Dim,
        base: f64,
    },
    /// A quoted string.
    Text(String),
    /// A bare name referring to an ingredient, e.g. `steak`.
    Ref(String),
}

impl Value {
    pub fn dim(&self) -> Option<Dim> {
        match self {
            Value::Quantity { dim, .. } => Some(*dim),
            _ => None,
        }
    }
}

/// A minimum safe internal temperature, from USDA FSIS.
///
/// This is the one place where the type system earns its keep on *safety*
/// rather than convenience: a recipe cannot serve poultry below 74 °C, because
/// the checker knows `Poultry` requires it.
#[derive(Clone, Copy, Debug)]
pub struct Safety {
    pub min_c: f64,
    /// Minimum rest time before serving, in seconds.
    pub rest_s: f64,
    /// If true, falling below `min_c` is an error. If false it is a warning:
    /// the class has a legitimate chef's-choice range below the USDA figure
    /// (intact muscle is lower risk than ground), so the language warns loudly
    /// rather than refusing.
    pub strict: bool,
    pub note: &'static str,
}

/// The declared type of an ingredient.
///
/// Food classes carry safety rules; the rest carry dimensions or roles.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Type {
    // dimensions
    Mass,
    Volume,
    Temperature,
    Power,
    Time,
    // roles
    Vessel,
    Seasoning,
    // food classes
    Food,
    Poultry,
    Meat,
    GroundMeat,
    Seafood,
    Egg,
    Dairy,
    Vegetable,
    Grain,
    Fruit,
    Liquid,
    Fat,
    Acid,
    Leavener,
    Sweetener,
    Hop,
    Yeast,
}

impl Type {
    pub fn from_ident(s: &str) -> Option<Type> {
        Some(match s {
            "Mass" => Type::Mass,
            "Volume" => Type::Volume,
            "Temperature" => Type::Temperature,
            "Power" => Type::Power,
            "Time" => Type::Time,
            "Vessel" => Type::Vessel,
            "Seasoning" => Type::Seasoning,
            "Food" => Type::Food,
            "Poultry" => Type::Poultry,
            "Meat" => Type::Meat,
            "GroundMeat" => Type::GroundMeat,
            "Seafood" => Type::Seafood,
            "Egg" => Type::Egg,
            "Dairy" => Type::Dairy,
            "Vegetable" => Type::Vegetable,
            "Grain" => Type::Grain,
            "Fruit" => Type::Fruit,
            "Liquid" => Type::Liquid,
            "Fat" => Type::Fat,
            "Acid" => Type::Acid,
            "Leavener" => Type::Leavener,
            "Sweetener" => Type::Sweetener,
            "Hop" => Type::Hop,
            "Yeast" => Type::Yeast,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Type::Mass => "Mass",
            Type::Volume => "Volume",
            Type::Temperature => "Temperature",
            Type::Power => "Power",
            Type::Time => "Time",
            Type::Vessel => "Vessel",
            Type::Seasoning => "Seasoning",
            Type::Food => "Food",
            Type::Poultry => "Poultry",
            Type::Meat => "Meat",
            Type::GroundMeat => "GroundMeat",
            Type::Seafood => "Seafood",
            Type::Egg => "Egg",
            Type::Dairy => "Dairy",
            Type::Vegetable => "Vegetable",
            Type::Grain => "Grain",
            Type::Fruit => "Fruit",
            Type::Liquid => "Liquid",
            Type::Fat => "Fat",
            Type::Acid => "Acid",
            Type::Leavener => "Leavener",
            Type::Sweetener => "Sweetener",
            Type::Hop => "Hop",
            Type::Yeast => "Yeast",
        }
    }

    /// Is this something you can cook and eat?
    pub fn is_food(self) -> bool {
        matches!(
            self,
            Type::Food
                | Type::Poultry
                | Type::Meat
                | Type::GroundMeat
                | Type::Seafood
                | Type::Egg
                | Type::Dairy
                | Type::Vegetable
                | Type::Grain
                | Type::Fruit
                | Type::Liquid
                | Type::Fat
                | Type::Acid
                | Type::Leavener
                | Type::Sweetener
                | Type::Hop
                | Type::Yeast
        )
    }

    /// The USDA FSIS minimum safe internal temperature for this class.
    ///
    /// Source: FoodSafety.gov, "Cook to a Safe Minimum Internal Temperature"
    /// https://www.foodsafety.gov/food-safety-charts/safe-minimum-internal-temperatures
    /// (reviewed 2024-11-21)
    pub fn safe_temp(self) -> Option<Safety> {
        let s = match self {
            Type::Poultry => Safety {
                min_c: 74.0,
                rest_s: 0.0,
                strict: true,
                note: "USDA: poultry 165 °F / 74 °C, all parts",
            },
            Type::Meat => Safety {
                min_c: 63.0,
                rest_s: 180.0,
                strict: false,
                note: "USDA: steaks, roasts, chops 145 °F / 63 °C + 3 min rest",
            },
            Type::GroundMeat => Safety {
                min_c: 71.0,
                rest_s: 0.0,
                strict: true,
                note: "USDA: ground meat and sausage 160 °F / 71 °C",
            },
            Type::Seafood => Safety {
                min_c: 63.0,
                rest_s: 0.0,
                strict: false,
                note: "USDA: fish 145 °F / 63 °C or until it flakes",
            },
            Type::Egg => Safety {
                min_c: 71.0,
                rest_s: 0.0,
                strict: true,
                note: "USDA: egg dishes 160 °F / 71 °C",
            },
            _ => return None,
        };
        Some(s)
    }
}

/// A tag on an ingredient: a property the checker reasons about.
///
/// `proteolytic`, `gelling`, `milk_protein`, `live_yeast`, `salt`, or a
/// namespaced one like `allergen:sesame`.
#[derive(Clone, Debug, PartialEq)]
pub struct Tag {
    pub name: String,
    pub value: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Ingredient {
    pub name: String,
    pub ty: Type,
    pub init: Option<Value>,
    pub tags: Vec<Tag>,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub enum Arg {
    Pos(Value),
    Named(String, Value),
}

#[derive(Clone, Debug)]
pub struct Action {
    pub name: String,
    pub args: Vec<Arg>,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub struct Step {
    pub name: String,
    pub actions: Vec<Action>,
    pub line: usize,
}

/// What a recipe claims, and how it knows.
///
/// - `Assert` — a requirement. Failing it fails the build.
/// - `Predict` — what the author expects the model to say. Drift is reported.
/// - `Measure` — an observation from a real cook. Compared against the prediction,
///   never conflated with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ObsKind {
    Assert,
    Predict,
    Measure,
}

impl ObsKind {
    pub fn name(self) -> &'static str {
        match self {
            ObsKind::Assert => "assert",
            ObsKind::Predict => "predict",
            ObsKind::Measure => "measure",
        }
    }
}

/// A claim about the recipe: an assertion, a prediction, or a measurement.
#[derive(Clone, Debug)]
pub struct Expect {
    pub kind: ObsKind,
    pub target: String,
    pub cmp: Option<String>,
    pub value: Option<Value>,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub struct Recipe {
    pub name: String,
    pub ingredients: Vec<Ingredient>,
    pub steps: Vec<Step>,
    pub serve: Option<String>,
    /// Allergens this recipe must not contain, e.g. `exclude sesame`.
    pub excludes: Vec<String>,
    /// Assertions checked by `dish test`.
    pub expects: Vec<Expect>,
    /// How many portions this recipe makes, if declared.
    pub serves: Option<f64>,
    pub line: usize,
}
