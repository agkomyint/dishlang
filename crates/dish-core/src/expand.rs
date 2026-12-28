//! Expansion: techniques → primitives.
//!
//! A technique like `braise` is not a keyword the grammar knows about. It is a
//! *composition* of primitives, expanded here. This is the single source of
//! truth: the interpreter runs the expansion, and the checker reasons over the
//! same expansion, so the two can never disagree about what a recipe does.

use crate::ast::{Action, Arg, Value};
use crate::unit::Dim;

/// A primitive effect. Every one of these maps to exactly one [`Cooker`] method.
///
/// [`Cooker`]: crate::effect::Cooker
#[derive(Clone, Debug, PartialEq)]
pub enum Prim {
    Heat {
        vessel: String,
        power_w: f64,
        until_surface_c: f64,
    },
    HoldAt {
        vessel: String,
        at_c: f64,
        seconds: f64,
    },
    Place {
        food: String,
        vessel: String,
    },
    Remove {
        food: String,
        vessel: String,
    },
    WaitTemp {
        target_c: f64,
    },
    WaitTime {
        seconds: f64,
    },
    Stir {
        vessel: String,
    },
    Blend {
        food: String,
    },
    Dry {
        food: String,
    },
    Temper {
        food: String,
        to_c: f64,
    },
    Chop {
        food: String,
        factor: f64,
    },
    Fry {
        vessel: String,
        at_c: f64,
        seconds: f64,
    },
    Mash {
        at_c: f64,
        seconds: f64,
    },
    Ferment {
        at_c: f64,
        seconds: f64,
    },
    Press {
        food: String,
    },
    Rest {
        food: String,
        until_c: f64,
    },
    Cool {
        food: String,
        to_c: f64,
    },
    Season {
        food: String,
        with: String,
    },
    Combine {
        food: String,
        vessel: String,
    },
    /// Ask for something to be available. What that means is the driver's job:
    /// a purchase order, a trip to the walk-in, or a line on a prep list.
    Request {
        item: String,
        qty: f64,
        unit: String,
    },
}

