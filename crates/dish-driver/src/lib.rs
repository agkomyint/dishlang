//! Drivers: the concrete meanings of the [`Cooker`] trait.
//!
//! Today there are two. A hardware driver would implement the same trait and
//! change nothing about the language, the checker or the recipe.

use dish_core::effect::Cooker;
use dish_sim::{Composition, Food, Props, Sample, Sensory, Sim};

/// Writes instructions for a person to follow, and keeps them for rendering.
pub struct PrintDriver {
    step: usize,
    steps: Vec<String>,
    echo: bool,
}

impl PrintDriver {
    pub fn new() -> Self {
        Self {
            step: 0,
            steps: Vec::new(),
            echo: true,
        }
    }

    /// Same formatting, no printing — used by the renderer.
    pub fn collecting() -> Self {
        Self {
            step: 0,
            steps: Vec::new(),
            echo: false,
        }
    }

    pub fn steps(&self) -> &[String] {
        &self.steps
    }

    fn next_step(&mut self, what: String) {
        self.step += 1;
        let line = format!("{}. {}", self.step, what);
        if self.echo {
            println!("  {line}");
        }
        self.steps.push(line);
    }
}

impl Default for PrintDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl Cooker for PrintDriver {
    fn heat(&mut self, vessel: &str, power_w: f64, until_surface_c: f64) -> Result<(), String> {
        self.next_step(format!(
            "heat `{vessel}` at {power_w:.0} W until its surface reads {until_surface_c:.0} °C"
        ));
        Ok(())
    }

    fn hold_at(&mut self, vessel: &str, at_c: f64, seconds: f64) -> Result<(), String> {
        self.next_step(format!(
            "hold `{vessel}` at {at_c:.0} °C for {seconds:.0} s"
        ));
        Ok(())
    }

    fn place(&mut self, food: &str, vessel: &str) -> Result<(), String> {
        self.next_step(format!("place `{food}` into `{vessel}`"));
        Ok(())
    }

    fn remove(&mut self, food: &str, vessel: &str) -> Result<(), String> {
        self.next_step(format!("remove `{food}` from `{vessel}`"));
        Ok(())
    }

    fn wait_temp(&mut self, subject: &str, target_c: f64) -> Result<(), String> {
        self.next_step(format!(
            "cook until the core of `{subject}` reaches {target_c:.0} °C — verify with a thermometer"
        ));
        Ok(())
    }

    fn wait_time(&mut self, seconds: f64) -> Result<(), String> {
        self.next_step(format!("hold for {seconds:.0} s"));
        Ok(())
    }

    fn stir(&mut self, vessel: &str) -> Result<(), String> {
        self.next_step(format!("stir `{vessel}`"));
        Ok(())
    }

    fn rest(&mut self, food: &str, until_c: f64) -> Result<(), String> {
        self.next_step(format!(
            "rest `{food}` off the heat until carryover reaches {until_c:.0} °C"
        ));
        Ok(())
    }

    fn cool(&mut self, food: &str, to_c: f64) -> Result<(), String> {
        self.next_step(format!("chill `{food}` to {to_c:.0} °C"));
        Ok(())
    }

    fn season(&mut self, food: &str, with: &str) -> Result<(), String> {
        self.next_step(format!("season `{food}` with `{with}`"));
        Ok(())
    }

    fn combine(&mut self, food: &str, vessel: &str) -> Result<(), String> {
        self.next_step(format!("add `{food}` to `{vessel}`"));
        Ok(())
    }

    fn request(&mut self, item: &str, qty: f64, unit: &str) -> Result<(), String> {
        self.next_step(format!("make sure {qty} {unit} of `{item}` is available"));
        Ok(())
    }
}

/// Turns actions into sentences for a recipe page.
pub struct ProseDriver {
    steps: Vec<String>,
}

impl ProseDriver {
    pub fn new() -> Self {
        Self { steps: Vec::new() }
    }

    pub fn steps(&self) -> &[String] {
        &self.steps
    }

    fn say(&mut self, s: String) {
        self.steps.push(s);
    }
}

impl Default for ProseDriver {
    fn default() -> Self {
        Self::new()
    }
}

/// "1200 W" stays as watts; durations become minutes once they pass a minute.
fn dur(seconds: f64) -> String {
    if seconds >= 60.0 {
        let m = seconds / 60.0;
        if (m - m.round()).abs() < 0.05 {
            format!("{:.0} minutes", m)
        } else {
            format!("{:.0} minutes", m)
        }
    } else {
        format!("{:.0} seconds", seconds)
    }
}

fn w(power: f64) -> String {
    if power >= 1000.0 {
        format!("{:.1} kW", power / 1000.0)
    } else {
        format!("{:.0} W", power)
    }
}

impl Cooker for ProseDriver {
    fn heat(&mut self, vessel: &str, power_w: f64, until_surface_c: f64) -> Result<(), String> {
        self.say(format!(
            "Heat the {vessel} over {} until it reaches {until_surface_c:.0} °C.",
            w(power_w)
        ));
        Ok(())
    }

