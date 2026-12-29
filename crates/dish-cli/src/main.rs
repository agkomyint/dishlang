//! `dish` — the command line.
//!
//!   dish run <recipe.dish> [--driver print|sim]
//!   dish check <recipe.dish>
//!   dish test <recipe.dish>
//!   dish methods
//!   dish help

use dish_core::ast::{ObsKind, Recipe, Type, Value};
use dish_driver::{PrintDriver, ProseDriver, SimDriver};
use dish_sim::{Composition, Sensory};

fn main() {
    // A project can supply its own pantry; the embedded one is the default.
    if let Ok(path) = std::env::var("DISH_PANTRY") {
        if let Err(e) = dish_core::pantry::load(&path) {
            eprintln!("dish: {e}");
            std::process::exit(1);
        }
    }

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
  dish menu <a.dish> <b.dish> ...
  dish render <recipe.dish> [--format html|md] [--out <path>]
  dish plan   <a.dish> ... [--times N]
  dish evaluate <recipe.dish>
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
        "menu" => run_menu(args),
        "render" => run_render(args),
        "plan" => run_plan(args),
        "evaluate" => run_evaluate(args),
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
    let mut drifted = 0usize;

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
            "danger_zone" => d.danger_zone_seconds(),
            "abv" => d.abv(),
            other => match taste_of(other, &d) {
                Some(v) => v,
                None => continue,
            },
        };

        let want = match &e.value {
            Some(Value::Quantity { base, .. }) => *base,
            _ => 0.0,
        };

        match e.kind {
            ObsKind::Assert => {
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
                    "  {}  {:<11} {:<8} {:<10} actual {}",
                    mark(ok),
                    e.target,
                    cmp,
                    fmt(&e.target, want),
                    fmt(&e.target, actual)
                );
            }
            ObsKind::Predict => {
                let delta = actual - want;
                let tol = (want.abs() * 0.10).max(1e-6);
                let ok = delta.abs() <= tol;
                if !ok {
                    drifted += 1;
                }
                println!(
                    "  {}  {:<11} predict  {:<10} model {}  (Δ {})",
                    mark(ok),
                    e.target,
                    fmt(&e.target, want),
                    fmt(&e.target, actual),
                    signed(&e.target, delta)
                );
            }
            ObsKind::Measure => {
                let error = actual - want;
                println!(
                    "  --   {:<11} measured {:<10} model {}  (model error {})",
                    e.target,
                    fmt(&e.target, want),
                    fmt(&e.target, actual),
                    signed(&e.target, error)
                );
            }
        }
    }

    // Safety is computed from the simulated temperature history, not looked up.
    for r in d.safety() {
        let ok = r.pass();
        if !ok {
            failed += 1;
        }
        println!(
            "  {}  {:<11} {:<10} achieved {:.1} log, target {:.1}",
            mark(ok),
            "safety",
            r.name,
            r.achieved,
            r.target
        );
    }

    if drifted > 0 {
        println!("\n  {drifted} prediction(s) drifted — the recipe or the model changed.");
    }
    if failed > 0 {
        return Err(format!("{failed} expectation(s) failed"));
    }
    println!("\n  all expectations met.");
    Ok(())
}

fn bar(label: &str, v: f64) {
    let filled = (v.clamp(0.0, 1.0) * 20.0).round() as usize;
    println!(
        "  {:<11} {}{} {:.2}",
        label,
        "#".repeat(filled),
        ".".repeat(20 - filled),
        v
    );
}

