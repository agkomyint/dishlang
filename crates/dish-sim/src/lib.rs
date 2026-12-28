//! A one-dimensional conduction model.
//!
//! This replaces the original two-node lumped model. The food is a slab
//! discretised into `N` nodes; heat moves by Fourier conduction between nodes,
//! enters at the surface by contact convection, leaves by evaporation above
//! 100 °C, and the core is an insulated symmetry plane.
//!
//! Safety is computed, not asserted: see [`lethality`].
//!
//! What is physical: the spatial gradient, thickness dependence, the surface/core
//! lag, and the fact that a thicker piece takes longer than the square of its
//! thickness.
//!
//! What is still **not** validated: the thermal properties are literature values
//! for lean meat and vegetables, and the contact coefficient is a fudge factor for
//! surface roughness and oil film. The *structure* is now right; the constants
//! still need a thermocouple.

pub mod lethality;

/// Yeast activity as a function of temperature: 0 at the ends, 1 in the window.
fn temp_factor(t: f64) -> f64 {
    if t < 8.0 || t > 40.0 {
        0.0
    } else if t < 18.0 {
        (t - 8.0) / 10.0
    } else if t <= 24.0 {
        1.0
    } else {
        1.0 - (t - 24.0) / 16.0
    }
}

/// Thermal properties of a food.
#[derive(Clone, Copy, Debug)]
pub struct Props {
    /// Thermal conductivity, W/(m·K).
    pub k: f64,
    /// Density, kg/m³.
    pub rho: f64,
    /// Specific heat, J/(kg·K).
    pub cp: f64,
}

impl Props {
    /// Shape factor for the 1D model: 1.0 for thin cuts, higher for bulky items.
    pub fn shape_factor_for_class(class: &str) -> f64 {
        match class {
            "Poultry" | "Grain" => 1.8,
            _ => 1.0,
        }
    }

    pub fn for_class(class: &str) -> Props {
        match class {
            "Meat" | "Poultry" | "GroundMeat" | "Seafood" => Props {
                k: 0.48,
                rho: 1050.0,
                cp: 3400.0,
            },
            "Vegetable" | "Fruit" => Props {
                k: 0.55,
                rho: 950.0,
                cp: 3900.0,
            },
            "Liquid" => Props {
                k: 0.60,
                rho: 1000.0,
                cp: 4180.0,
            },
            "Grain" => Props {
                k: 0.20,
                rho: 800.0,
                cp: 1800.0,
            },
            _ => Props {
                k: 0.45,
                rho: 1000.0,
                cp: 3500.0,
            },
        }
    }
}

/// The piece of food being cooked.
#[derive(Clone, Debug)]
pub struct Food {
    pub name: String,
    pub mass_g: f64,
    pub props: Props,
    /// Slab thickness, m.
    pub thickness_m: f64,
    /// Footprint, m².
    pub area_m2: f64,
    /// Node temperatures, index 0 = surface, last = core.
    pub nodes: Vec<f64>,
    /// 0..1, fraction of original water remaining.
    pub moisture: f64,
    /// 0..1, Maillard / crust development.
    pub browning: f64,
    /// Seconds the core has spent above 70 °C — the driver of collagen → gelatin.
    pub collagen_s: f64,
    /// Highest surface temperature seen, for pyrolysis.
    pub peak_surface_c: f64,
    /// 0..1, how smooth the texture is. Only blending sets this.
    pub smoothness: f64,
    /// Is the surface still wet? A wet surface cannot brown above 100 °C.
    pub surface_wet: bool,
    /// Fermentable sugar present, g.
    pub sugar_g: f64,
    /// Ethanol produced, g.
    pub ethanol_g: f64,
    /// Liquid volume, ml. Set by pressing or by the declared volume.
    pub volume_ml: f64,
    /// Accumulated log reductions, parallel to the pathogen list for this class.
    pub log_reduction: Vec<f64>,

    /// The ingredient class, so sensory terms can apply only where they mean something.
    pub class: String,
}