    fn hold_at(&mut self, vessel: &str, at_c: f64, seconds: f64) -> Result<(), String> {
        self.say(format!(
            "Hold the {vessel} at {at_c:.0} °C for {}.",
            dur(seconds)
        ));
        Ok(())
    }

    fn place(&mut self, food: &str, vessel: &str) -> Result<(), String> {
        self.say(format!("Put the {food} in the {vessel}."));
        Ok(())
    }

    fn remove(&mut self, food: &str, vessel: &str) -> Result<(), String> {
        self.say(format!("Take the {food} out of the {vessel}."));
        Ok(())
    }

    fn wait_temp(&mut self, subject: &str, target_c: f64) -> Result<(), String> {
        self.say(format!(
            "Cook until the centre of the {subject} reaches {target_c:.0} °C — check it with a thermometer."
        ));
        Ok(())
    }

    fn wait_time(&mut self, seconds: f64) -> Result<(), String> {
        self.say(format!("Cook for {}.", dur(seconds)));
        Ok(())
    }

    fn stir(&mut self, vessel: &str) -> Result<(), String> {
        self.say(format!("Stir the {vessel}."));
        Ok(())
    }

    fn rest(&mut self, food: &str, until_c: f64) -> Result<(), String> {
        self.say(format!(
            "Take the {food} off the heat and rest it until carryover reaches {until_c:.0} °C."
        ));
        Ok(())
    }

    fn cool(&mut self, food: &str, to_c: f64) -> Result<(), String> {
        self.say(format!("Chill the {food} to {to_c:.0} °C."));
        Ok(())
    }

    fn season(&mut self, food: &str, with: &str) -> Result<(), String> {
        self.say(format!("Season the {food} with {with}."));
        Ok(())
    }

    fn combine(&mut self, food: &str, vessel: &str) -> Result<(), String> {
        self.say(format!("Add the {food} to the {vessel}."));
        Ok(())
    }

    fn request(&mut self, item: &str, qty: f64, unit: &str) -> Result<(), String> {
        self.say(format!("Make sure you have {qty} {unit} of {item} to hand."));
        Ok(())
    }
}

/// Runs the physical model and records a state timeline.
pub struct SimDriver {
    sim: Sim,
    composition: Composition,
}

impl SimDriver {
    pub fn new(name: &str, mass_g: f64, class: &str, composition: Composition) -> Self {
        let props = Props::for_class(class);
        let shape = Props::shape_factor_for_class(class);
        Self {
            sim: Sim::new(Food::new(name, mass_g, props, shape)),
            composition,
        }
    }

    pub fn timeline(&self) -> &[Sample] {
        &self.sim.log
    }

    pub fn food(&self) -> &Food {
        &self.sim.food
    }

    /// The sensory profile of the finished dish.
    pub fn sensory(&self) -> Sensory {
        self.sim.sensory(&self.composition)
    }

    /// Total simulated time, in seconds.
    pub fn duration(&self) -> f64 {
        self.sim.t_s
    }

    /// Highest surface temperature seen over the whole cook.
    pub fn peak_surface(&self) -> f64 {
        self.sim
            .log
            .iter()
            .map(|s| s.surface_c)
            .fold(f64::MIN, f64::max)
    }
}

impl Cooker for SimDriver {
    fn heat(&mut self, _vessel: &str, power_w: f64, until_surface_c: f64) -> Result<(), String> {
        self.sim.heat(power_w, until_surface_c)
    }

    fn hold_at(&mut self, _vessel: &str, at_c: f64, seconds: f64) -> Result<(), String> {
        self.sim.hold_at(at_c, seconds);
        Ok(())
    }

    fn place(&mut self, _food: &str, _vessel: &str) -> Result<(), String> {
        self.sim.sample();
        Ok(())
    }

    fn remove(&mut self, _food: &str, _vessel: &str) -> Result<(), String> {
        self.sim.sample();
        Ok(())
    }

    fn wait_temp(&mut self, _subject: &str, target_c: f64) -> Result<(), String> {
        self.sim.wait_until(target_c)
    }

    fn wait_time(&mut self, seconds: f64) -> Result<(), String> {
        self.sim.hold(seconds);
        Ok(())
    }

    fn stir(&mut self, _vessel: &str) -> Result<(), String> {
        self.sim.stir();
        Ok(())
    }

    fn rest(&mut self, _food: &str, until_c: f64) -> Result<(), String> {
        self.sim.rest(until_c);
        Ok(())
    }

    fn cool(&mut self, _food: &str, to_c: f64) -> Result<(), String> {
        self.sim.cool(to_c);
        Ok(())
    }

    fn season(&mut self, _food: &str, _with: &str) -> Result<(), String> {
        Ok(())
    }

    fn combine(&mut self, _food: &str, _vessel: &str) -> Result<(), String> {
        Ok(())
    }

    fn request(&mut self, _item: &str, _qty: f64, _unit: &str) -> Result<(), String> {
        // A request has no thermal consequence.
        Ok(())
    }
}
