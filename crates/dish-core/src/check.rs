//! The checker.
//!
//! Three passes, all before anything is cooked:
//!
//! 1. **Units.** Every argument is checked against the dimension the action
//!    expects, so `heat(pan, power: 20 °C)` is rejected.
//! 2. **Shape.** Every action is known, every required argument is supplied,
//!    and nothing is passed that the action does not take.
//! 3. **Safety.** The recipe is walked symbolically, tracking which food is in
//!    which vessel and what core temperature the recipe *guarantees*. Serving
//!    poultry below 74 °C is a compile error, not a runtime surprise.
//!
//! Pass 3 is the point of the language. Everything else is bookkeeping.

use std::collections::{HashMap, HashSet};
use std::fmt;

use crate::ast::{Action, Arg, Recipe, Type, Value};
use crate::expand::{expand, Prim};
use crate::unit::Dim;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Error,
    Warning,
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub level: Level,
    pub line: usize,
    pub msg: String,
}

impl Diagnostic {
    pub fn error(line: usize, msg: impl Into<String>) -> Self {
        Self {
            level: Level::Error,
            line,
            msg: msg.into(),
        }
    }

    pub fn warn(line: usize, msg: impl Into<String>) -> Self {
        Self {
            level: Level::Warning,
            line,
            msg: msg.into(),
        }
    }

    pub fn is_error(&self) -> bool {
        self.level == Level::Error
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tag = match self.level {
            Level::Error => "error",
            Level::Warning => "warning",
        };
        write!(f, "{tag} (line {}): {}", self.line, self.msg)
    }
}

/// What a value is, as far as the checker cares.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Vessel,
    Food,
    Seasoning,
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
            Kind::Seasoning => "Seasoning",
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

fn p(name: &'static str, kinds: &[Kind]) -> Param {
    Param {
        name,
        kinds: kinds.to_vec(),
    }
}

/// The action vocabulary. Small on purpose: the primitives are the physics,
/// the techniques are documented compositions of them.
pub fn builtins() -> Vec<Builtin> {
    use Kind::*;
    let vessel = &[Vessel][..];
    let food = &[Food][..];

    vec![
        // ---- primitives ----
        Builtin {
            name: "heat",
            params: vec![
                p("vessel", vessel),
                p("power", &[Power]),
                p("until", &[Temperature]),
            ],
        },
        Builtin {
            name: "hold_at",
            params: vec![
                p("vessel", vessel),
                p("at", &[Temperature]),
                p("for", &[Time]),
            ],
        },
        Builtin {
            name: "place",
            params: vec![p("food", food), p("in", vessel)],
        },
        Builtin {
            name: "remove",
            params: vec![p("food", food), p("from", vessel)],
        },
        Builtin {
            name: "wait",
            params: vec![p("until", &[Temperature, Time])],
        },
        Builtin {
            name: "stir",
            params: vec![p("vessel", vessel)],
        },
        Builtin {
            name: "rest",
            params: vec![p("food", food), p("until", &[Temperature])],
        },
        Builtin {
            name: "cool",
            params: vec![p("food", food), p("to", &[Temperature])],
        },
        Builtin {
            name: "season",
            params: vec![p("food", food), p("with", &[Seasoning])],
        },
        Builtin {
            name: "combine",
            params: vec![p("food", food), p("into", vessel)],
        },
        // ---- techniques ----
        Builtin {
            name: "sear",
            params: vec![
                p("food", food),
                p("in", vessel),
                p("power", &[Power]),
                p("until", &[Temperature]),
            ],
        },
        Builtin {
            name: "boil",
            params: vec![p("vessel", vessel), p("power", &[Power])],
        },
        Builtin {
            name: "steam",
            params: vec![p("food", food), p("in", vessel), p("for", &[Time])],
        },
        Builtin {
            name: "braise",
            params: vec![
                p("food", food),
                p("in", vessel),
                p("until", &[Temperature]),
                p("for", &[Time]),
            ],
        },
        Builtin {
            name: "roast",
            params: vec![
                p("food", food),
                p("in", vessel),
                p("at", &[Temperature]),
                p("for", &[Time]),
            ],
        },
        Builtin {
            name: "sous_vide",
            params: vec![
                p("food", food),
                p("in", vessel),
                p("at", &[Temperature]),
                p("for", &[Time]),
            ],
        },
    ]
}

