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

use crate::ast::{Action, Arg, ObsKind, Recipe, Type, Value};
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
            name: "blend",
            params: vec![p("food", food)],
        },
        Builtin {
            name: "dry",
            params: vec![p("food", food)],
        },
        Builtin {
            name: "temper",
            params: vec![p("food", food), p("to", &[Temperature])],
        },
        Builtin {
            name: "chop",
            params: vec![p("food", food), p("size", &[Text])],
        },
        Builtin {
            name: "mash",
            params: vec![p("at", &[Temperature]), p("for", &[Time])],
        },
        Builtin {
            name: "ferment",
            params: vec![p("at", &[Temperature]), p("for", &[Time])],
        },
        Builtin {
            name: "press",
            params: vec![p("food", food)],
        },
        Builtin {
            name: "fry",
            params: vec![
                p("vessel", vessel),
                p("at", &[Temperature]),
                p("for", &[Time]),
            ],
        },
        Builtin {
            name: "deep_fry",
            params: vec![
                p("food", food),
                p("in", vessel),
                p("at", &[Temperature]),
                p("for", &[Time]),
            ],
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
            params: vec![p("food", food), p("with", &[Seasoning, Food])],
        },
        Builtin {
            name: "combine",
            params: vec![p("food", food), p("into", vessel)],
        },
        Builtin {
            name: "request",
            params: vec![
                p("item", &[Food, Seasoning]),
                p("qty", &[Mass, Volume]),
            ],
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
                        || (i.ty == Type::Seasoning && got == Kind::Mass)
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
    check_conflicts(recipe, &mut diags);
    check_expects(recipe, &mut diags);
    check_vessels(recipe, &mut diags);
    check_unused(recipe, &mut diags);

    diags
}

/// D201: an ingredient is declared, quantified, and then never used.
///
/// This caught a real bug in the salmon recipe: 30 g of butter declared for a
/// lemon butter sauce that the method never actually made.
fn check_unused(recipe: &Recipe, diags: &mut Vec<Diagnostic>) {
    let mut used: std::collections::HashSet<&str> = std::collections::HashSet::new();

    if let Some(served) = &recipe.serve {
        used.insert(served.as_str());
    }
    for step in &recipe.steps {
        for action in &step.actions {
            for arg in &action.args {
                let v = match arg {
                    Arg::Pos(v) => v,
                    Arg::Named(_, v) => v,
                };
                if let Value::Ref(name) = v {
                    used.insert(name.as_str());
                }
            }
        }
    }

    for ing in &recipe.ingredients {
        if !(ing.ty.is_food() || ing.ty == Type::Seasoning) || ing.init.is_none() {
            continue;
        }
        if !used.contains(ing.name.as_str()) {
            diags.push(Diagnostic::warn(
                ing.line,
                format!(
                    "D201 unused ingredient: `{}` is declared but no step uses it",
                    ing.name
                ),
            ));
        }
    }
}

/// What an action physically requires of its vessel.
///
/// A pan conducts; an oven holds a temperature; a pot holds water. A water bath
/// cannot sear, and the checker should say so before you try.
fn required_capability(action: &str) -> Option<(&'static str, &'static str)> {
    Some(match action {
        "heat" => ("conduction", "direct contact with a hot surface"),
        "boil" => ("holds_liquid", "must hold water"),
        "steam" => ("holds_liquid", "must hold water to make steam"),
        "braise" => ("holds_liquid", "must hold the braising liquid"),
        "deep_fry" | "fry" => ("holds_oil", "must hold hot oil"),
        "hold_at" | "roast" | "sous_vide" => ("temperature_control", "must hold a set temperature"),
        _ => return None,
    })
}

/// The vessel an action acts on, if any.
fn vessel_of(action: &Action) -> Option<String> {
    let named = |k: &str| -> Option<String> {
        action.args.iter().find_map(|a| match a {
            Arg::Named(n, v) if n.as_str() == k => match v {
                Value::Ref(s) => Some(s.clone()),
                _ => None,
            },
            _ => None,
        })
    };
    if let Some(v) = named("vessel").or_else(|| named("in")) {
        return Some(v);
    }

    let pos: Vec<&Value> = action
        .args
        .iter()
        .filter_map(|a| match a {
            Arg::Pos(v) => Some(v),
            _ => None,
        })
        .collect();

    let idx = match action.name.as_str() {
        "heat" | "hold_at" | "boil" | "stir" => 0,
        "sear" | "steam" | "braise" | "roast" | "sous_vide" | "deep_fry" => 1,
        _ => return None,
    };
    match pos.get(idx) {
        Some(Value::Ref(s)) => Some(s.clone()),
        _ => None,
    }
}

