//! `chef` — the command line.
//!
//!   chef run <recipe.chef> [--driver print|sim]
//!   chef check <recipe.chef>
//!   chef methods
//!   chef help

use chef_core::ast::{Recipe, Value};
use chef_driver::{PrintDriver, SimDriver};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args) {
        eprintln!("chef: {e}");
        std::process::exit(1);
    }
}

fn usage() {
    println!(
        "chef — programmable recipes

usage:
  chef run <recipe.chef> [--driver print|sim]
  chef check <recipe.chef>
  chef methods
  chef help"
    );
}

fn run(args: &[String]) -> Result<(), String> {
    let Some(cmd) = args.first() else {
        usage();
        return Ok(());
    };

    match cmd.as_str() {
        "help" | "--help" | "-h" => {
            usage();
            Ok(())
        }
        "methods" => {
            print_methods();
            Ok(())
        }
        "run" => run_recipe(args, true),
        "check" => run_recipe(args, false),
        other => Err(format!("unknown command `{other}` (try `chef help`)")),
    }
}

fn run_recipe(args: &[String], execute: bool) -> Result<(), String> {
    let mut path: Option<String> = None;
    let mut driver = String::from("print");

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--driver" => {
                i += 1;
                driver = args
                    .get(i)
                    .ok_or("`--driver` needs a value (print or sim)")?
                    .clone();
            }
            other => path = Some(other.to_string()),
        }
        i += 1;
    }

    let path = path.ok_or("no recipe file given")?;
    let src = std::fs::read_to_string(&path).map_err(|e| format!("cannot read {path}: {e}"))?;

    let recipe = chef_core::parser::parse(&src).map_err(|e| format!("{path}: {e}"))?;

    let diags = chef_core::check::check(&recipe);
    let errors = diags.iter().filter(|d| d.is_error()).count();
    if errors > 0 {
        let mut msg = format!("{path}: {errors} problem(s)\n");
        for d in &diags {
            msg.push_str("  ");
            msg.push_str(&d.to_string());
            msg.push('\n');
        }
        return Err(msg.trim_end().to_string());
    }
    for d in &diags {
        println!("  {}", d);
    }

    println!(
        "recipe `{}` — {} ingredient(s), {} step(s)",
        recipe.name,
        recipe.ingredients.len(),
        recipe.steps.len()
    );

    if !execute {
        println!("  checks passed.");
        return Ok(());
    }

    match driver.as_str() {
        "print" => {
            let mut d = PrintDriver::new();
            chef_core::interp::run(&recipe, &mut d)?;
            println!("\n  done — serve it.");
        }
        "sim" => {
            let (name, mass) = food_of(&recipe);
            let mut d = SimDriver::new(&name, mass);
            chef_core::interp::run(&recipe, &mut d)?;
            print_timeline(&d);
        }
        other => return Err(format!("unknown driver `{other}` (print | sim)")),
    }

    Ok(())
}

/// Find the served food's name and mass, defaulting to 250 g.
fn food_of(recipe: &Recipe) -> (String, f64) {
    let served = recipe.serve.clone();
    let mut name = String::from("food");
    let mut mass = 250.0;

    for ing in &recipe.ingredients {
        if !ing.ty.is_food() {
            continue;
        }
        let is_served = served.as_deref() == Some(ing.name.as_str());
        if is_served || name == "food" {
            name = ing.name.clone();
            if let Some(Value::Quantity { base, .. }) = &ing.init {
                mass = *base;
            }
            if is_served {
                break;
            }
        }
    }

    (name, mass)
}

fn print_methods() {
    println!("\n  {:<12} {:<13} {:<12} {}", "technique", "family", "heat", "max");
    println!("  {:-<12} {:-<13} {:-<12} {:-<5}", "", "", "", "");
    for t in chef_core::methods::TECHNIQUES {
        println!(
            "  {:<12} {:<13} {:<12} {:.0} °C",
            t.name,
            format!("{:?}", t.family),
            format!("{:?}", t.transfer),
            t.medium_max_c
        );
        println!("      {}", t.note);
        println!("      expands to: {}", t.primitives);
    }
    println!("\n  Moist heat cannot brown: water caps at 100 °C and Maillard needs ~140 °C.");
}

fn print_timeline(d: &SimDriver) {
    println!("\n  simulation timeline");
    println!(
        "  {:>7}  {:>6}  {:>8}  {:>7}  {:>9}  {:>7}",
        "time", "pan", "surface", "core", "browning", "moisture"
    );
    println!(
        "  {:>7}  {:>6}  {:>8}  {:>7}  {:>9}  {:>7}",
        "------", "-----", "-------", "------", "--------", "--------"
    );

    for s in d.timeline() {
        println!(
            "  {:>6.0}s  {:>5.0}°  {:>7.0}°  {:>6.1}°  {:>9.2}  {:>8.2}",
            s.t_s, s.pan_c, s.surface_c, s.core_c, s.browning, s.moisture
        );
    }

    let food = d.food();
    println!(
        "\n  final: core {:.1} °C, surface {:.1} °C, browning {:.2}, moisture {:.2}",
        food.core_c, food.surface_c, food.browning, food.moisture
    );
}
