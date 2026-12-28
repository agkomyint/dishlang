//! The effect boundary.
//!
//! A recipe never names a device. It names an *intent* — "heat this pan at
//! 1.2 kW until the surface reads 180 °C" — and a [`Cooker`] decides what that
//! means. One trait, three implementations today (print, simulate, hardware
//! later), and the language does not change when a new one appears.

pub trait Cooker {
    /// Apply heat to a vessel until its surface reaches a temperature.
    fn heat(&mut self, vessel: &str, power_w: f64, until_surface_c: f64) -> Result<(), String>;

    /// Put food into a vessel.
    fn place(&mut self, food: &str, vessel: &str) -> Result<(), String>;

    /// Cook until the food's core reaches a temperature.
    fn wait_until(&mut self, subject: &str, target_c: f64) -> Result<(), String>;

    /// Hold for a fixed duration.
    fn hold(&mut self, seconds: f64) -> Result<(), String>;

    /// Agitate the contents of a vessel.
    fn stir(&mut self, vessel: &str) -> Result<(), String>;

    /// Remove from heat and let carryover finish the job.
    fn rest(&mut self, food: &str, until_c: f64) -> Result<(), String>;
}