/// Vessels are appliances: they declare what they can do, and actions declare
/// what they need. The checker matches the two.
fn check_vessels(recipe: &Recipe, diags: &mut Vec<Diagnostic>) {
    for step in &recipe.steps {
        for action in &step.actions {
            let Some((cap, why)) = required_capability(&action.name) else {
                continue;
            };
            let Some(vessel) = vessel_of(action) else { continue };
            let Some(ing) = recipe.ingredients.iter().find(|i| i.name == vessel) else {
                continue;
            };
            if ing.ty != Type::Vessel {
                continue;
            }
            if ing.tags.iter().any(|t| t.name == cap) {
                continue;
            }
            let declared: Vec<&str> = ing.tags.iter().map(|t| t.name.as_str()).collect();
            let list = if declared.is_empty() {
                "nothing".to_string()
            } else {
                declared.join(", ")
            };
            diags.push(Diagnostic::error(
                action.line,
                format!(
                    "`{vessel}` cannot do `{}` — it needs the `{cap}` capability ({why}); declared: {list}",
                    action.name
                ),
            ));
        }
    }
}

/// Validate `expect(...)` assertions: known target, known comparison, right dimension.
fn check_expects(recipe: &Recipe, diags: &mut Vec<Diagnostic>) {
    for e in &recipe.expects {
        let want: Option<Dim> = match e.target.as_str() {
            "core" | "surface" => Some(Dim::Temperature),
            "duration" | "danger_zone" => Some(Dim::Time),
            "browning" | "moisture" => Some(Dim::Dimensionless),
            "abv" | "juiciness" | "tenderness" | "aroma" | "bitterness" | "saltiness" | "sourness"
            | "sweetness" | "umami" | "richness" | "smoothness" | "doneness" => Some(Dim::Dimensionless),
            "safe" => None,
            other => {
                diags.push(Diagnostic::error(
                    e.line,
                    format!(
                        "unknown expectation `{other}` — try core, surface, browning, moisture, duration, safe"
                    ),
                ));
                continue;
            }
        };

        match (&e.cmp, &e.value) {
            (None, None) => {
                if e.kind == ObsKind::Assert && e.target != "safe" {
                    diags.push(Diagnostic::error(
                        e.line,
                        format!(
                            "`expect({})` needs a comparison, e.g. `at_least: …` or `at_most: …`",
                            e.target
                        ),
                    ));
                } else if e.kind != ObsKind::Assert {
                    diags.push(Diagnostic::error(
                        e.line,
                        format!(
                            "`{}({})` needs a `value: …`",
                            e.kind.name(),
                            e.target
                        ),
                    ));
                }
            }
            (Some(cmp), Some(v)) => {
                match e.kind {
                    ObsKind::Assert => {
                        if cmp != "at_least" && cmp != "at_most" {
                            diags.push(Diagnostic::error(
                                e.line,
                                format!(
                                    "unknown comparison `{cmp}` — use `at_least` or `at_most`"
                                ),
                            ));
                        }
                    }
                    _ => {
                        if cmp != "value" {
                            diags.push(Diagnostic::error(
                                e.line,
                                format!(
                                    "`{}` takes `value:`, not `{cmp}:`",
                                    e.kind.name()
                                ),
                            ));
                        }
                    }
                }
                if e.target == "safe" && e.kind == ObsKind::Assert {
                    diags.push(Diagnostic::error(
                        e.line,
                        "`expect(safe)` takes no comparison",
                    ));
                    continue;
                }
                if let Some(want) = want {
                    if v.dim() != Some(want) {
                        let got = v.dim().map(|d| d.name()).unwrap_or("nothing");
                        diags.push(Diagnostic::error(
                            e.line,
                            format!(
                                "`{}({})` wants {} but got {}",
                                e.kind.name(),
                                e.target,
                                want.name(),
                                got
                            ),
                        ));
                    }
                }
            }
            _ => diags.push(Diagnostic::error(
                e.line,
                format!("`{}({})` is malformed", e.kind.name(), e.target),
            )),
        }
    }
}

/// A trait-level incompatibility between two ingredients, with its mechanism.
///
/// Only mechanism-backed pairs are listed. Folkloric "dangerous combinations"
/// (shrimp + vitamin C, milk + fish, milk + citrus) are deliberately **not**
/// here: they are myths, and a language that repeats them would spread
/// superstition with the authority of a compiler.
pub struct Conflict {
    pub a: &'static str,
    pub b: &'static str,
    pub severity: Level,
    pub mechanism: &'static str,
}

