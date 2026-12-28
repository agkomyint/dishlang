//! The checker is the whole point of the language. These tests are the spec.

use dish_core::check::{check, Diagnostic};
use dish_core::parser::parse;

fn diags(src: &str) -> Vec<Diagnostic> {
    let recipe = parse(src).expect("should parse");
    check(&recipe)
}

fn errors(src: &str) -> Vec<String> {
    diags(src)
        .into_iter()
        .filter(|d| d.is_error())
        .map(|d| d.msg)
        .collect()
}

fn warnings(src: &str) -> Vec<String> {
    diags(src)
        .into_iter()
        .filter(|d| !d.is_error())
        .map(|d| d.msg)
        .collect()
}

// ---------------------------------------------------------------- units ----

#[test]
fn a_temperature_is_not_a_power() {
    let e = errors(
        r#"
        recipe Bad {
          ingredient pan: Vessel [conduction]
          step go {
            heat(pan, power: 20 °C, until: 180 °C)
          }
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("expects Power but got Temperature"), "{e:?}");
}

#[test]
fn a_mass_is_not_a_temperature() {
    let e = errors(
        r#"
        recipe Bad {
          ingredient steak: Meat = 250 g
          step go {
            rest(steak, until: 250 g)
          }
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("expects Temperature but got Mass"), "{e:?}");
}

#[test]
fn units_convert_to_base() {
    let recipe = parse(
        r#"
        recipe Units {
          ingredient pan: Vessel [conduction]
          step go {
            heat(pan, power: 1.2 kW, until: 180 °C)
          }
        }
    "#,
    )
    .expect("should parse");

    let action = &recipe.steps[0].actions[0];
    let mut power = None;
    for arg in &action.args {
        if let dish_core::ast::Arg::Named(name, v) = arg {
            if name == "power" {
                if let dish_core::ast::Value::Quantity { base, .. } = v {
                    power = Some(*base);
                }
            }
        }
    }
    assert_eq!(power, Some(1200.0), "1.2 kW should be 1200 W in base units");
}

// ---------------------------------------------------------------- shape ----

#[test]
fn unknown_actions_are_rejected() {
    let e = errors(
        r#"
        recipe Bad {
          ingredient pan: Vessel [conduction]
          step go {
            microwave(pan)
          }
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("unknown action `microwave`"), "{e:?}");
}

#[test]
fn missing_arguments_are_reported() {
    let e = errors(
        r#"
        recipe Bad {
          ingredient pan: Vessel [conduction]
          step go {
            heat(pan)
          }
        }
    "#,
    );
    assert_eq!(e.len(), 2, "{e:?}");
    assert!(e.iter().any(|m| m.contains("missing `power`")), "{e:?}");
    assert!(e.iter().any(|m| m.contains("missing `until`")), "{e:?}");
}

#[test]
fn undeclared_names_are_caught() {
    let e = errors(
        r#"
        recipe Bad {
          ingredient pan: Vessel [conduction]
          step go {
            heat(wok, power: 1.2 kW, until: 180 °C)
          }
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("cannot resolve `vessel`"), "{e:?}");
}

#[test]
fn only_food_can_be_served() {
    let e = errors(
        r#"
        recipe Bad {
          ingredient pan: Vessel [conduction]
          serve pan
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("only food can be served"), "{e:?}");
}

// --------------------------------------------------------------- safety ----

#[test]
fn undercooked_poultry_is_an_error() {
    let e = errors(
        r#"
        recipe Bad {
          ingredient chicken: Poultry = 900 g
          ingredient pan: Vessel [conduction]
          step go {
            heat(pan, power: 1.2 kW, until: 200 °C)
            place(chicken, in: pan)
            wait(until: 60 °C)
          }
          serve chicken
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("must reach 74 °C"), "{e:?}");
    assert!(e[0].contains("USDA"), "{e:?}");
}

#[test]
fn poultry_at_74_is_accepted() {
    let e = errors(
        r#"
        recipe Good {
          ingredient chicken: Poultry = 900 g
          ingredient oven: Vessel [temperature_control]
          step go {
            place(chicken, in: oven)
            hold_at(oven, at: 200 °C, for: 45 min)
            wait(until: 74 °C)
          }
          serve chicken
        }
    "#,
    );
    assert!(e.is_empty(), "{e:?}");
}

#[test]
fn serving_raw_food_is_a_warning_not_an_error() {
    let e = errors(
        r#"
        recipe Salad {
          ingredient leaves: Vegetable = 100 g
          serve leaves
        }
    "#,
    );
    assert!(e.is_empty(), "{e:?}");
    let w = warnings(
        r#"
        recipe Salad {
          ingredient leaves: Vegetable = 100 g
          serve leaves
        }
    "#,
    );
    assert!(w.iter().any(|m| m.contains("served raw")), "{w:?}");
}

#[test]
fn poultry_served_without_any_heat_is_an_error() {
    let e = errors(
        r#"
        recipe Bad {
          ingredient chicken: Poultry = 900 g
          serve chicken
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("without being cooked"), "{e:?}");
}

#[test]
fn medium_rare_steak_warns_but_compiles() {
    let e = errors(
        r#"
        recipe Steak {
          ingredient steak: Meat = 250 g
          ingredient pan: Vessel [conduction]
          step go {
            heat(pan, power: 1.2 kW, until: 180 °C)
            place(steak, in: pan)
            wait(until: 54 °C)
            rest(steak, until: 57 °C)
          }
          serve steak
        }
    "#,
    );
    assert!(e.is_empty(), "{e:?}");

    let w = warnings(
        r#"
        recipe Steak {
          ingredient steak: Meat = 250 g
          ingredient pan: Vessel [conduction]
          step go {
            heat(pan, power: 1.2 kW, until: 180 °C)
            place(steak, in: pan)
            wait(until: 54 °C)
            rest(steak, until: 57 °C)
          }
          serve steak
        }
    "#,
    );
    assert!(!w.is_empty(), "a medium-rare steak should warn");
    assert!(w[0].contains("chef's choice"), "{w:?}");
}

#[test]
fn meat_without_a_rest_is_warned() {
    let w = warnings(
        r#"
        recipe Steak {
          ingredient steak: Meat = 250 g
          ingredient pan: Vessel [conduction]
          step go {
            heat(pan, power: 1.2 kW, until: 180 °C)
            place(steak, in: pan)
            wait(until: 63 °C)
          }
          serve steak
        }
    "#,
    );
    assert!(w.iter().any(|m| m.contains("rest")), "{w:?}");
}

// ------------------------------------------------------------ conflicts ----

#[test]
fn pineapple_and_gelatin_is_an_error() {
    let e = errors(
        r#"
        recipe Jelly {
          ingredient pineapple: Fruit = 200 g [proteolytic]
          ingredient gelatin: Food = 10 g [gelling]
          ingredient bowl: Vessel
          step mix {
            place(pineapple, in: bowl)
            place(gelatin, in: bowl)
          }
          serve pineapple
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("will never set"), "{e:?}");
}

#[test]
fn acid_and_dairy_warns() {
    let w = warnings(
        r#"
        recipe Cream {
          ingredient lemon: Acid = 20 g
          ingredient cream: Dairy = 200 g [milk_protein]
          ingredient pot: Vessel [conduction, holds_liquid]
          step mix {
            place(cream, in: pot)
            place(lemon, in: pot)
          }
          serve cream
        }
    "#,
    );
    assert!(w.iter().any(|m| m.contains("curdles")), "{w:?}");
}

#[test]
fn an_acid_type_is_acidic_without_saying_so() {
    // `Acid` implies the `acidic` tag, so this must still be caught.
    let w = warnings(
        r#"
        recipe Cream {
          ingredient vinegar: Acid = 10 g
          ingredient milk: Dairy = 200 g [milk_protein]
          ingredient pot: Vessel [conduction, holds_liquid]
          step mix {
            place(milk, in: pot)
            place(vinegar, in: pot)
          }
          serve milk
        }
    "#,
    );
    assert!(w.iter().any(|m| m.contains("curdles")), "{w:?}");
}

#[test]
fn an_excluded_allergen_is_an_error() {
    let e = errors(
        r#"
        recipe Hummus {
          exclude sesame
          ingredient chickpeas: Grain = 400 g
          ingredient tahini: Food = 60 g [allergen:sesame]
          ingredient bowl: Vessel
          step mix {
            place(chickpeas, in: bowl)
            place(tahini, in: bowl)
          }
          serve chickpeas
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("contains allergen `sesame`"), "{e:?}");
}

#[test]
fn harmless_pairings_are_silent() {
    let d = diags(
        r#"
        recipe Fine {
          ingredient butter: Fat = 40 g
          ingredient onion: Vegetable = 300 g
          ingredient pot: Vessel [conduction, holds_liquid]
          step cook {
            heat(pot, power: 800 W, until: 110 °C)
            place(butter, in: pot)
            place(onion, in: pot)
            wait(until: 20 min)
          }
          serve onion
        }
    "#,
    );
    assert!(d.is_empty(), "{d:?}");
}

#[test]
fn heating_clears_the_proteolytic_tag() {
    // Same pair as the failing example, but the fruit is heated to 75 °C first,
    // which denatures bromelain. No conflict should be reported.
    let d = diags(
        r#"
        recipe Jelly {
          ingredient pineapple: Fruit = 200 g [proteolytic]
          ingredient gelatin: Food = 10 g [gelling]
          ingredient pot: Vessel [conduction, holds_liquid]
          step go {
            place(pineapple, in: pot)
            heat(pot, power: 800 W, until: 95 °C)
            wait(until: 75 °C)
            place(gelatin, in: pot)
          }
          serve pineapple
        }
    "#,
    );
    assert!(d.is_empty(), "{d:?}");
}

#[test]
fn a_gentle_heat_does_not_clear_the_proteolytic_tag() {
    // 60 °C is below the ~70 °C denaturation point, so the enzyme survives.
    let e = errors(
        r#"
        recipe Jelly {
          ingredient pineapple: Fruit = 200 g [proteolytic]
          ingredient gelatin: Food = 10 g [gelling]
          ingredient pot: Vessel [conduction, holds_liquid]
          step go {
            place(pineapple, in: pot)
            heat(pot, power: 400 W, until: 70 °C)
            wait(until: 60 °C)
            place(gelatin, in: pot)
          }
          serve pineapple
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("will never set"), "{e:?}");
}

#[test]
fn an_oven_cannot_sear() {
    let e = errors(
        r#"
        recipe Bad {
          ingredient steak: Meat = 250 g
          ingredient oven: Vessel [temperature_control]
          step go {
            heat(oven, power: 1.2 kW, until: 180 °C)
            place(steak, in: oven)
            wait(until: 54 °C)
          }
          serve steak
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("needs the `conduction` capability"), "{e:?}");
}

#[test]
fn a_pan_cannot_hold_a_temperature() {
    let e = errors(
        r#"
        recipe Bad {
          ingredient chicken: Poultry = 900 g
          ingredient pan: Vessel [conduction]
          step go {
            place(chicken, in: pan)
            hold_at(pan, at: 200 °C, for: 45 min)
            wait(until: 74 °C)
          }
          serve chicken
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(
        e[0].contains("needs the `temperature_control` capability"),
        "{e:?}"
    );
}

#[test]
fn a_vessel_with_no_capabilities_is_reported() {
    let e = errors(
        r#"
        recipe Bad {
          ingredient pan: Vessel
          step go {
            heat(pan, power: 1.2 kW, until: 180 °C)
          }
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("declared: nothing"), "{e:?}");
}

#[test]
fn request_takes_a_mass_or_volume() {
    let e = errors(
        r#"
        recipe Prep {
          ingredient butter: Fat = 40 g
          ingredient pot: Vessel [conduction]
          step go {
            request(butter, 2 kg)
          }
        }
    "#,
    );
    assert!(e.is_empty(), "{e:?}");

    let e = errors(
        r#"
        recipe Prep {
          ingredient butter: Fat = 40 g
          step go {
            request(butter, 2 °C)
          }
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("expects Mass or Volume"), "{e:?}");
}

// ------------------------------------------------------------ techniques ----

#[test]
fn techniques_type_check() {
    let e = errors(
        r#"
        recipe Tech {
          ingredient thigh: Poultry = 300 g
          ingredient pan: Vessel [conduction]
          step go {
            sear(thigh, in: pan, power: 1.2 kW, until: 74 °C)
          }
          serve thigh
        }
    "#,
    );
    assert!(e.is_empty(), "{e:?}");
}

#[test]
fn a_technique_checks_its_own_arguments() {
    let e = errors(
        r#"
        recipe Tech {
          ingredient thigh: Poultry = 300 g
          ingredient pan: Vessel [conduction, holds_liquid]
          step go {
            sear(thigh, in: pan, power: 1.2 kW, until: 74 °C)
            steam(thigh, in: pan, for: 180 °C)
          }
          serve thigh
        }
    "#,
    );
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("expects Time but got Temperature"), "{e:?}");
}
