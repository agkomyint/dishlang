//! The checker is the whole point of the language. These tests are the spec.

use chef_core::check::check;
use chef_core::parser::parse;

fn errors(src: &str) -> Vec<String> {
    let recipe = parse(src).expect("should parse");
    check(&recipe)
}

#[test]
fn a_correct_recipe_has_no_errors() {
    let src = r#"
        recipe Ok {
          ingredient steak: Food = 250 g
          ingredient pan: Vessel
          step sear {
            heat(pan, power: 1.2 kW, until: 180 °C)
            place(steak, in: pan)
            wait(until: 54 °C)
          }
          serve steak
        }
    "#;
    assert_eq!(errors(src), Vec::<String>::new());
}

#[test]
fn a_temperature_is_not_a_power() {
    let src = r#"
        recipe Bad {
          ingredient pan: Vessel
          step go {
            heat(pan, power: 20 °C, until: 180 °C)
          }
        }
    "#;
    let e = errors(src);
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("expects Power but got Temperature"), "{e:?}");
}

#[test]
fn a_mass_is_not_a_temperature() {
    let src = r#"
        recipe Bad {
          ingredient steak: Food = 250 g
          step go {
            rest(steak, until: 250 g)
          }
        }
    "#;
    let e = errors(src);
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("expects Temperature but got Mass"), "{e:?}");
}

#[test]
fn unknown_actions_are_rejected() {
    let src = r#"
        recipe Bad {
          ingredient pan: Vessel
          step go {
            microwave(pan)
          }
        }
    "#;
    let e = errors(src);
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("unknown action `microwave`"), "{e:?}");
}

#[test]
fn missing_arguments_are_reported() {
    let src = r#"
        recipe Bad {
          ingredient pan: Vessel
          step go {
            heat(pan)
          }
        }
    "#;
    let e = errors(src);
    assert_eq!(e.len(), 2, "{e:?}");
    assert!(e.iter().any(|m| m.contains("missing `power`")), "{e:?}");
    assert!(e.iter().any(|m| m.contains("missing `until`")), "{e:?}");
}

#[test]
fn only_food_can_be_served() {
    let src = r#"
        recipe Bad {
          ingredient pan: Vessel
          serve pan
        }
    "#;
    let e = errors(src);
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("only Food can be served"), "{e:?}");
}

#[test]
fn undeclared_names_are_caught() {
    let src = r#"
        recipe Bad {
          ingredient pan: Vessel
          step go {
            heat(wok, power: 1.2 kW, until: 180 °C)
          }
        }
    "#;
    let e = errors(src);
    assert_eq!(e.len(), 1, "{e:?}");
    assert!(e[0].contains("cannot resolve `vessel`"), "{e:?}");
}

#[test]
fn units_convert_to_base() {
    let recipe = parse(
        r#"
        recipe Units {
          ingredient pan: Vessel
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
        if let chef_core::ast::Arg::Named(name, v) = arg {
            if name == "power" {
                if let chef_core::ast::Value::Quantity { base, .. } = v {
                    power = Some(*base);
                }
            }
        }
    }
    assert_eq!(power, Some(1200.0), "1.2 kW should be 1200 W in base units");
}
