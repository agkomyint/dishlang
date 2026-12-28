//! The checker.
//!
//! Two jobs, both done before anything is cooked:
//!   1. **Units.** Every argument is checked against the dimension the action
//!      expects, so `heat(pan, power: 20 °C, ...)` is rejected.
//!   2. **Shape.** Every action is known, every required argument is supplied,
//!      and nothing is passed that the action does not take.
//!
//! This is where the language earns its keep: a recipe that type-checks cannot
//! silently add a temperature to a mass.

use crate::ast::{Action, Arg, Recipe, Type, Value};
use crate::unit::Dim;

/// What a value is, as far as the checker cares.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Vessel,
    Food,
    Mass,
    Volume,
    Temperature,
    Power,
    Time,
    Number,
    Text,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Vessel => "Vessel",
            Kind::Food => "Food",
            Kind::Mass => "Mass",
            Kind::Volume => "Volume",
            Kind::Temperature => "Temperature",
            Kind::Power => "Power",
            Kind::Time => "Time",
            Kind::Number => "number",
            Kind::Text => "text",
        }
    }
}

pub struct Param {
    pub name: &'static str,
    pub kinds: Vec<Kind>,
}

pub struct Builtin {
    pub name: &'static str,
    pub params: Vec<Param>,
}

/// The action vocabulary. Small on purpose: everything in world cuisine is a
/// composition of these. New foods and techniques belong in the pantry, not in
/// the grammar.
pub fn builtins() -> Vec<Builtin> {
    vec![
        Builtin {
            name: "heat",
            params: vec![
                Param {
                    name: "vessel",
                    kinds: vec![Kind::Vessel],
                },
                Param {
                    name: "power",
                    kinds: vec![Kind::Power],
                },
                Param {
                    name: "until",
                    kinds: vec![Kind::Temperature],
                },
            ],
        },
        Builtin {
            name: "place",
            params: vec![
                Param {
                    name: "food",
                    kinds: vec![Kind::Food],
                },
                Param {
                    name: "in",
                    kinds: vec![Kind::Vessel],
                },
            ],
        },
        Builtin {
            name: "wait",
            params: vec![Param {
                name: "until",
                kinds: vec![Kind::Temperature, Kind::Time],
            }],
        },
        Builtin {
            name: "stir",
            params: vec![Param {
                name: "vessel",
                kinds: vec![Kind::Vessel],
            }],
        },
        Builtin {
            name: "rest",
            params: vec![
                Param {
                    name: "food",
                    kinds: vec![Kind::Food],
                },
                Param {
                    name: "until",
                    kinds: vec![Kind::Temperature],
                },
            ],
        },
    ]
}

/// Run every check. Returns human-readable diagnostics, empty when clean.
pub fn check(recipe: &Recipe) -> Vec<String> {
    let mut errors = Vec::new();
    let mut ing: Vec<(String, Type)> = Vec::new();

    for i in &recipe.ingredients {
        if ing.iter().any(|(n, _)| n == &i.name) {
            errors.push(format!(
                "line {}: ingredient `{}` is declared twice",
                i.line, i.name
            ));
        }
        if let Some(v) = &i.init {
            match v {
                Value::Quantity { dim, .. } => {
                    let got = kind_of_dim(*dim);
                    // A Food is initialised with its mass; everything else must
                    // match its declared dimension exactly.
                    let ok = kind_of_type(i.ty) == got
                        || (i.ty == Type::Food && got == Kind::Mass);
                    if !ok {
                        errors.push(format!(
                            "line {}: `{}` is declared {} but initialised with {}",
                            i.line,
                            i.name,
                            i.ty.name(),
                            got.name()
                        ));
                    }
                }
                _ => errors.push(format!(
                    "line {}: `{}` can only be initialised with a quantity",
                    i.line, i.name
                )),
            }
        }
        ing.push((i.name.clone(), i.ty));
    }

    let builtins = builtins();

    for step in &recipe.steps {
        for action in &step.actions {
            check_action(action, &builtins, &ing, &mut errors);
        }
    }

    if let Some(name) = &recipe.serve {
        match ing.iter().find(|(n, _)| n == name) {
            None => errors.push(format!(
                "line {}: `serve {}` — no such ingredient",
                recipe.line, name
            )),
            Some((_, ty)) => {
                if *ty != Type::Food {
                    errors.push(format!(
                        "line {}: `serve {}` is {} — only Food can be served",
                        recipe.line,
                        name,
                        ty.name()
                    ));
                }
            }
        }
    }

    errors
}

fn check_action(
    action: &Action,
    builtins: &[Builtin],
    ing: &[(String, Type)],
    errors: &mut Vec<String>,
) {
    let Some(b) = builtins.iter().find(|b| b.name == action.name.as_str()) else {
        errors.push(format!(
            "line {}: unknown action `{}`",
            action.line, action.name
        ));
        return;
    };

    let mut provided: Vec<Option<&Value>> = vec![None; b.params.len()];
    let mut pos = 0usize;

    for arg in &action.args {
        match arg {
            Arg::Pos(v) => {
                if pos >= b.params.len() {
                    errors.push(format!(
                        "line {}: `{}` takes {} argument(s), got more",
                        action.line,
                        action.name,
                        b.params.len()
                    ));
                    break;
                }
                provided[pos] = Some(v);
                pos += 1;
            }
            Arg::Named(k, v) => match b.params.iter().position(|p| p.name == k.as_str()) {
                Some(idx) => provided[idx] = Some(v),
                None => errors.push(format!(
                    "line {}: `{}` has no argument named `{}`",
                    action.line, action.name, k
                )),
            },
        }
    }

    for (idx, p) in b.params.iter().enumerate() {
        match provided[idx] {
            None => errors.push(format!(
                "line {}: `{}` is missing `{}`",
                action.line, action.name, p.name
            )),
            Some(v) => match kind_of_value(v, ing) {
                None => errors.push(format!(
                    "line {}: `{}` — cannot resolve `{}`",
                    action.line, action.name, p.name
                )),
                Some(k) => {
                    if !p.kinds.contains(&k) {
                        let want: Vec<&str> = p.kinds.iter().map(|k| k.name()).collect();
                        errors.push(format!(
                            "line {}: `{}` expects {} but got {}",
                            action.line,
                            p.name,
                            want.join(" or "),
                            k.name()
                        ));
                    }
                }
            },
        }
    }
}

fn kind_of_dim(d: Dim) -> Kind {
    match d {
        Dim::Mass => Kind::Mass,
        Dim::Volume => Kind::Volume,
        Dim::Temperature => Kind::Temperature,
        Dim::Power => Kind::Power,
        Dim::Time => Kind::Time,
        Dim::Dimensionless => Kind::Number,
    }
}

fn kind_of_type(t: Type) -> Kind {
    match t {
        Type::Mass => Kind::Mass,
        Type::Volume => Kind::Volume,
        Type::Temperature => Kind::Temperature,
        Type::Power => Kind::Power,
        Type::Time => Kind::Time,
        Type::Vessel => Kind::Vessel,
        Type::Food => Kind::Food,
    }
}

fn kind_of_value(v: &Value, ing: &[(String, Type)]) -> Option<Kind> {
    match v {
        Value::Quantity { dim, .. } => Some(kind_of_dim(*dim)),
        Value::Text(_) => Some(Kind::Text),
        Value::Ref(name) => ing
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| kind_of_type(*t)),
    }
}