pub const CONFLICTS: &[Conflict] = &[
    Conflict {
        a: "proteolytic",
        b: "gelling",
        severity: Level::Error,
        mechanism: "proteases (bromelain, papain, actinidin) digest gelatin, so it will never set — heat the fruit first, or use canned",
    },
    Conflict {
        a: "proteolytic",
        b: "milk_protein",
        severity: Level::Warning,
        mechanism: "proteases break milk proteins into bitter peptides",
    },
    Conflict {
        a: "acidic",
        b: "milk_protein",
        severity: Level::Warning,
        mechanism: "acid curdles milk proteins — intended in paneer and ricotta, a defect in a cream sauce",
    },
    Conflict {
        a: "salt",
        b: "live_yeast",
        severity: Level::Warning,
        mechanism: "direct salt contact kills yeast; keep them apart until the flour dilutes it",
    },
];

/// A process transition: a tag that heat *removes*.
///
/// This is the "chemistry layer". Not atoms — measured thresholds at which a
/// mechanism stops applying. Bromelain denatures above ~70 °C, so a heated
/// pineapple no longer digests gelatin.
pub struct Transition {
    pub tag: &'static str,
    pub cleared_at_c: f64,
    pub note: &'static str,
}

pub const TRANSITIONS: &[Transition] = &[
    Transition {
        tag: "proteolytic",
        cleared_at_c: 70.0,
        note: "bromelain, papain and actinidin denature above ~70 °C",
    },
    Transition {
        tag: "live_yeast",
        cleared_at_c: 55.0,
        note: "yeast dies above ~55 °C",
    },
];

/// Traits implied by an ingredient's class, so `ingredient lemon: Acid` is
/// acidic without saying so twice.
fn implied_tags(ty: Type) -> &'static [&'static str] {
    match ty {
        Type::Acid => &["acidic"],
        Type::Leavener => &["leavener"],
        _ => &[],
    }
}

/// The tags that currently apply to an ingredient, after any clearing.
fn effective_tags(
    recipe: &Recipe,
    name: &str,
    cleared: &HashMap<String, HashSet<&'static str>>,
) -> Vec<String> {
    let mut out = Vec::new();
    let Some(ing) = recipe.ingredients.iter().find(|i| i.name == name) else {
        return out;
    };
    let gone = cleared.get(name);

    for t in &ing.tags {
        if !is_cleared(gone, &t.name) {
            out.push(t.name.clone());
        }
    }
    for t in implied_tags(ing.ty) {
        if !is_cleared(gone, t) {
            out.push((*t).to_string());
        }
    }
    // The pantry knows things the recipe does not have to repeat: soy sauce is
    // salty and umami, milk carries milk protein.
    if let Some(item) = crate::pantry::lookup(name) {
        for t in item.tags {
            if !is_cleared(gone, t) {
                out.push((*t).to_string());
            }
        }
    }
    out
}

fn is_cleared(gone: Option<&HashSet<&'static str>>, tag: &str) -> bool {
    gone.map(|s| s.contains(tag)).unwrap_or(false)
}

/// Record that `name` reached `temp`, clearing every tag whose threshold is met.
fn clear_above(
    name: &str,
    temp: f64,
    cleared: &mut HashMap<String, HashSet<&'static str>>,
) {
    for t in TRANSITIONS {
        if temp + 1e-9 >= t.cleared_at_c {
            cleared.entry(name.to_string()).or_default().insert(t.tag);
        }
    }
}

