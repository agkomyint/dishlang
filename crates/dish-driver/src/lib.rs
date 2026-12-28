//! Drivers: the concrete meanings of the [`Cooker`] trait.
//!
//! Today there are two. A hardware driver would implement the same trait and
//! change nothing about the language, the checker or the recipe.

use dish_core::effect::Cooker;
use dish_sim::{Food, Sample, Sim};

/// Writes instructions for a person to follow.
pub struct PrintDriver {
    step: usize,
}

impl PrintDriver {
    pub fn new() -> Self {
        Self { step: 0 }
    }

    fn next_step(&mut self, what: &str) {
        self.step += 1;
        println!("  {}. {}", self.step, what);
    }
}

impl Default for PrintDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl Cooker for PrintDriver {
    fn heat(&mut self, vessel: &str, power_w: f64, until_surface_c: f64) -> Result<(), String> {
        self.next_step(&format!(
            "heat `{vessel}` at {power_w:.0} W until its surface reads {until_surface_c:.0} °C"
        ));
        Ok(())
    }

    fn hold_at(&mut self, vessel: &str, at_c: f64, seconds: f64) -> Result<(), String> {
        self.next_step(&format!(
            "hold `{vessel}` at {at_c:.0} °C for {seconds:.0} s"
        ));
        Ok(())
    }

    fn place(&mut self, food: &str, vessel: &str) -> Result<(), String> {
        self.next_step(&format!("place `{food}` into `{vessel}`"));
        Ok(())
    }

    fn remove(&mut self, food: &str, vessel: &str) -> Result<(), String> {
        self.next_step(&format!("remove `{food}` from `{vessel}`"));
        Ok(())
    }

    fn wait_temp(&mut self, subject: &str, target_c: f64) -> Result<(), String> {
        self.next_step(&format!(
            "cook until the core of `{subject}` reaches {target_c:.0} °C — verify with a thermometer"
        ));
        Ok(())
    }

    fn wait_time(&mut self, seconds: f64) -> Result<(), String> {
        self.next_step(&format!("hold for {seconds:.0} s"));
        Ok(())
    }

    fn stir(&mut self, vessel: &str) -> Result<(), String> {
        self.next_step(&format!("stir `{vessel}`"));
        Ok(())
    }

    fn rest(&mut self, food: &str, until_c: f64) -> Result<(), String> {
        self.next_step(&format!(
            "rest `{food}` off the heat until carryover reaches {until_c:.0} °C"
        ));
        Ok(())
    }

    fn cool(&mut self, food: &str, to_c: f64) -> Result<(), String> {
        self.next_step(&format!("chill `{food}` to {to_c:.0} °C"));
        Ok(())
    }

    fn season(&mut self, food: &str, with: &str) -> Result<(), String> {
        self.next_step(&format!("season `{food}` with `{with}`"));
        Ok(())
    }

    fn combine(&mut self, food: &str, vessel: &str) -> Result<(), String> {
        self.next_step(&format!("add `{food}` to `{vessel}`"));
        Ok(())
    }
}

/// Runs the physical model and records a state timeline.
pub struct SimDriver {
    sim: Sim,
}

impl SimDriver {
    pub fn new(name: &str, mass_g: f64) -> Self {
        Self {
            sim: Sim::new(Food::new(name, mass_g)),
        }
    }

    pub fn timeline(&self) -> &[Sample] {
        &self.sim.log
    }

    pub fn food(&self) -> &Food {
        &self.sim.food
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
}
