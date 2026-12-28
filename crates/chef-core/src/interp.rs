//! The interpreter.
//!
//! Walks the checked recipe and turns each action into a call on a [`Cooker`].
//! This is the "interpreted" half: edit a `.chef` file, re-run it, no build.

use crate::ast::{Action, Arg, Recipe, Type, Value};
use crate::effect::Cooker;
use crate::unit::Dim;

pub fn run(recipe: &Recipe, cooker: &mut dyn Cooker) -> Result<(), String> {
    let food = recipe
        .ingredients
        .iter()
        .find(|i| i.ty == Type::Food)
        .map(|i| i.name.clone());

    for step in &recipe.steps {
        for action in &step.actions {
            dispatch(action, food.as_deref(), cooker)?;
        }
    }
    Ok(())
}

fn dispatch(action: &Action, food: Option<&str>, cooker: &mut dyn Cooker) -> Result<(), String> {
    let named = |k: &str| -> Option<&Value> {
        action.args.iter().find_map(|a| match a {
            Arg::Named(n, v) if n.as_str() == k => Some(v),
            _ => None,
        })
    };
    let pos = |i: usize| -> Option<&Value> {
        action
            .args
            .iter()
            .filter_map(|a| match a {
                Arg::Pos(v) => Some(v),
                _ => None,
            })
            .nth(i)
    };
    match action.name.as_str() {
        "heat" => {
            let vessel = named("vessel")
                .or_else(|| pos(0))
                .and_then(as_name)
                .ok_or_else(|| format!("line {}: heat needs a vessel", action.line))?;
            let power = named("power")
                .or_else(|| pos(1))
                .and_then(as_base)
                .ok_or_else(|| format!("line {}: heat needs a power", action.line))?;
            let until = named("until")
                .or_else(|| pos(2))
                .and_then(as_base)
                .ok_or_else(|| format!("line {}: heat needs a target", action.line))?;
            cooker.heat(&vessel, power, until)
        }
        "place" => {
            let food_name = named("food")
                .or_else(|| pos(0))
                .and_then(as_name)
                .ok_or_else(|| format!("line {}: place needs a food", action.line))?;
            let vessel = named("in")
                .or_else(|| pos(1))
                .and_then(as_name)
                .ok_or_else(|| format!("line {}: place needs a vessel", action.line))?;
            cooker.place(&food_name, &vessel)
        }
        "wait" => {
            let subject = food.unwrap_or("the food");
            let v = named("until")
                .or_else(|| pos(0))
                .ok_or_else(|| format!("line {}: wait needs `until`", action.line))?;
            match quantity(v) {
                Some((val, Dim::Time)) => cooker.hold(val),
                Some((val, Dim::Temperature)) => cooker.wait_until(subject, val),
                _ => Err(format!(
                    "line {}: wait needs a temperature or a duration",
                    action.line
                )),
            }
        }
        "stir" => {
            let vessel = named("vessel")
                .or_else(|| pos(0))
                .and_then(as_name)
                .ok_or_else(|| format!("line {}: stir needs a vessel", action.line))?;
            cooker.stir(&vessel)
        }
        "rest" => {
            let food_name = named("food")
                .or_else(|| pos(0))
                .and_then(as_name)
                .unwrap_or_else(|| food.unwrap_or("the food").to_string());
            let until = named("until")
                .or_else(|| pos(1))
                .and_then(as_base)
                .ok_or_else(|| format!("line {}: rest needs a target", action.line))?;
            cooker.rest(&food_name, until)
        }
        other => Err(format!(
            "line {}: unknown action `{other}`",
            action.line
        )),
    }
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