impl Food {
    pub fn new(name: &str, mass_g: f64, props: Props, shape_factor: f64, class: &str) -> Self {
        // Isometric scaling: keep the shape similar, so footprint grows as
        // mass^(2/3) and thickness as mass^(1/3). A fixed footprint would make a
        // 900 g chicken absurdly thick and heat far too slowly.
        //
        // `shape_factor` stretches the conduction path for bulky items. A whole
        // bird is not a thin slab, and a one-dimensional model needs this fudge
        // to avoid heating it like a cutlet. It is empirical and uncalibrated.
        let area = 0.02 * (mass_g / 250.0).powf(2.0 / 3.0);
        let volume = (mass_g / 1000.0) / props.rho;
        let thickness = ((volume / area) * shape_factor).max(0.004);

        Self {
            name: name.to_string(),
            mass_g,
            props,
            thickness_m: thickness,
            area_m2: area,
            nodes: vec![5.0; 12],
            moisture: 0.75,
            browning: 0.0,
            collagen_s: 0.0,
            peak_surface_c: 5.0,
            smoothness: 0.0,
            surface_wet: true,
            sugar_g: 0.0,
            ethanol_g: 0.0,
            volume_ml: 0.0,
            log_reduction: vec![0.0; lethality::pathogens_for(class).len()],
            class: class.to_string(),
        }
    }

    pub fn core_c(&self) -> f64 {
        *self.nodes.last().unwrap()
    }

    pub fn surface_c(&self) -> f64 {
        self.nodes[0]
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

/// What went into the dish, by mass. Computed from the recipe's declared
/// quantities, so it does not depend on the order of `season()` calls.
#[derive(Clone, Copy, Debug, Default)]
pub struct Composition {
    pub total_g: f64,
    pub salt_g: f64,
    pub acid_g: f64,
    pub sugar_g: f64,
    pub fat_g: f64,
    /// Summed umami potency (pantry units × mass).
    pub umami: f64,
    /// Summed volatile-aroma potency (pantry units × mass).
    pub aroma: f64,
}

/// A sensory profile. **These are proxies, not perception.**
///
/// Each number is computed from a physical state the model already tracks, or
/// from composition. They correlate with sensory-panel ratings; they are not
/// derived from them, and they have not been calibrated against a panel. What
/// they are good for is *relative* comparison: did this change make the dish
/// juicier or drier, more or less browned?
#[derive(Clone, Copy, Debug)]
pub struct Sensory {
    /// Retained water. 1 = as wet as it started.
    pub juiciness: f64,
    /// Collagen converted to gelatin, minus the penalty for overcooked actin.
    pub tenderness: f64,
    /// Maillard development — the "roasted" note.
    pub aroma: f64,
    /// Pyrolysis above ~200 °C — the "burnt" note.
    pub bitterness: f64,
    pub saltiness: f64,
    pub sourness: f64,
    pub sweetness: f64,
    /// Maillard umami plus the concentration that comes with water loss.
    pub umami: f64,
    /// Fat content — mouthfeel and "richness".
    pub richness: f64,
    /// How smooth the texture is. Only blending sets this.
    pub smoothness: f64,
    /// How far through its class's temperature range the core got.
    pub doneness: f64,
}

impl Sensory {
    /// Render as a compact bar chart for the terminal.
    pub fn profile(&self) -> Vec<(&'static str, f64)> {
        vec![
            ("juiciness", self.juiciness),
            ("tenderness", self.tenderness),
            ("aroma", self.aroma),
            ("umami", self.umami),
            ("richness", self.richness),
            ("smoothness", self.smoothness),
            ("saltiness", self.saltiness),
            ("sourness", self.sourness),
            ("sweetness", self.sweetness),
            ("bitterness", self.bitterness),
            ("doneness", self.doneness),
        ]
    }

    /// The one-line summary a cook actually reads.
    pub fn verdict(&self) -> &'static str {
        if self.bitterness > 0.6 {
            "burnt"
        } else if self.juiciness < 0.35 {
            "dry"
        } else if self.doneness < 0.25 {
            "underdone"
        } else if self.aroma < 0.15 {
            "pale — no browning"
        } else if self.saltiness < 0.15 {
            "under-seasoned"
        } else {
            "balanced"
        }
    }
}

pub struct Sim {
    pub food: Food,
    pub pan_c: f64,
    pub ambient_c: f64,
    pub t_s: f64,
    pub log: Vec<Sample>,
    /// Seconds the core has spent in the 4–60 °C danger zone.
    pub danger_s: f64,
}

impl Sim {
    pub fn new(food: Food) -> Self {
        Self {
            food,
            pan_c: 20.0,
            ambient_c: 20.0,
            t_s: 0.0,
            log: Vec::new(),
            danger_s: 0.0,
        }
    }