/// `dish menu a.dish b.dish …` — combine dishes and check the balance.
fn run_menu(args: &[String]) -> Result<(), String> {
    let paths: Vec<String> = args[1..].to_vec();
    if paths.len() < 2 {
        return Err("menu needs at least two recipe files".into());
    }

    let mut total = Composition::default();
    let mut rows: Vec<(String, Composition, f64)> = Vec::new();

    for p in &paths {
        let recipe = load(p)?;
        let (name, mass, class) = food_of(&recipe);
        let comp = composition_of(&recipe);
        let mut d = SimDriver::new(&name, mass, class.name(), comp);
        dish_core::interp::run(&recipe, &mut d)?;
        let s = d.sensory();

        total.total_g += comp.total_g;
        total.salt_g += comp.salt_g;
        total.acid_g += comp.acid_g;
        total.sugar_g += comp.sugar_g;
        total.fat_g += comp.fat_g;
        total.umami += comp.umami;

        rows.push((recipe.name.clone(), comp, s.aroma));
    }

    println!(
        "\n  menu — {} dishes, {:.0} g total\n",
        rows.len(),
        total.total_g
    );
    println!(
        "  {:<16} {:>7} {:>7} {:>7} {:>7} {:>7}",
        "dish", "mass", "salt%", "acid%", "fat%", "umami"
    );
    println!(
        "  {:-<16} {:->7} {:->7} {:->7} {:->7} {:->7}",
        "", "", "", "", "", ""
    );
    for (name, c, _) in &rows {
        let t = c.total_g.max(1.0);
        println!(
            "  {:<16} {:>6.0}g {:>7.2} {:>7.2} {:>7.2} {:>7.1}",
            name,
            c.total_g,
            c.salt_g / t * 100.0,
            c.acid_g / t * 100.0,
            c.fat_g / t * 100.0,
            c.umami / t * 100.0
        );
    }

    let t = total.total_g.max(1.0);
    let salt = total.salt_g / t * 100.0;
    let acid = total.acid_g / t * 100.0;
    let sugar = total.sugar_g / t * 100.0;
    let fat = total.fat_g / t * 100.0;
    let umami = total.umami / t * 100.0;
    let aroma = rows.iter().map(|r| r.2).sum::<f64>() / rows.len() as f64;

    println!("\n  combined profile");
    bar("saltiness", (salt / 1.5).clamp(0.0, 1.0));
    bar("sourness", (acid / 0.8).clamp(0.0, 1.0));
    bar("sweetness", (sugar / 8.0).clamp(0.0, 1.0));
    bar("richness", (fat / 25.0).clamp(0.0, 1.0));
    bar("umami", (umami / 8.0).clamp(0.0, 1.0));
    bar("aroma", aroma);

    println!("\n  balance");
    let mut notes: Vec<&str> = Vec::new();
    if salt < 0.5 {
        notes.push("under-seasoned — the menu is below 0.5 % salt");
    }
    if salt > 2.0 {
        notes.push("too salty — above 2.0 % salt");
    }
    if fat > 10.0 && acid < 0.3 {
        notes.push("rich but no acid — fat needs cutting");
    }
    if sugar > 6.0 && acid < 0.4 {
        notes.push("cloying — sugar needs acid");
    }
    if umami < 0.5 && fat > 8.0 {
        notes.push("flat — rich food needs umami");
    }
    if acid > 1.2 {
        notes.push("very sour — check that the acid is intentional");
    }
    if acid < 0.15 {
        notes.push("almost no acid — a squeeze of lemon or a splash of vinegar would lift this");
    }
    if notes.is_empty() {
        notes.push("balanced: salt, acid, fat and umami are all in range");
    }
    for n in notes {
        println!("    - {n}");
    }

    Ok(())
}

