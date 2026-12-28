//! `dish` — the command line.
//!
//!   dish run <recipe.dish> [--driver print|sim]
//!   dish check <recipe.dish>
//!   dish test <recipe.dish>
//!   dish methods
//!   dish help

use dish_core::ast::{Recipe, Type, Value};
use dish_driver::{PrintDriver, SimDriver};
use dish_sim::Composition;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args) {
        eprintln!("dish: {e}");
        std::process::exit(1);
    }
}

fn usage() {
    println!(
        "dish — programmable recipes

usage:
  dish run  <recipe.dish> [--driver print|sim]
  dish check <recipe.dish>
  dish test <recipe.dish>
  dish methods
  dish help"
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
        "test" => run_test(args),
        other => Err(format!("unknown command `{other}` (try `dish help`)")),
    }
}

/// Parse, check, and report. Returns the recipe when it is clean.
fn load(path: &str) -> Result<Recipe, String> {
    let src = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let recipe = dish_core::parser::parse(&src).map_err(|e| format!("{path}: {e}"))?;

    let diags = dish_core::check::check(&recipe);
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
        println!("  {d}");
    }
    Ok(recipe)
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
    let recipe = load(&path)?;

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
            dish_core::interp::run(&recipe, &mut d)?;
            println!("\n  done — serve it.");
        }
        "sim" => {
            let (name, mass, class) = food_of(&recipe);
            let comp = composition_of(&recipe);
            let mut d = SimDriver::new(&name, mass, class.name(), comp);
            dish_core::interp::run(&recipe, &mut d)?;
            print_timeline(&d);
            print_sensory(&d);
        }
        other => return Err(format!("unknown driver `{other}` (print | sim)")),
    }

    Ok(())
}

/// `dish test` — run the simulation and check the recipe's own assertions.
fn run_test(args: &[String]) -> Result<(), String> {
    let path = args.get(1).ok_or("no recipe file given")?.clone();
    let recipe = load(&path)?;

    if recipe.expects.is_empty() {
        return Err(format!(
            "{path}: no expectations — add `expect(core, at_least: 54 °C)` to the recipe"
        ));
    }

    let (name, mass, class) = food_of(&recipe);
    let comp = composition_of(&recipe);
    let mut d = SimDriver::new(&name, mass, class.name(), comp);
    dish_core::interp::run(&recipe, &mut d)?;

    println!(
        "recipe `{}` — {} expectation(s)\n",
        recipe.name,
        recipe.expects.len()
    );

    let mut failed = 0usize;

    for e in &recipe.expects {
        if e.target == "safe" {
            let (ok, note) = match class.safe_temp() {
                Some(s) => (
                    d.food().core_c() + 1e-9 >= s.min_c,
                    format!(
                        "core {:.1} °C vs class minimum {:.0} °C",
                        d.food().core_c(),
                        s.min_c
                    ),
                ),
                None => (true, format!("{} has no minimum", class.name())),
            };
            if !ok {
                failed += 1;
            }
            println!("  {}  safe        {note}", mark(ok));
            continue;
        }

        let actual = match e.target.as_str() {
            "core" => d.food().core_c(),
            "surface" => d.peak_surface(),
            "browning" => d.food().browning,
            "moisture" => d.food().moisture,
            "duration" => d.duration(),
            other => match taste_of(other, &d) {
                Some(v) => v,
                None => continue,
            },
        };

        let want = match &e.value {
            Some(Value::Quantity { base, .. }) => *base,
            _ => 0.0,
        };
        let cmp = e.cmp.clone().unwrap_or_default();
        let ok = match cmp.as_str() {
            "at_least" => actual + 1e-9 >= want,
            "at_most" => actual <= want + 1e-9,
            _ => false,
        };
        if !ok {
            failed += 1;
        }

        println!(
            "  {}  {:<11} {} {:<10} actual {}",
            mark(ok),
            e.target,
            cmp,
            fmt(&e.target, want),
            fmt(&e.target, actual)
        );
    }

    if failed > 0 {
        return Err(format!("{failed} expectation(s) failed"));
    }
    println!("\n  all expectations met.");
    Ok(())
}

fn mark(ok: bool) -> &'static str {
    if ok {
        "pass"
    } else {
        "FAIL"
    }
}

fn fmt(target: &str, v: f64) -> String {
    match target {
        "core" | "surface" => format!("{v:.1} °C"),
        "duration" => format!("{:.0} s", v),
        _ => format!("{v:.2}"),
    }
}

/// The served food's name, mass and class.
fn food_of(recipe: &Recipe) -> (String, f64, Type) {
    let served = recipe.serve.clone();
    let mut found: Option<(String, f64, Type)> = None;

    for ing in &recipe.ingredients {
        if !ing.ty.is_food() {
            continue;
        }
        let mass = match &ing.init {
            Some(Value::Quantity { base, .. }) => *base,
            _ => 250.0,
        };
        if served.as_deref() == Some(ing.name.as_str()) {
            return (ing.name.clone(), mass, ing.ty);
        }
        if found.is_none() {
            found = Some((ing.name.clone(), mass, ing.ty));
        }
    }

    found.unwrap_or_else(|| (String::from("food"), 250.0, Type::Food))
}

/// Map a taste target to its computed value.
fn taste_of(target: &str, d: &SimDriver) -> Option<f64> {
    let s = d.sensory();
    Some(match target {
        "juiciness" => s.juiciness,
        "tenderness" => s.tenderness,
        "aroma" => s.aroma,
        "bitterness" => s.bitterness,
        "saltiness" => s.saltiness,
        "sourness" => s.sourness,
        "sweetness" => s.sweetness,
        "umami" => s.umami,
        "doneness" => s.doneness,
        _ => return None,
    })
}

/// Sum the declared quantities into a composition.
fn composition_of(recipe: &Recipe) -> Composition {
    let mut c = Composition::default();
    for ing in &recipe.ingredients {
        let mass = match &ing.init {
            Some(Value::Quantity { base, .. }) => *base,
            _ => 0.0,
        };
        if !ing.ty.is_food() && ing.ty != Type::Seasoning {
            continue;
        }
        c.total_g += mass;
        match ing.ty {
            Type::Seasoning => c.salt_g += mass,
            Type::Acid => c.acid_g += mass,
            Type::Sweetener => c.sugar_g += mass,
            _ => {}
        }
    }
    c
}

fn print_sensory(d: &SimDriver) {
    let s = d.sensory();
    println!("\n  taste profile  (proxies computed from state — not perception)");
    for (name, v) in s.profile() {
        let filled = (v.clamp(0.0, 1.0) * 20.0).round() as usize;
        let bar = format!("{}{}", "#".repeat(filled), ".".repeat(20 - filled));
        println!("  {:<11} {} {:.2}", name, bar, v);
    }
    println!("\n  verdict: {}", s.verdict());
}

fn print_methods() {
    println!("\n  {:<12} {:<13} {:<12} {}", "technique", "family", "heat", "max");
    println!("  {:-<12} {:-<13} {:-<12} {:-<5}", "", "", "", "");
    for t in dish_core::methods::TECHNIQUES {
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
        food.core_c(),
        food.surface_c(),
        food.browning,
        food.moisture
    );
    println!(
        "  slab: {:.1} mm thick over {:.0} cm², {} nodes",
        food.thickness_m * 1000.0,
        food.area_m2 * 10_000.0,
        food.nodes.len()
    );
}