    pub fn sample(&mut self) {
        if let Some(last) = self.log.last() {
            if last.t_s == self.t_s {
                return;
            }
        }
        self.log.push(Sample {
            t_s: self.t_s,
            pan_c: self.pan_c,
            surface_c: self.food.surface_c(),
            core_c: self.food.core_c(),
            browning: self.food.browning,
            moisture: self.food.moisture,
        });
    }

    /// Largest stable explicit-Euler step for the current discretisation.
    fn dt_stable(&self) -> f64 {
        let n = self.food.nodes.len() as f64;
        let dx = self.food.thickness_m / (n - 1.0);
        let alpha = self.food.props.k / (self.food.props.rho * self.food.props.cp);
        0.4 * dx * dx / alpha
    }

    /// Advance the food by `seconds`, with `contact` in 0..1 describing how well
    /// it touches the heat source (1 = full pan contact, 0 = air only).
    pub fn advance(&mut self, seconds: f64, contact: f64) {
        let mut remaining = seconds;
        while remaining > 1e-9 {
            let step = remaining.min(self.dt_stable());
            self.tick(step, contact);
            remaining -= step;
        }
    }

    fn tick(&mut self, dt: f64, contact: f64) {
        let n = self.food.nodes.len();
        let dx = self.food.thickness_m / ((n - 1) as f64);
        let rho_cp = self.food.props.rho * self.food.props.cp;
        let alpha = self.food.props.k / rho_cp;

        let mut next = self.food.nodes.clone();

        // --- surface: contact convection, still air, evaporation ---
        let ts = self.food.nodes[0];
        let h = 1200.0 * contact + 8.0;
        let mut q = h * (self.pan_c - ts);
        if ts > 100.0 && self.food.surface_wet {
            // Latent heat leaves with the water. It has to scale with how much
            // water is left, or the surface pins at ~140 °C forever and can
            // never brown — which is what a wet surface does, but not a dry one.
            q -= 12_000.0 * ((ts - 100.0) / 50.0).clamp(0.0, 1.0) * self.food.moisture;
        }
        next[0] = ts + q * dt / (rho_cp * dx);

        // --- interior: Fourier conduction, insulated core ---
        for i in 1..n {
            let left = self.food.nodes[i - 1];
            let center = self.food.nodes[i];
            let right = if i + 1 < n {
                self.food.nodes[i + 1]
            } else {
                center
            };
            let lap = (left + right - 2.0 * center) / (dx * dx);
            next[i] = center + alpha * lap * dt;
        }

        self.food.nodes = next;
        self.t_s += dt;

        // Crust only forms above ~140 °C.
        let s = self.food.surface_c();
        if s > 140.0 {
            self.food.browning =
                (self.food.browning + (s - 140.0) / 400.0 * dt / 60.0).min(1.0);
        }
        // Water leaves above 100 °C.
        if s > 100.0 {
            self.food.moisture = (self.food.moisture - 0.0004 * (s - 100.0) * dt / 60.0).max(0.0);
        }
        // Collagen only starts converting once the core passes ~70 °C.
        if self.food.core_c() > 70.0 {
            self.food.collagen_s += dt;
        }
        if s > self.food.peak_surface_c {
            self.food.peak_surface_c = s;
        }
        // The danger zone is a clock, not a temperature: 4–60 °C, two hours max.
        let core = self.food.core_c();
        if core > 4.0 && core < 60.0 {
            self.danger_s += dt;
        }

        // Lethality accumulates at the coldest contaminated point: the surface for
        // whole muscle, the core for ground meat and poultry.
        let lethal_at = if lethality::contamination_is_surface(&self.food.class) {
            s
        } else {
            core
        };
        for (i, p) in lethality::pathogens_for(&self.food.class).iter().enumerate() {
            if let Some(slot) = self.food.log_reduction.get_mut(i) {
                *slot = (*slot + p.log_reduction(lethal_at, dt)).min(lethality::MAX_LOGGED_REDUCTION);
            }
        }
    }