const RECIPE_CSS: &str = r#"
:root{--ink:#1d1a17;--dim:#6b6259;--line:#e4ded4;--accent:#b4552a;--bg:#fdfbf7}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--ink);font-family:Georgia,"Iowan Old Style",serif;line-height:1.66;font-size:17px}
.page{max-width:44rem;margin:0 auto;padding:4rem 1.5rem 6rem}
h1{font-size:2.4rem;line-height:1.08;margin:0 0 .5rem;letter-spacing:-.02em}
.meta{color:var(--dim);font-style:italic;margin:0 0 2.6rem}
h2{font-size:.75rem;letter-spacing:.18em;text-transform:uppercase;color:var(--accent);
border-bottom:1px solid var(--line);padding-bottom:.45rem;margin:2.6rem 0 1rem;
font-family:ui-sans-serif,system-ui,sans-serif;font-weight:600}
ul.ing{margin:0;padding:0;list-style:none;columns:2;column-gap:2.2rem}
ul.ing li{padding:.22rem 0;break-inside:avoid}
ol.method{padding-left:1.15rem;margin:0}
ol.method li{margin-bottom:.95rem}
code{font-family:ui-monospace,Consolas,monospace;font-size:.84em;background:#f2ece2;padding:.05em .35em;border-radius:3px}
.note{border-left:3px solid var(--accent);padding:.55rem 0 .55rem 1rem;color:var(--dim);font-size:.95rem;margin:0}
.taste{font-family:ui-monospace,Consolas,monospace;font-size:.78rem;color:var(--dim)}
.taste div{display:flex;gap:.7rem;align-items:baseline;line-height:1.7}
.taste b{display:inline-block;width:6.6rem;font-weight:400;color:var(--ink)}
footer{margin-top:4rem;padding-top:1rem;border-top:1px solid var(--line);color:var(--dim);
font-size:.72rem;font-family:ui-sans-serif,system-ui,sans-serif;line-height:1.6}
@media print{body{background:#fff;font-size:11pt}.page{padding:0;max-width:none}}
"#;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// "SearSteak" → "Sear Steak"
fn title_case(name: &str) -> String {
    let mut out = String::new();
    for (i, ch) in name.chars().enumerate() {
        if i > 0 && ch.is_uppercase() {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

fn strip_num(s: &str) -> &str {
    match s.find(". ") {
        Some(i) => &s[i + 2..],
        None => s,
    }
}

fn qty_display(v: &Value) -> Option<String> {
    match v {
        Value::Quantity { value, unit, .. } if !unit.is_empty() => {
            Some(format!("{} {}", fmt_num(*value), unit))
        }
        _ => None,
    }
}

fn fmt_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 {
        format!("{:.0}", v)
    } else {
        format!("{}", v)
    }
}

fn ingredient_lines(recipe: &Recipe) -> Vec<String> {
    let mut out = Vec::new();
    for ing in &recipe.ingredients {
        if !ing.ty.is_food() && ing.ty != Type::Seasoning {
            continue;
        }
        let name = ing.name.replace('_', " ");
        match ing.init.as_ref().and_then(qty_display) {
            Some(q) => out.push(format!("{q} {name}")),
            None => out.push(name),
        }
    }
    out
}

fn equipment_lines(recipe: &Recipe) -> Vec<String> {
    let mut out = Vec::new();
    for ing in &recipe.ingredients {
        if ing.ty != Type::Vessel {
            continue;
        }
        let name = ing.name.replace('_', " ");
        if ing.tags.is_empty() {
            out.push(name);
        } else {
            let caps: Vec<&str> = ing.tags.iter().map(|t| t.name.as_str()).collect();
            out.push(format!("{name} ({})", caps.join(", ")));
        }
    }
    out
}

fn taste_rows(s: &Sensory) -> Vec<(&'static str, f64)> {
    s.profile()
}

fn render_html(
    recipe: &Recipe,
    steps: &[String],
    ings: &[String],
    equip: &[String],
    taste: &Sensory,
    minutes: f64,
    mass_g: f64,
    safety: Option<&str>,
    source: &str,
) -> String {
    let title = title_case(&recipe.name);
    let mut h = String::new();
    h.push_str("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">");
    h.push_str("<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">");
    h.push_str(&format!("<title>{}</title>", esc(&title)));
    h.push_str("<style>");
    h.push_str(RECIPE_CSS);
    h.push_str("</style></head><body><div class=\"page\">");
    h.push_str(&format!("<h1>{}</h1>", esc(&title)));
    h.push_str(&format!(
        "<p class=\"meta\">About {:.0} minutes · makes {:.0} g</p>",
        minutes, mass_g
    ));

    h.push_str("<h2>Ingredients</h2><ul class=\"ing\">");
    for i in ings {
        h.push_str(&format!("<li>{}</li>", esc(i)));
    }
    h.push_str("</ul>");

    if !equip.is_empty() {
        h.push_str("<h2>Equipment</h2><ul class=\"ing\">");
        for e in equip {
            h.push_str(&format!("<li>{}</li>", esc(e)));
        }
        h.push_str("</ul>");
    }

    h.push_str("<h2>Method</h2><ol class=\"method\">");
    for s in steps {
        h.push_str(&format!("<li>{}</li>", esc(strip_num(s))));
    }
    h.push_str("</ol>");

    if let Some(note) = safety {
        h.push_str(&format!("<h2>Safety</h2><p class=\"note\">{}</p>", esc(note)));
    }

    h.push_str("<h2>Taste</h2><div class=\"taste\">");
    for (name, v) in taste_rows(taste) {
        let filled = (v.clamp(0.0, 1.0) * 20.0).round() as usize;
        h.push_str(&format!(
            "<div><b>{}</b><span>{}{}</span><span>{:.2}</span></div>",
            name,
            "█".repeat(filled),
            "░".repeat(20 - filled),
            v
        ));
    }
    h.push_str("</div>");

    h.push_str(&format!(
        "<footer>Generated from <code>{}</code> by Dish. \
         The recipe file is the source of truth; this page is one rendering of it.</footer>",
        esc(source)
    ));
    h.push_str("</div></body></html>");
    h
}

fn render_md(
    recipe: &Recipe,
    steps: &[String],
    ings: &[String],
    equip: &[String],
    taste: &Sensory,
    minutes: f64,
    mass_g: f64,
    safety: Option<&str>,
    source: &str,
) -> String {
    let mut m = String::new();
    m.push_str(&format!("# {}\n\n", title_case(&recipe.name)));
    m.push_str(&format!("*About {:.0} minutes · makes {:.0} g*\n\n", minutes, mass_g));

    m.push_str("## Ingredients\n\n");
    for i in ings {
        m.push_str(&format!("- {i}\n"));
    }
    m.push('\n');

    if !equip.is_empty() {
        m.push_str("## Equipment\n\n");
        for e in equip {
            m.push_str(&format!("- {e}\n"));
        }
        m.push('\n');
    }

    m.push_str("## Method\n\n");
    for (i, s) in steps.iter().enumerate() {
        m.push_str(&format!("{}. {}\n", i + 1, strip_num(s)));
    }
    m.push('\n');

    if let Some(note) = safety {
        m.push_str("## Safety\n\n");
        m.push_str(&format!("> {note}\n\n"));
    }

    m.push_str("## Taste\n\n```\n");
    for (name, v) in taste_rows(taste) {
        let filled = (v.clamp(0.0, 1.0) * 20.0).round() as usize;
        m.push_str(&format!(
            "{:<11} {}{} {:.2}\n",
            name,
            "#".repeat(filled),
            ".".repeat(20 - filled),
            v
        ));
    }
    m.push_str("```\n\n");
    m.push_str(&format!(
        "---\n\nGenerated from `{source}` by Dish.\n"
    ));
    m
}

/// `dish render <recipe.dish> [--format html|md] [--out <path>]`
fn run_render(args: &[String]) -> Result<(), String> {
    let mut path: Option<String> = None;
    let mut format = String::from("html");
    let mut out: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--format" => {
                i += 1;
                format = args
                    .get(i)
                    .ok_or("`--format` needs a value (html or md)")?
                    .clone();
            }
            "--out" => {
                i += 1;
                out = Some(args.get(i).ok_or("`--out` needs a path")?.clone());
            }
            other => path = Some(other.to_string()),
        }
        i += 1;
    }

    let path = path.ok_or("no recipe file given")?;
    let recipe = load(&path)?;

    let mut printer = ProseDriver::new();
    dish_core::interp::run(&recipe, &mut printer)?;
    let steps = printer.steps().to_vec();

    let (name, mass, class) = food_of(&recipe);
    let comp = composition_of(&recipe);
    let mut sim = SimDriver::new(&name, mass, class.name(), comp);
    dish_core::interp::run(&recipe, &mut sim)?;

    let safety = class.safe_temp().map(|s| {
        format!(
            "Core temperature {:.0} °C. {}",
            s.min_c,
            s.note
        )
    });

    let ings = ingredient_lines(&recipe);
    let equip = equipment_lines(&recipe);
    let minutes = sim.duration() / 60.0;

    let body = match format.as_str() {
        "md" | "markdown" => render_md(
            &recipe,
            &steps,
            &ings,
            &equip,
            &sim.sensory(),
            minutes,
            mass,
            safety.as_deref(),
            &path,
        ),
        "html" => render_html(
            &recipe,
            &steps,
            &ings,
            &equip,
            &sim.sensory(),
            minutes,
            mass,
            safety.as_deref(),
            &path,
        ),
        other => return Err(format!("unknown format `{other}` (html | md)")),
    };

    let target = out.unwrap_or_else(|| {
        let stem = std::path::Path::new(&path)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "recipe".to_string());
        format!("{stem}.{}", if format == "html" { "html" } else { "md" })
    });

    std::fs::write(&target, body).map_err(|e| format!("cannot write {target}: {e}"))?;
    println!("wrote {target}");
    Ok(())
}

/// `dish plan <a.dish> … [--times N]` — what a service actually consumes.
fn run_plan(args: &[String]) -> Result<(), String> {
    use std::collections::BTreeMap;

    let mut paths: Vec<String> = Vec::new();
    let mut times = 1.0_f64;
    let mut covers: Option<f64> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--times" => {
                i += 1;
                times = args
                    .get(i)
                    .ok_or("`--times` needs a number")?
                    .parse::<f64>()
                    .map_err(|_| "`--times` needs a number")?;
            }
            "--covers" => {
                i += 1;
                covers = Some(
                    args.get(i)
                        .ok_or("`--covers` needs a number")?
                        .parse::<f64>()
                        .map_err(|_| "`--covers` needs a number")?,
                );
            }
            other => paths.push(other.to_string()),
        }
        i += 1;
    }
    if paths.is_empty() {
        return Err("plan needs at least one recipe file".into());
    }

    let mut demand: BTreeMap<String, (f64, dish_core::unit::Dim)> = BTreeMap::new();
    let mut servings = 0.0_f64;

    for p in &paths {
        let recipe = load(p)?;
        let mult = match covers {
            Some(c) => c / recipe.serves.unwrap_or(1.0),
            None => times,
        };
        servings += recipe.serves.unwrap_or(1.0) * mult;

        for ing in &recipe.ingredients {
            if !ing.ty.is_food() && ing.ty != Type::Seasoning {
                continue;
            }
            if let Some(Value::Quantity { base, dim, .. }) = &ing.init {
                let e = demand.entry(ing.name.clone()).or_insert((0.0, *dim));
                e.0 += base * mult;
            }
        }
    }

    let scale = match covers {
        Some(c) => format!("{c:.0} covers"),
        None => format!("×{times:.0}"),
    };
    println!("\n  demand — {} recipe(s), {scale}\n", paths.len());
    let _ = servings;
    println!("  {:<20} {:>12}", "item", "quantity");
    println!("  {:-<20} {:->12}", "", "");
    for (name, (qty, dim)) in &demand {
        println!("  {:<20} {:>12}", name.replace('_', " "), human_qty(*qty, *dim));
    }
    println!("\n  {} line(s) to procure.", demand.len());
    Ok(())
}

fn human_qty(base: f64, dim: dish_core::unit::Dim) -> String {
    use dish_core::unit::Dim;
    match dim {
        Dim::Mass => {
            if base >= 1000.0 {
                format!("{:.2} kg", base / 1000.0)
            } else {
                format!("{base:.0} g")
            }
        }
        Dim::Volume => {
            if base >= 1000.0 {
                format!("{:.2} l", base / 1000.0)
            } else {
                format!("{base:.0} ml")
            }
        }
        _ => format!("{base:.2}"),
    }
}

fn signed(target: &str, v: f64) -> String {
    let sign = if v >= 0.0 { "+" } else { "-" };
    let a = v.abs();
    match target {
        "core" | "surface" => format!("{sign}{a:.1} °C"),
        "duration" | "danger_zone" => format!("{sign}{a:.0} s"),
        "abv" => format!("{sign}{a:.1} %"),
        _ => format!("{sign}{a:.2}"),
    }
}

/// `dish evaluate <recipe.dish>` — what is weak, and what would fix it.
fn run_evaluate(args: &[String]) -> Result<(), String> {
    let path = args.get(1).ok_or("no recipe file given")?.clone();
    let recipe = load(&path)?;

    let (name, mass, class) = food_of(&recipe);
    let comp = composition_of(&recipe);
    let mut d = SimDriver::new(&name, mass, class.name(), comp);
    dish_core::interp::run(&recipe, &mut d)?;
    let s = d.sensory();

    println!("\n  evaluation — {}\n", recipe.name);

    // Not every dimension is "higher is better". Bitterness is the opposite, and
    // salt/sour/sweet are balance axes judged by `dish menu`, not by a threshold.
    let better_high = [
        "juiciness",
        "tenderness",
        "aroma",
        "umami",
        "richness",
        "smoothness",
        "doneness",
    ];

    let mut weak = 0usize;
    for (dim, v) in s.profile() {
        if dim == "bitterness" {
            let verdict = if v > 0.50 { "CRITICAL" } else { "GOOD" };
            println!("  {:<11} {:.2}  {verdict}  (lower is better)", dim, v);
            continue;
        }

        if !better_high.contains(&dim) {
            println!("  {:<11} {:.2}  balance", dim, v);
            continue;
        }

        let verdict = if v < 0.15 {
            "CRITICAL"
        } else if v < 0.35 {
            "LOW"
        } else if v < 0.60 {
            "OK"
        } else {
            "GOOD"
        };
        println!("  {:<11} {:.2}  {verdict}", dim, v);

        if v < 0.35 {
            weak += 1;
            let sug = suggestions(dim, &recipe);
            if !sug.is_empty() {
                println!("              try: {}", sug.join(", "));
            }
        }
    }

    println!(
        "\n  {weak} dimension(s) below 0.35. These are model predictions, not measurements."
    );
    println!("  Record a real cook with `measure(target, value: …)` to test the model.");
    Ok(())
}

/// Heuristic suggestions: pantry items strong in a weak dimension that the recipe
/// does not already use. Not an optimiser — an uncalibrated model should not be
/// optimised against.
fn suggestions(dim: &str, recipe: &Recipe) -> Vec<String> {
    let present: Vec<String> = recipe
        .ingredients
        .iter()
        .map(|i| i.name.to_lowercase())
        .collect();

    let mut scored: Vec<(&str, f64)> = Vec::new();
    for item in dish_core::pantry::all() {
        if present.iter().any(|p| p == item.name) {
            continue;
        }
        let score = match dim {
            "aroma" => dish_core::pantry::aroma(item.name),
            "umami" => item.umami,
            "saltiness" => item.salt_g,
            "sourness" => item.acid_g,
            "sweetness" => item.sugar_g,
            "richness" => item.fat_g,
            _ => 0.0,
        };
        if score > 0.0 {
            scored.push((item.name, score));
        }
    }
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    scored
        .iter()
        .take(3)
        .map(|(n, _)| n.replace('_', " "))
        .collect()
}

fn mark(ok: bool) -> &'static str {    if ok {
        "pass"
    } else {
        "FAIL"
    }
}

