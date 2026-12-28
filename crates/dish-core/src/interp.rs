//! The interpreter.
//!
//! Walks the checked recipe, expands each action into primitives, and applies
//! them to a [`Cooker`]. This is the "interpreted" half: edit a `.dish` file,
//! re-run it, no build.

use crate::ast::{Recipe, Type};
use crate::effect::Cooker;
use crate::expand::{expand, Prim};

pub fn run(recipe: &Recipe, cooker: &mut dyn Cooker) -> Result<(), String> {
    let food = recipe
        .ingredients
        .iter()
        .find(|i| i.ty.is_food())
        .map(|i| i.name.clone());

    for step in &recipe.steps {
        for action in &step.actions {
            let prims = expand(action)?;
            for prim in prims {
                apply(&prim, food.as_deref(), cooker)?;
            }
        }
    }
    Ok(())
}

fn apply(prim: &Prim, default_food: Option<&str>, cooker: &mut dyn Cooker) -> Result<(), String> {
    match prim {
        Prim::Heat {
            vessel,
            power_w,
            until_surface_c,
        } => cooker.heat(vessel, *power_w, *until_surface_c),
        Prim::HoldAt {
            vessel,
            at_c,
            seconds,
        } => cooker.hold_at(vessel, *at_c, *seconds),
        Prim::Place { food, vessel } => cooker.place(food, vessel),
        Prim::Remove { food, vessel } => cooker.remove(food, vessel),
        Prim::WaitTemp { target_c } => {
            cooker.wait_temp(default_food.unwrap_or("the food"), *target_c)
        }
        Prim::WaitTime { seconds } => cooker.wait_time(*seconds),
        Prim::Stir { vessel } => cooker.stir(vessel),
        Prim::Blend { food } => cooker.blend(food),
        Prim::Dry { food } => cooker.dry(food),
        Prim::Temper { food, to_c } => cooker.temper(food, *to_c),
        Prim::Chop { food, factor } => cooker.chop(food, *factor),
        Prim::Fry {
            vessel,
            at_c,
            seconds,
        } => cooker.fry(vessel, *at_c, *seconds),
        Prim::Mash { at_c, seconds } => cooker.mash(*at_c, *seconds),
        Prim::Ferment { at_c, seconds } => cooker.ferment(*at_c, *seconds),
        Prim::Press { food } => cooker.press(food),
        Prim::Rest { food, until_c } => cooker.rest(food, *until_c),
        Prim::Cool { food, to_c } => cooker.cool(food, *to_c),
        Prim::Season { food, with } => cooker.season(food, with),
        Prim::Combine { food, vessel } => cooker.combine(food, vessel),
        Prim::Request { item, qty, unit } => cooker.request(item, *qty, unit),
    }
}

/// The name of the ingredient that gets served, if any.
pub fn served(recipe: &Recipe) -> Option<&str> {
    recipe.serve.as_deref()
}

/// Convenience for the CLI: the class of the served ingredient.
pub fn served_class(recipe: &Recipe) -> Option<Type> {
    let name = recipe.serve.as_deref()?;
    recipe
        .ingredients
        .iter()
        .find(|i| i.name == name)
        .map(|i| i.ty)
}