    /// Apply power to a pan until its surface reaches a temperature.
    pub fn heat(&mut self, power_w: f64, until_surface_c: f64) -> Result<(), String> {
        let target = self.ambient_c + power_w * 0.15;
        let mut last_log = self.t_s;

        // A pan approaches its equilibrium asymptotically, so a target equal to
        // the equilibrium would never be reached. Use a tolerance.
        let goal = until_surface_c - 0.5;
        while self.pan_c < goal {
            self.pan_c += (target - self.pan_c) * 0.05;
            self.advance(1.0, 0.0);
            if self.t_s - last_log >= 30.0 {
                self.sample();
                last_log = self.t_s;
            }
            if self.t_s > 7200.0 {
                return Err(format!(
                    "pan never reached {until_surface_c:.0} °C (equilibrium {target:.0} °C)"
                ));
            }
        }
        self.sample();
        Ok(())
    }

    /// Hold the pan at its current temperature until the core reaches a target.
    pub fn wait_until(&mut self, target_c: f64) -> Result<(), String> {
        let mut last_log = self.t_s;

        while self.food.core_c() < target_c {
            self.advance(1.0, 0.5);
            if self.t_s - last_log >= 30.0 {
                self.sample();
                last_log = self.t_s;
            }
            if self.t_s > 21600.0 {
                return Err(format!(
                    "core stalled at {:.1} °C, target {target_c:.0} °C",
                    self.food.core_c()
                ));
            }
        }
        self.sample();
        Ok(())
    }

    pub fn hold(&mut self, seconds: f64) {
        let mut remaining = seconds;
        let mut last_log = self.t_s;
        while remaining > 0.0 {
            let step = remaining.min(1.0);
            self.advance(step, 0.5);
            remaining -= step;
            if self.t_s - last_log >= 30.0 {
                self.sample();
                last_log = self.t_s;
            }
        }
        self.sample();
    }

    /// Hold a vessel at a fixed temperature (oven, water bath).
    pub fn hold_at(&mut self, at_c: f64, seconds: f64) {
        let mut remaining = seconds;
        let mut last_log = self.t_s;
        while remaining > 0.0 {
            self.pan_c = at_c;
            let step = remaining.min(1.0);
            // Oven air is a poor conductor: h ≈ 30 W/m²K, not pan contact.
            self.advance(step, 0.02);
            remaining -= step;
            if self.t_s - last_log >= 30.0 {
                self.sample();
                last_log = self.t_s;
            }
        }
        self.sample();
    }

    /// Pat the surface dry. Water has to evaporate before the surface can pass
    /// 100 °C, which is why a wet steak steams instead of browning.
    pub fn dry(&mut self) {
        self.food.surface_wet = false;
        self.sample();
    }

    /// Bring the food to a temperature before cooking (tempering).
    pub fn temper(&mut self, to_c: f64) {
        for t in self.food.nodes.iter_mut() {
            *t = to_c;
        }
        self.sample();
    }

    /// Cut the food down. Smaller pieces present more surface per unit mass, so
    /// the effective conduction path shortens.
    pub fn chop(&mut self, factor: f64) {
        self.food.thickness_m = (self.food.thickness_m * factor).max(0.002);
        self.sample();
    }

    /// Immersion in hot oil: a strong, isothermal medium.
    pub fn fry(&mut self, at_c: f64, seconds: f64) {
        let mut remaining = seconds;
        let mut last_log = self.t_s;
        while remaining > 0.0 {
            self.pan_c = at_c;
            let step = remaining.min(1.0);
            self.advance(step, 0.85);
            remaining -= step;
            if self.t_s - last_log >= 30.0 {
                self.sample();
                last_log = self.t_s;
            }
        }
        self.sample();
    }