/// Run every pass. Returns diagnostics, empty when clean.
pub fn check(recipe: &Recipe) -> Vec<Diagnostic> {
    let mut diags = Vec::new();
    let mut ing: Vec<(String, Type)> = Vec::new();

    for i in &recipe.ingredients {
        if ing.iter().any(|(n, _)| n == &i.name) {
            diags.push(Diagnostic::error(
                i.line,
                format!("ingredient `{}` is declared twice", i.name),
            ));
        }
        if let Some(v) = &i.init {
            match v {
                Value::Quantity { dim, .. } => {
                    let got = kind_of_dim(*dim);
                    // A food is initialised with its mass; a liquid with its
                    // volume; fats, acids and sweeteners with either. Everything
                    // else must match its declared dimension exactly.
                    let ok = kind_of_type(i.ty) == got
                        || (i.ty.is_food() && got == Kind::Mass)
                        || (i.ty == Type::Liquid && got == Kind::Volume)
                        || (matches!(i.ty, Type::Fat | Type::Acid | Type::Sweetener)
                            && matches!(got, Kind::Mass | Kind::Volume));
                    if !ok {
                        diags.push(Diagnostic::error(
                            i.line,
                            format!(
                                "`{}` is declared {} but initialised with {}",
                                i.name,
                                i.ty.name(),
                                got.name()
                            ),
                        ));
                    }
                }
                _ => diags.push(Diagnostic::error(
                    i.line,
                    format!("`{}` can only be initialised with a quantity", i.name),
                )),
            }
        }
        ing.push((i.name.clone(), i.ty));
    }

    let builtins = builtins();

    for step in &recipe.steps {
        for action in &step.actions {
            check_action(action, &builtins, &ing, &mut diags);
        }
    }

    if let Some(name) = &recipe.serve {
        match ing.iter().find(|(n, _)| n == name) {
            None => diags.push(Diagnostic::error(
                recipe.line,
                format!("`serve {name}` — no such ingredient"),
            )),
            Some((_, ty)) => {
                if !ty.is_food() {
                    diags.push(Diagnostic::error(
                        recipe.line,
                        format!("`serve {name}` is {} — only food can be served", ty.name()),
                    ));
                }
            }
        }
    }

    check_safety(recipe, &ing, &mut diags);

    diags
}

fn check_action(
    action: &Action,
    builtins: &[Builtin],
    ing: &[(String, Type)],
    diags: &mut Vec<Diagnostic>,
) {
    let Some(b) = builtins.iter().find(|b| b.name == action.name.as_str()) else {
        diags.push(Diagnostic::error(
            action.line,
            format!("unknown action `{}`", action.name),
        ));
        return;
    };

    let mut provided: Vec<Option<&Value>> = vec![None; b.params.len()];
    let mut pos = 0usize;

    for arg in &action.args {
        match arg {
            Arg::Pos(v) => {
                if pos >= b.params.len() {
                    diags.push(Diagnostic::error(
                        action.line,
                        format!(
                            "`{}` takes {} argument(s), got more",
                            action.name,
                            b.params.len()
                        ),
                    ));
                    break;
                }
                provided[pos] = Some(v);
                pos += 1;
            }
            Arg::Named(k, v) => match b.params.iter().position(|p| p.name == k.as_str()) {
                Some(idx) => provided[idx] = Some(v),
                None => diags.push(Diagnostic::error(
                    action.line,
                    format!("`{}` has no argument named `{}`", action.name, k),
                )),
            },
        }
    }

    for (idx, param) in b.params.iter().enumerate() {
        match provided[idx] {
            None => diags.push(Diagnostic::error(
                action.line,
                format!("`{}` is missing `{}`", action.name, param.name),
            )),
            Some(v) => match kind_of_value(v, ing) {
                None => diags.push(Diagnostic::error(
                    action.line,
                    format!("`{}` — cannot resolve `{}`", action.name, param.name),
                )),
                Some(k) => {
                    if !param.kinds.contains(&k) {
                        let want: Vec<&str> = param.kinds.iter().map(|k| k.name()).collect();
                        diags.push(Diagnostic::error(
                            action.line,
                            format!(
                                "`{}` expects {} but got {}",
                                param.name,
                                want.join(" or "),
                                k.name()
                            ),
                        ));
                    }
                }
            },
        }
    }
}