/// Expand one action into the primitives it means.
pub fn expand(a: &Action) -> Result<Vec<Prim>, String> {
    let need = |what: &str| format!("line {}: `{}` needs {}", a.line, a.name, what);

    let vessel = |key: &str, idx: usize| -> Result<String, String> {
        get(a, key, idx)
            .and_then(as_name)
            .ok_or_else(|| need(&format!("a vessel (`{key}`)")))
    };
    let food = |key: &str, idx: usize| -> Result<String, String> {
        get(a, key, idx)
            .and_then(as_name)
            .ok_or_else(|| need(&format!("a food (`{key}`)")))
    };
    let temp = |key: &str, idx: usize| -> Result<f64, String> {
        get(a, key, idx)
            .and_then(as_base)
            .ok_or_else(|| need(&format!("a temperature (`{key}`)")))
    };
    let power = |key: &str, idx: usize| -> Result<f64, String> {
        get(a, key, idx)
            .and_then(as_base)
            .ok_or_else(|| need(&format!("a power (`{key}`)")))
    };
    let secs = |key: &str, idx: usize| -> Result<f64, String> {
        get(a, key, idx)
            .and_then(as_base)
            .ok_or_else(|| need(&format!("a duration (`{key}`)")))
    };

    let prims = match a.name.as_str() {
        // ---------- primitives ----------
        "heat" => vec![Prim::Heat {
            vessel: vessel("vessel", 0)?,
            power_w: power("power", 1)?,
            until_surface_c: temp("until", 2)?,
        }],
        "hold_at" => vec![Prim::HoldAt {
            vessel: vessel("vessel", 0)?,
            at_c: temp("at", 1)?,
            seconds: secs("for", 2)?,
        }],
        "place" => vec![Prim::Place {
            food: food("food", 0)?,
            vessel: vessel("in", 1)?,
        }],
        "remove" => vec![Prim::Remove {
            food: food("food", 0)?,
            vessel: vessel("from", 1)?,
        }],
        "wait" => {
            let v = get(a, "until", 0).ok_or_else(|| need("`until`"))?;
            match quantity(v) {
                Some((val, Dim::Time)) => vec![Prim::WaitTime { seconds: val }],
                Some((val, Dim::Temperature)) => vec![Prim::WaitTemp { target_c: val }],
                _ => return Err(need("a temperature or a duration")),
            }
        }
        "stir" => vec![Prim::Stir {
            vessel: vessel("vessel", 0)?,
        }],
        "blend" => vec![Prim::Blend {
            food: food("food", 0)?,
        }],
        "dry" => vec![Prim::Dry {
            food: food("food", 0)?,
        }],
        "temper" => vec![Prim::Temper {
            food: food("food", 0)?,
            to_c: temp("to", 1)?,
        }],
        "chop" => {
            let size = get(a, "size", 1)
                .and_then(|v| match v {
                    Value::Text(s) => Some(s.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            let factor = match size.as_str() {
                "mince" => 0.25,
                "dice" => 0.5,
                "julienne" => 0.6,
                "slice" => 0.7,
                _ => 0.5,
            };
            vec![Prim::Chop {
                food: food("food", 0)?,
                factor,
            }]
        }
        "mash" => vec![Prim::Mash {
            at_c: temp("at", 0)?,
            seconds: secs("for", 1)?,
        }],
        "ferment" => vec![Prim::Ferment {
            at_c: temp("at", 0)?,
            seconds: secs("for", 1)?,
        }],
        "press" => vec![Prim::Press {
            food: food("food", 0)?,
        }],
        "fry" => vec![Prim::Fry {
            vessel: vessel("vessel", 0)?,
            at_c: temp("at", 1)?,
            seconds: secs("for", 2)?,
        }],
        "rest" => vec![Prim::Rest {
            food: food("food", 0)?,
            until_c: temp("until", 1)?,
        }],
        "cool" => vec![Prim::Cool {
            food: food("food", 0)?,
            to_c: temp("to", 1)?,
        }],
        "season" => vec![Prim::Season {
            food: food("food", 0)?,
            with: get(a, "with", 1)
                .and_then(as_name)
                .ok_or_else(|| need("something to season with (`with`)"))?,
        }],
        "combine" => vec![Prim::Combine {
            food: food("food", 0)?,
            vessel: vessel("into", 1)?,
        }],
        "request" => {
            let item = get(a, "item", 0)
                .and_then(as_name)
                .ok_or_else(|| need("an item (`item`)"))?;
            let v = get(a, "qty", 1).ok_or_else(|| need("a quantity (`qty`)"))?;
            match v {
                Value::Quantity { base, unit, .. } => vec![Prim::Request {
                    item,
                    qty: *base,
                    unit: unit.clone(),
                }],
                _ => return Err(need("a quantity (`qty`)")),
            }
        }

        // ---------- techniques (compositions) ----------
        // Sear: very hot pan, then cook to the target core temperature.
        "sear" => {
            let v = vessel("in", 1)?;
            vec![
                Prim::Heat {
                    vessel: v.clone(),
                    power_w: power("power", 2)?,
                    until_surface_c: 200.0,
                },
                Prim::Place {
                    food: food("food", 0)?,
                    vessel: v,
                },
                Prim::WaitTemp {
                    target_c: temp("until", 3)?,
                },
            ]
        }
        // Boil: bring a vessel to a rolling boil. Water caps at 100 °C.
        "deep_fry" => {
            let v = vessel("in", 1)?;
            vec![
                Prim::Place {
                    food: food("food", 0)?,
                    vessel: v.clone(),
                },
                Prim::Fry {
                    vessel: v,
                    at_c: temp("at", 2)?,
                    seconds: secs("for", 3)?,
                },
            ]
        }
        "boil" => vec![Prim::Heat {
            vessel: vessel("vessel", 0)?,
            power_w: power("power", 1)?,
            until_surface_c: 100.0,
        }],
        // Steam: covered vessel at 100 °C, food above the water.
        "steam" => {
            let v = vessel("in", 1)?;
            vec![
                Prim::Heat {
                    vessel: v.clone(),
                    power_w: 2000.0,
                    until_surface_c: 100.0,
                },
                Prim::Place {
                    food: food("food", 0)?,
                    vessel: v,
                },
                Prim::WaitTime {
                    seconds: secs("for", 2)?,
                },
            ]
        }
        // Braise: sear, then low liquid, covered, long hold, then reach core temp.
        "braise" => {
            let v = vessel("in", 1)?;
            vec![
                Prim::Heat {
                    vessel: v.clone(),
                    power_w: 1200.0,
                    until_surface_c: 150.0,
                },
                Prim::Place {
                    food: food("food", 0)?,
                    vessel: v.clone(),
                },
                Prim::WaitTime {
                    seconds: secs("for", 3)?,
                },
                Prim::HoldAt {
                    vessel: v,
                    at_c: 90.0,
                    seconds: secs("for", 3)?,
                },
                Prim::WaitTemp {
                    target_c: temp("until", 2)?,
                },
            ]
        }
        // Roast / sous-vide: place, then hold the vessel at a temperature.
        "roast" | "sous_vide" => {
            let v = vessel("in", 1)?;
            vec![
                Prim::Place {
                    food: food("food", 0)?,
                    vessel: v.clone(),
                },
                Prim::HoldAt {
                    vessel: v,
                    at_c: temp("at", 2)?,
                    seconds: secs("for", 3)?,
                },
            ]
        }

        other => return Err(format!("line {}: unknown action `{other}`", a.line)),
    };

    Ok(prims)
}

fn named<'a>(a: &'a Action, key: &str) -> Option<&'a Value> {
    a.args.iter().find_map(|arg| match arg {
        Arg::Named(k, v) if k.as_str() == key => Some(v),
        _ => None,
    })
}

fn pos<'a>(a: &'a Action, idx: usize) -> Option<&'a Value> {
    a.args
        .iter()
        .filter_map(|arg| match arg {
            Arg::Pos(v) => Some(v),
            _ => None,
        })
        .nth(idx)
}

fn get<'a>(a: &'a Action, key: &str, idx: usize) -> Option<&'a Value> {
    named(a, key).or_else(|| pos(a, idx))
}

fn as_name(v: &Value) -> Option<String> {
    match v {
        Value::Ref(s) => Some(s.clone()),
        _ => None,
    }
}

fn as_base(v: &Value) -> Option<f64> {
    match v {
        Value::Quantity { base, .. } => Some(*base),
        _ => None,
    }
}

fn quantity(v: &Value) -> Option<(f64, Dim)> {
    match v {
        Value::Quantity { base, dim, .. } => Some((*base, *dim)),
        _ => None,
    }
}
