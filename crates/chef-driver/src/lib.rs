//! Drivers: the concrete meanings of the [`Cooker`] trait.
//!
//! Today there are two. A hardware driver would implement the same trait and
//! change nothing about the language, the checker or the recipe.

use chef_core::effect::Cooker;
use chef_sim::{Food, Sample, Sim};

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

impl Cooker for PrintDriver {
    fn heat(&mut self, vessel: &str, power_w: f64, until_surface_c: f64) -> Result<(), String> {
        self.next_step(&format!(
            "heat `{vessel}` at {:.0} W until its surface reads {:.0} °C",
            power_w, until_surface_c
        ));
        Ok(())
    }

    fn place(&mut self, food: &str, vessel: &str) -> Result<(), String> {
        self.next_step(&format!("place `{food}` into `{vessel}`"));
        Ok(())
    }

    fn wait_until(&mut self, subject: &str, target_c: f64) -> Result<(), String> {
        self.next_step(&format!(
            "cook until the core of `{subject}` reaches {target_c:.0} °C"
        ));
        Ok(())
    }

    fn hold(&mut self, seconds: f64) -> Result<(), String> {
        self.next_step(&format!("hold for {:.0} s", seconds));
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

    fn place(&mut self, _food: &str, _vessel: &str) -> Result<(), String> {
        // Placing food starts the clock on the food; nothing to change yet.
        self.sim.sample();
        Ok(())
    }

    fn wait_until(&mut self, _subject: &str, target_c: f64) -> Result<(), String> {
        self.sim.wait_until(target_c)
    }

    fn hold(&mut self, seconds: f64) -> Result<(), String> {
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
}
