//! The effect boundary.
//!
//! A recipe never names a device. It names an *intent* — "heat this pan at
//! 1.2 kW until the surface reads 180 °C" — and a [`Cooker`] decides what that
//! means. One trait, three implementations today (print, simulate, hardware
//! later), and the language does not change when a new one appears.
//!
//! The methods mirror [`crate::expand::Prim`] one-to-one on purpose: a new
//! primitive is a deliberate change to the hardware contract.

pub trait Cooker {
    /// Apply power to a vessel until its surface reaches a temperature.
    fn heat(&mut self, vessel: &str, power_w: f64, until_surface_c: f64) -> Result<(), String>;

    /// Hold a vessel at a temperature for a duration (oven, water bath).
    fn hold_at(&mut self, vessel: &str, at_c: f64, seconds: f64) -> Result<(), String>;

    /// Put food into a vessel.
    fn place(&mut self, food: &str, vessel: &str) -> Result<(), String>;

    /// Take food out of a vessel.
    fn remove(&mut self, food: &str, vessel: &str) -> Result<(), String>;

    /// Cook until the food's core reaches a temperature.
    fn wait_temp(&mut self, subject: &str, target_c: f64) -> Result<(), String>;

    /// Hold for a fixed duration.
    fn wait_time(&mut self, seconds: f64) -> Result<(), String>;

    /// Agitate the contents of a vessel.
    fn stir(&mut self, vessel: &str) -> Result<(), String>;

    /// Break the structure down until the texture is smooth. Mechanical, not thermal.
    fn blend(&mut self, food: &str) -> Result<(), String>;

    /// Pat the surface dry, so it can pass 100 °C and brown.
    fn dry(&mut self, food: &str) -> Result<(), String>;

    /// Bring the food to a temperature before cooking.
    fn temper(&mut self, food: &str, to_c: f64) -> Result<(), String>;

    /// Cut the food down, shortening the conduction path.
    fn chop(&mut self, food: &str, factor: f64) -> Result<(), String>;

    /// Immerse in hot oil at a temperature for a duration.
    fn fry(&mut self, vessel: &str, at_c: f64, seconds: f64) -> Result<(), String>;

    /// Convert starch to fermentable sugar at a temperature.
    fn mash(&mut self, at_c: f64, seconds: f64) -> Result<(), String>;

    /// Ferment sugar to ethanol at a temperature.
    fn ferment(&mut self, at_c: f64, seconds: f64) -> Result<(), String>;

    /// Extract juice.
    fn press(&mut self, food: &str) -> Result<(), String>;

    /// Off the heat; finish by carryover.
    fn rest(&mut self, food: &str, until_c: f64) -> Result<(), String>;

    /// Chill toward a temperature.
    fn cool(&mut self, food: &str, to_c: f64) -> Result<(), String>;

    /// Add seasoning.
    fn season(&mut self, food: &str, with: &str) -> Result<(), String>;

    /// Move food into a vessel alongside whatever is already there.
    fn combine(&mut self, food: &str, vessel: &str) -> Result<(), String>;

    /// Ask for an item to be available. A procurement driver turns this into a
    /// purchase order; a prep driver into a line on the list.
    fn request(&mut self, item: &str, qty: f64, unit: &str) -> Result<(), String>;
}
