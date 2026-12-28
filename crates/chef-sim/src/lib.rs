//! A deliberately simple physical model.
//!
//! This is a **lumped-capacitance** model: the food has one surface node and one
//! core node, and heat flows surface → core. Real cooking needs conduction
//! through a solid, evaporation at the surface and Maillard kinetics. Those come
//! later; the point of this module is to prove the *plumbing* — a deterministic
//! model behind the effect boundary that emits a timeline the drivers can use.
//!
//! All constants below are placeholders tuned to look plausible for a 250 g
//! steak. They are not measured and must not be trusted for food safety.

/// The piece of food being cooked.
#[derive(Clone, Debug)]
pub struct Food {
    pub name: String,
    pub mass_g: f64,
    pub core_c: f64,
    pub surface_c: f64,
    /// 0..1, fraction of original water remaining.
    pub moisture: f64,
    /// 0..1, Maillard / crust development.
    pub browning: f64,
}

impl Food {
    pub fn new(name: &str, mass_g: f64) -> Self {
        Self {
            name: name.to_string(),
            mass_g,
            core_c: 5.0,
            surface_c: 5.0,
            moisture: 0.75,
            browning: 0.0,
        }
    }
}

/// One row of the state timeline.
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub t_s: f64,
    pub pan_c: f64,
    pub surface_c: f64,
    pub core_c: f64,
    pub browning: f64,
    pub moisture: f64,
}

pub struct Sim {
    pub food: Food,
    pub pan_c: f64,
    pub ambient_c: f64,
    pub t_s: f64,
    pub log: Vec<Sample>,
}

impl Sim {
    pub fn new(food: Food) -> Self {
        Self {
            food,
            pan_c: 20.0,
            ambient_c: 20.0,
            t_s: 0.0,
            log: Vec::new(),
        }
    }

    pub fn sample(&mut self) {
        // Don't record the same instant twice (e.g. end of heat + start of sear).
        if let Some(last) = self.log.last() {
            if last.t_s == self.t_s {
                return;
            }
        }
        self.log.push(Sample {
            t_s: self.t_s,
            pan_c: self.pan_c,
            surface_c: self.food.surface_c,
            core_c: self.food.core_c,
            browning: self.food.browning,
            moisture: self.food.moisture,
        });
    }

    /// One explicit-Euler tick.
    ///
    /// `pan_coupling` is how strongly the pan drives the surface: high while
    /// searing, low while the pan merely holds heat, zero once the pan is off.
    fn integrate(&mut self, dt: f64, pan_coupling: f64) {
        // Thin food heats through faster. Big roasts lag, as they should.
        let k_core = 0.0012 * (250.0 / self.food.mass_g.max(1.0));

        let d_surface = pan_coupling * (self.pan_c - self.food.surface_c)
            - 0.004 * (self.food.surface_c - self.ambient_c);
        let d_core = k_core * (self.food.surface_c - self.food.core_c);

        self.food.surface_c += d_surface * dt;
        self.food.core_c += d_core * dt;

        // Crust only forms above ~140 °C.
        if self.food.surface_c > 140.0 {
            self.food.browning =
                (self.food.browning + (self.food.surface_c - 140.0) / 5000.0 * dt).min(1.0);
        }
        // Water leaves above 100 °C.
        if self.food.surface_c > 100.0 {
            self.food.moisture =
                (self.food.moisture - 0.00005 * (self.food.surface_c - 100.0) * dt).max(0.0);
        }

        self.t_s += dt;
    }

    pub fn heat(&mut self, power_w: f64, until_surface_c: f64) -> Result<(), String> {
        // Crude: equilibrium pan temperature is proportional to power.
        let target = self.ambient_c + power_w * 0.15;
        let dt = 1.0;
        let mut last_log = self.t_s;

        while self.food.surface_c < until_surface_c {
            self.pan_c += (target - self.pan_c) * (dt / 30.0);
            self.integrate(dt, 0.06);
            if self.t_s - last_log >= 30.0 {
                self.sample();
                last_log = self.t_s;
            }
            if self.t_s > 7200.0 {
                return Err(format!(
                    "surface never reached {until_surface_c:.0} °C (pan equilibrium {target:.0} °C)"
                ));
            }
        }
        self.sample();
        Ok(())
    }

    pub fn wait_until(&mut self, target_c: f64) -> Result<(), String> {
        let dt = 1.0;
        let mut last_log = self.t_s;

        while self.food.core_c < target_c {
            self.integrate(dt, 0.02);
            if self.t_s - last_log >= 30.0 {
                self.sample();
                last_log = self.t_s;
            }
            if self.t_s > 10800.0 {
                return Err(format!(
                    "core stalled at {:.1} °C, target was {target_c:.0} °C",
                    self.food.core_c
                ));
            }
        }
        self.sample();
        Ok(())
    }

    pub fn hold(&mut self, seconds: f64) {
        let dt = 1.0;
        let mut remaining = seconds;
        let mut last_log = self.t_s;
        while remaining > 0.0 {
            self.integrate(dt, 0.02);
            remaining -= dt;
            if self.t_s - last_log >= 30.0 {
                self.sample();
                last_log = self.t_s;
            }
        }
        self.sample();
    }

    pub fn stir(&mut self) {
        // Averaging the surface and core is a stand-in for agitation.
        let mid = (self.food.surface_c + self.food.core_c) / 2.0;
        self.food.surface_c = mid;
        self.food.core_c = mid;
        self.sample();
    }

    /// Chill toward a target temperature (fridge, ice bath, blast chiller).
    pub fn cool(&mut self, target_c: f64) {
        let dt = 1.0;
        let mut last_log = self.t_s;
        let saved = self.ambient_c;
        self.ambient_c = target_c;

        while self.food.core_c > target_c && self.t_s < 86_400.0 {
            self.integrate(dt, 0.0);
            if self.t_s - last_log >= 30.0 {
                self.sample();
                last_log = self.t_s;
            }
        }

        self.ambient_c = saved;
        self.sample();
    }

    /// Hold a vessel at a fixed temperature for a duration (oven, water bath).
    pub fn hold_at(&mut self, at_c: f64, seconds: f64) {
        let dt = 1.0;
        let mut remaining = seconds;
        let mut last_log = self.t_s;
        self.pan_c = at_c;
        while remaining > 0.0 {
            self.pan_c = at_c;
            self.integrate(dt, 0.05);
            remaining -= dt;
            if self.t_s - last_log >= 30.0 {
                self.sample();
                last_log = self.t_s;
            }
        }
        self.sample();
    }

    pub fn rest(&mut self, until_c: f64) {
        let dt = 1.0;
        let mut last_log = self.t_s;
        let mut peak = self.food.core_c;

        while self.food.core_c < until_c {
            self.pan_c += (self.ambient_c - self.pan_c) * (dt / 60.0);
            self.integrate(dt, 0.0);
            if self.food.core_c > peak {
                peak = self.food.core_c;
            }
            if self.t_s - last_log >= 30.0 {
                self.sample();
                last_log = self.t_s;
            }
            // Carryover has peaked and is now falling — resting is done.
            if self.food.core_c < peak - 0.1 {
                break;
            }
            if self.t_s > 14400.0 {
                break;
            }
        }
        self.sample();
    }
}