/// Check what is mixed together — at the moment it is mixed — and what ends up
/// on the plate.
fn check_conflicts(recipe: &Recipe, diags: &mut Vec<Diagnostic>) {
    let mut contents: HashMap<String, Vec<String>> = HashMap::new();
    let mut last_vessel_of: HashMap<String, String> = HashMap::new();
    let mut cleared: HashMap<String, HashSet<&'static str>> = HashMap::new();
    let mut active: Option<String> = None;
    let mut reported: HashSet<(String, String, &'static str)> = HashSet::new();

    for step in &recipe.steps {
        for action in &step.actions {
            let Ok(prims) = expand(action) else { continue };
            for prim in prims {
                match prim {
                    Prim::Place { food, vessel } | Prim::Combine { food, vessel } => {
                        {
                            let members = contents.entry(vessel.clone()).or_default();
                            if !members.iter().any(|m| m == &food) {
                                members.push(food.clone());
                            }
                            let others: Vec<String> =
                                members.iter().filter(|m| **m != food).cloned().collect();
                            for other in &others {
                                report_pair(recipe, &food, other, &cleared, diags, &mut reported);
                            }
                        }
                        last_vessel_of.insert(food.clone(), vessel);
                        active = Some(food);
                    }
                    Prim::WaitTemp { target_c } => {
                        if let Some(f) = active.clone() {
                            clear_above(&f, target_c, &mut cleared);
                        }
                    }
                    Prim::Rest { food, until_c } => {
                        clear_above(&food, until_c, &mut cleared);
                    }
                    _ => {}
                }
            }
        }
    }

    let Some(served) = recipe.serve.clone() else {
        return;
    };

    let mut plate = vec![served.clone()];
    if let Some(vessel) = last_vessel_of.get(&served) {
        if let Some(members) = contents.get(vessel) {
            for m in members {
                if !plate.contains(m) {
                    plate.push(m.clone());
                }
            }
        }
    }

    for i in 0..plate.len() {
        for j in (i + 1)..plate.len() {
            report_pair(recipe, &plate[i], &plate[j], &cleared, diags, &mut reported);
        }
    }

    // Allergens the recipe promised to avoid. Allergens are never cleared.
    for name in &plate {
        let Some(ing) = recipe.ingredients.iter().find(|i| &i.name == name) else {
            continue;
        };
        for tag in &ing.tags {
            if tag.name != "allergen" {
                continue;
            }
            let Some(allergen) = &tag.value else { continue };
            if recipe.excludes.iter().any(|e| e == allergen) {
                diags.push(Diagnostic::error(
                    recipe.line,
                    format!(
                        "`{name}` contains allergen `{allergen}`, which this recipe excludes"
                    ),
                ));
            }
        }
    }
}

fn report_pair(
    recipe: &Recipe,
    a: &str,
    b: &str,
    cleared: &HashMap<String, HashSet<&'static str>>,
    diags: &mut Vec<Diagnostic>,
    reported: &mut HashSet<(String, String, &'static str)>,
) {
    let ta = effective_tags(recipe, a, cleared);
    let tb = effective_tags(recipe, b, cleared);

    // Canonical order, so the same pair is never reported twice in two directions.
    let (first, second) = if a <= b { (a, b) } else { (b, a) };

    for rule in CONFLICTS {
        let hit = (ta.iter().any(|t| t == rule.a) && tb.iter().any(|t| t == rule.b))
            || (tb.iter().any(|t| t == rule.a) && ta.iter().any(|t| t == rule.b));
        if !hit {
            continue;
        }
        if !reported.insert((first.to_string(), second.to_string(), rule.mechanism)) {
            continue;
        }
        let msg = format!("`{first}` and `{second}`: {}", rule.mechanism);
        diags_push(diags, rule.severity, recipe.line, msg);
    }
}

fn diags_push(diags: &mut Vec<Diagnostic>, level: Level, line: usize, msg: String) {
    match level {
        Level::Error => diags.push(Diagnostic::error(line, msg)),
        Level::Warning => diags.push(Diagnostic::warn(line, msg)),
    }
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
                    Prim::Heat { vessel, .. } | Prim::HoldAt { vessel, .. } | Prim::Fry { vessel, .. } => {
                        hot.insert(vessel.clone());
                        for (f, v) in in_vessel.iter() {
                            if *v == vessel {
                                cooked.insert(f.clone());
                            }
                        }
                    }
                    Prim::Place { food, vessel } | Prim::Combine { food, vessel } => {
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
                        if active.is_none() {
                            diags.push(Diagnostic::warn(
                                0,
                                "`wait` has no subject — nothing has been placed, so it does nothing",
                            ));
                        }
                        if let Some(f) = &active {
                            let e = reached.entry(f.clone()).or_insert(0.0);
                            if target_c > *e {
                                *e = target_c;
                            }
                            cooked.insert(f.clone());
                        }
                    }
                    // Mashing converts the whole batch, so the food counts as processed.
                    Prim::Mash { .. } => {
                        for (name, ty) in ing.iter() {
                            if ty.is_food() {
                                cooked.insert(name.clone());
                            }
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
                    Prim::Cool { .. } | Prim::Season { .. } | Prim::Stir { .. } | Prim::Blend { .. } | Prim::Dry { .. } | Prim::Temper { .. } | Prim::Chop { .. } | Prim::Ferment { .. } | Prim::Press { .. } | Prim::Request { .. } => {}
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