fn fmt(target: &str, v: f64) -> String {
    match target {
        "core" | "surface" => format!("{v:.1} °C"),
        "duration" | "danger_zone" => format!("{:.0} s", v),
        "abv" => format!("{v:.1} %"),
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
        "richness" => s.richness,
        "smoothness" => s.smoothness,
        "doneness" => s.doneness,
        _ => return None,
    })
}

/// Sum the declared quantities into a composition, using the pantry where it
/// knows an ingredient and falling back to the class where it does not.
fn composition_of(recipe: &Recipe) -> Composition {
    let mut c = Composition::default();

    for ing in &recipe.ingredients {
        let mass = match &ing.init {
            Some(Value::Quantity { base, .. }) => *base,
            _ => 0.0,
        };
        if mass <= 0.0 {
            continue;
        }
        if !ing.ty.is_food() && ing.ty != Type::Seasoning {
            continue;
        }
        c.total_g += mass;

        let (salt, acid, sugar, umami, fat) = match dish_core::pantry::lookup(&ing.name) {
            Some(item) => (
                item.salt_g,
                item.acid_g,
                item.sugar_g,
                item.umami,
                item.fat_g,
            ),
            None => dish_core::pantry::class_defaults(ing.ty),
        };

        let k = mass / 100.0;
        c.salt_g += salt * k;
        c.acid_g += acid * k;
        c.sugar_g += sugar * k;
        c.fat_g += fat * k;
        c.umami += umami * k;
        c.aroma += dish_core::pantry::aroma(&ing.name) * k;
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