/// Pass 3: walk the recipe symbolically and refuse unsafe serving.
fn check_safety(recipe: &Recipe, ing: &[(String, Type)], diags: &mut Vec<Diagnostic>) {
    let mut hot: HashSet<String> = HashSet::new();
    let mut in_vessel: HashMap<String, String> = HashMap::new();
    let mut reached: HashMap<String, f64> = HashMap::new();
    let mut cooked: HashSet<String> = HashSet::new();
    let mut rested: HashSet<String> = HashSet::new();
    let mut active: Option<String> = None;

    for step in &recipe.steps {
        for action in &step.actions {
            let Ok(prims) = expand(action) else {
                // Shape errors are already reported by check_action.
                continue;
            };
            for prim in prims {
                match prim {
                    Prim::Heat { vessel, .. } | Prim::HoldAt { vessel, .. } => {
                        hot.insert(vessel.clone());
                        for (f, v) in in_vessel.iter() {
                            if *v == vessel {
                                cooked.insert(f.clone());
                            }
                        }
                    }
                    Prim::Place { food, vessel } => {
                        active = Some(food.clone());
                        if hot.contains(&vessel) {
                            cooked.insert(food.clone());
                        }
                        in_vessel.insert(food, vessel);
                    }
                    Prim::Remove { food, .. } => {
                        in_vessel.remove(&food);
                        if active.as_deref() == Some(food.as_str()) {
                            active = None;
                        }
                    }
                    Prim::WaitTemp { target_c } => {
                        if let Some(f) = &active {
                            let e = reached.entry(f.clone()).or_insert(0.0);
                            if target_c > *e {
                                *e = target_c;
                            }
                            cooked.insert(f.clone());
                        }
                    }
                    Prim::WaitTime { .. } => {
                        if let Some(f) = &active {
                            cooked.insert(f.clone());
                        }
                    }
                    Prim::Rest { food, until_c } => {
                        let e = reached.entry(food.clone()).or_insert(0.0);
                        if until_c > *e {
                            *e = until_c;
                        }
                        cooked.insert(food.clone());
                        rested.insert(food);
                    }
                    Prim::Cool { .. }
                    | Prim::Season { .. }
                    | Prim::Combine { .. }
                    | Prim::Stir { .. } => {}
                }
            }
        }
    }

    let Some(served) = recipe.serve.clone() else {
        return;
    };
    let Some((_, ty)) = ing.iter().find(|(n, _)| n == &served) else {
        return;
    };

    let line = recipe.line;

    match ty.safe_temp() {
        Some(safety) => {
            if !cooked.contains(&served) {
                diags.push(Diagnostic::error(
                    line,
                    format!(
                        "`{}` ({}) is served without being cooked at all",
                        served,
                        ty.name()
                    ),
                ));
                return;
            }
            let got = reached.get(&served).copied().unwrap_or(0.0);
            if got + 1e-9 < safety.min_c {
                if safety.strict {
                    diags.push(Diagnostic::error(
                        line,
                        format!(
                            "`{}` ({}) must reach {:.0} °C, but this recipe only guarantees {:.0} °C — {}. \
                             Add `wait(until: {:.0} °C)`.",
                            served,
                            ty.name(),
                            safety.min_c,
                            got,
                            safety.note,
                            safety.min_c
                        ),
                    ));
                } else {
                    diags.push(Diagnostic::warn(
                        line,
                        format!(
                            "`{}` ({}) is served at {:.0} °C, below the USDA figure of {:.0} °C — {}. \
                             Allowed as a chef's choice; this is not a safety guarantee.",
                            served,
                            ty.name(),
                            got,
                            safety.min_c,
                            safety.note
                        ),
                    ));
                }
            }
            if safety.rest_s > 0.0 && !rested.contains(&served) {
                diags.push(Diagnostic::warn(
                    line,
                    format!(
                        "{} — rest `{}` before serving, e.g. `rest({}, until: {:.0} °C)`",
                        safety.note,
                        served,
                        served,
                        safety.min_c + 3.0
                    ),
                ));
            }
        }
        None => {
            if ty.is_food() && !cooked.contains(&served) {
                diags.push(Diagnostic::warn(
                    line,
                    format!("`{}` ({}) is served raw", served, ty.name()),
                ));
            }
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
        Type::Seasoning => Kind::Seasoning,
        _ if t.is_food() => Kind::Food,
        _ => Kind::Number,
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
