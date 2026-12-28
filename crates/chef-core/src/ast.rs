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
    /// A quoted string. Reserved for future pantry lookups.
    Text(String),
    /// A bare name referring to an ingredient, e.g. `steak`.
    Ref(String),
}

impl Value {
    /// The dimension of this value, if it is a quantity.
    pub fn dim(&self) -> Option<Dim> {
        match self {
            Value::Quantity { dim, .. } => Some(*dim),
            _ => None,
        }
    }
}

/// The declared type of an ingredient.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Type {
    Mass,
    Volume,
    Temperature,
    Power,
    Time,
    Vessel,
    Food,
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
            "Food" => Type::Food,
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
            Type::Food => "Food",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Ingredient {
    pub name: String,
    pub ty: Type,
    pub init: Option<Value>,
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

#[derive(Clone, Debug)]
pub struct Recipe {
    pub name: String,
    pub ingredients: Vec<Ingredient>,
    pub steps: Vec<Step>,
    pub serve: Option<String>,
    pub line: usize,
}