    /// Mash: convert starch to fermentable sugar.
    ///
    /// Temperature sets how fermentable the result is, which is why the same
    /// grain makes a dry beer at 63 °C and a full-bodied one at 68 °C.
    pub fn mash(&mut self, at_c: f64, seconds: f64) {
        let fermentability = if !(55.0..=78.0).contains(&at_c) {
            0.25
        } else {
            ((72.0 - at_c) / 9.0).clamp(0.45, 0.78)
        };
        let converted = self.food.mass_g * 0.30 * fermentability;
        self.food.sugar_g += converted;
        if self.food.volume_ml == 0.0 {
            self.food.volume_ml = self.food.mass_g * 3.0;
        }
        // Holding the mash is a real process, but it is not a thermal one.
        self.advance(seconds.min(3600.0), 0.0);
        self.sample();
    }

    /// Ferment: yeast converts sugar to ethanol and carbon dioxide.
    ///
    /// Rate is temperature-dependent. Below 8 °C yeast stalls, above 40 °C it dies,
    /// and the window between is where the flavour is decided.
    pub fn ferment(&mut self, at_c: f64, seconds: f64) {
        let f = temp_factor(at_c);
        if self.food.volume_ml == 0.0 {
            self.food.volume_ml = self.food.mass_g;
        }
        if f > 0.0 {
            let k = 2.5e-6 * f;
            let consumed = self.food.sugar_g * (1.0 - (-k * seconds).exp());
            self.food.sugar_g -= consumed;
            // ~0.51 g ethanol per g of sugar.
            self.food.ethanol_g += consumed * 0.511;
        }
        self.advance(seconds.min(3600.0), 0.0);
        self.sample();
    }

    /// Press: extract juice. Fruit yields roughly 70 % of its mass as liquid.
    pub fn press(&mut self) {
        self.food.volume_ml = self.food.mass_g * 0.70;
        self.food.surface_wet = true;
        self.sample();
    }

    /// What the cook actually achieved, per pathogen.
    pub fn safety(&self) -> Vec<lethality::SafetyResult> {
        lethality::pathogens_for(&self.food.class)
            .iter()
            .enumerate()
            .map(|(i, p)| lethality::SafetyResult {
                name: p.name,
                achieved: self.food.log_reduction.get(i).copied().unwrap_or(0.0),
                target: p.target_log,
            })
            .collect()
    }

    /// Alcohol by volume, %.
    pub fn abv(&self) -> f64 {
        let volume = if self.food.volume_ml > 0.0 {
            self.food.volume_ml
        } else {
            self.food.mass_g
        };
        if volume <= 0.0 {
            return 0.0;
        }
        (self.food.ethanol_g / 0.789) / volume * 100.0
    }

    /// Blend: break the structure down until the texture is smooth.
    ///
    /// The one texture operation the language has, and it is not a heat process —
    /// a purée is made by mechanical work, so it does not belong in `stir`.
    pub fn blend(&mut self) {
        self.food.smoothness = 1.0;
        self.sample();
    }

    pub fn stir(&mut self) {
        let mean = self.food.nodes.iter().sum::<f64>() / self.food.nodes.len() as f64;
        for t in self.food.nodes.iter_mut() {
            *t = mean;
        }
        self.sample();
    }

    /// Off the heat; finish by carryover.
    pub fn rest(&mut self, until_c: f64) {
        let mut last_log = self.t_s;
        let mut peak = self.food.core_c();

        while self.food.core_c() < until_c {
            self.pan_c += (self.ambient_c - self.pan_c) * 0.02;
            self.advance(1.0, 0.0);
            let core = self.food.core_c();
            if core > peak {
                peak = core;
            }
            if self.t_s - last_log >= 30.0 {
                self.sample();
                last_log = self.t_s;
            }
            if core < peak - 0.1 {
                break;
            }
            if self.t_s > 21600.0 {
                break;
            }
        }
        self.sample();
    }

    /// Chill toward a target temperature.
    pub fn cool(&mut self, target_c: f64) {
        let saved = self.ambient_c;
        self.ambient_c = target_c;
        let mut last_log = self.t_s;

        while self.food.core_c() > target_c && self.t_s < 172_800.0 {
            self.advance(1.0, 0.0);
            if self.t_s - last_log >= 30.0 {
                self.sample();
                last_log = self.t_s;
            }
        }

        self.ambient_c = saved;
        self.sample();
    }

    /// The sensory profile, computed from physical state plus composition.
    ///
    /// Every term is a proxy with a stated mechanism. None of it is perception.
    pub fn sensory(&self, comp: &Composition) -> Sensory {
        let core = self.food.core_c();
        let moisture0 = 0.75;

        // Retained water.
        let juiciness = (self.food.moisture / moisture0).clamp(0.0, 1.0);

        // Tenderness means different things by class. For meat it is three
        // proteins. For vegetables, grains and liquids it is cell-wall breakdown
        // with heat — applying myosin chemistry to a soup is meaningless.
        let is_meat = matches!(
            self.food.class.as_str(),
            "Meat" | "Poultry" | "GroundMeat" | "Seafood"
        );
        let tenderness = if is_meat {
            let myosin = ((core - 40.0) / 12.0).clamp(0.0, 1.0);
            let collagen = 1.0 - (-self.food.collagen_s / 5400.0).exp();
            let actin = ((core - 73.0) / 25.0).clamp(0.0, 1.0);
            (0.25 + 0.45 * myosin + 0.40 * collagen - 0.35 * actin).clamp(0.0, 1.0)
        } else {
            1.0 - (-self.food.collagen_s / 2400.0).exp()
        };

        let total = comp.total_g.max(1.0);
        let salt_pct = comp.salt_g / total * 100.0;
        let acid_pct = comp.acid_g / total * 100.0;
        let sugar_pct = comp.sugar_g / total * 100.0;
        let fat_pct = comp.fat_g / total * 100.0;
        let umami_pct = comp.umami / total * 100.0;


        // Aroma has two independent sources: Maillard browning, and volatile
        // aromatics (herbs, garlic, spices). A soup with basil is aromatic
        // without browning a single thing, so these combine rather than average.
        let browning = self.food.browning.clamp(0.0, 1.0);
        // Aromatics are potent in small amounts, so this normalises on absolute
        // potency rather than concentration: a pot with onion, garlic and basil
        // reads as aromatic however much stock is in it.
        let comp_aroma = (comp.aroma / 12.0).clamp(0.0, 1.0);
        let aroma = 1.0 - (1.0 - browning) * (1.0 - comp_aroma);
        let bitterness = ((self.food.peak_surface_c - 200.0) / 80.0).clamp(0.0, 1.0);

        // 1.5 % salt by mass reads as fully seasoned; 0.8 % acid as fully sour.
        let saltiness = (salt_pct / 1.5).clamp(0.0, 1.0);
        let sourness = (acid_pct / 0.8).clamp(0.0, 1.0);
        let sweetness = (sugar_pct / 8.0).clamp(0.0, 1.0);
        let richness = (fat_pct / 25.0).clamp(0.0, 1.0);

        // Umami: mostly the glutamate already in the ingredients, plus the
        // concentration that comes with water loss, plus Maillard products.
        // A miso soup is intensely umami without browning a single thing.
        let concentration = (1.0 - self.food.moisture / moisture0).clamp(0.0, 1.0);
        let comp_umami = (umami_pct / 8.0).clamp(0.0, 1.0);
        let umami = (0.70 * comp_umami + 0.20 * concentration + 0.10 * aroma).clamp(0.0, 1.0);

        let doneness = ((core - 45.0) / 35.0).clamp(0.0, 1.0);

        Sensory {
            juiciness,
            tenderness,
            aroma,
            bitterness,
            saltiness,
            sourness,
            sweetness,
            umami,
            richness,
            smoothness: self.food.smoothness,
            doneness,
        }
    }
}
