//! Pathogen lethality: the D/z model.
//!
//! Safety is not a temperature, it is a temperature held for a time. The standard
//! model is first-order death kinetics:
//!
//! ```text
//! rate(T)  = 10^((T − T_ref) / z) / D_ref      log reductions per second
//! total    = ∫ rate(T(t)) dt                    over the whole cook
//! ```
//!
//! Constants are published values, not invented. Sources: Baldwin, *A Practical
//! Guide to Sous Vide Cooking* (Appendix A) and *Sous Vide Cooking: A Review*,
//! Int. J. Gastronomy and Food Science 2012; USDA FSIS target reductions.

/// One pathogen, for one food class.
#[derive(Clone, Copy, Debug)]
pub struct Pathogen {
    pub name: &'static str,
    /// D-value at the reference temperature, **minutes**.
    pub d_ref_min: f64,
    pub t_ref_c: f64,
    /// Temperature rise that divides the D-value by ten.
    pub z_c: f64,
    /// Log reductions required to consider the food safe.
    pub target_log: f64,
}

/// No lethality is credited below this temperature. Baldwin's conservative
/// calculators do the same, because the extrapolation becomes fiction.
pub const NO_CREDIT_BELOW_C: f64 = 54.4;

/// The D/z relationship is only valid over a modest range. Above this the
/// exponential explodes — a 200 °C sear would report 10^29 log reductions, which
/// is arithmetic, not science. Baldwin caps the assessed range the same way.
pub const MAX_CREDIT_ABOVE_C: f64 = 70.0;

/// Beyond this the food is sterile and further counting is meaningless.
pub const MAX_LOGGED_REDUCTION: f64 = 12.0;

impl Pathogen {
    /// Log reductions achieved by holding at `temp_c` for `seconds`.
    pub fn log_reduction(&self, temp_c: f64, seconds: f64) -> f64 {
        if temp_c < NO_CREDIT_BELOW_C || seconds <= 0.0 {
            return 0.0;
        }
        let t = temp_c.clamp(NO_CREDIT_BELOW_C, MAX_CREDIT_ABOVE_C);
        let d_seconds = self.d_ref_min * 60.0;
        let rate = 10f64.powf((t - self.t_ref_c) / self.z_c) / d_seconds;
        rate * seconds
    }
}

// ---- poultry (O'Bryan et al. 2006, via Baldwin) ----
const POULTRY_SALMONELLA: Pathogen = Pathogen {
    name: "Salmonella",
    d_ref_min: 4.68,
    t_ref_c: 60.0,
    z_c: 6.45,
    target_log: 7.0,
};

const POULTRY_LISTERIA: Pathogen = Pathogen {
    name: "Listeria",
    d_ref_min: 5.94,
    t_ref_c: 60.0,
    z_c: 5.66,
    target_log: 6.0,
};

// ---- beef (via Baldwin) ----
const BEEF_SALMONELLA: Pathogen = Pathogen {
    name: "Salmonella",
    d_ref_min: 13.18,
    t_ref_c: 55.0,
    z_c: 7.58,
    target_log: 6.5,
};

const BEEF_ECOLI: Pathogen = Pathogen {
    name: "E. coli O157:H7",
    d_ref_min: 19.35,
    t_ref_c: 55.0,
    z_c: 4.87,
    target_log: 5.0,
};

const BEEF_LISTERIA: Pathogen = Pathogen {
    name: "Listeria",
    d_ref_min: 12.66,
    t_ref_c: 55.0,
    z_c: 9.22,
    target_log: 6.0,
};

// ---- ground beef (Juneja et al. 2001, via Baldwin) ----
const GROUND_SALMONELLA: Pathogen = Pathogen {
    name: "Salmonella",
    d_ref_min: 5.48,
    t_ref_c: 60.0,
    z_c: 6.0,
    target_log: 6.5,
};



static POULTRY: &[Pathogen] = &[POULTRY_SALMONELLA, POULTRY_LISTERIA];
static MEAT: &[Pathogen] = &[BEEF_SALMONELLA, BEEF_ECOLI, BEEF_LISTERIA];
static GROUND: &[Pathogen] = &[GROUND_SALMONELLA];





/// Where the pathogens are, for a given class.
///
/// Whole muscle is contaminated on the outside, so a seared surface plus a cool
/// interior is acceptable — which is why a rare steak is safe and rare ground
/// beef is not. Ground meat and poultry must reach lethality through the core.
pub fn contamination_is_surface(class: &str) -> bool {
    class == "Meat"
}

/// Which pathogens matter for a food class.
pub fn pathogens_for(class: &str) -> &'static [Pathogen] {
    match class {
        "Poultry" => POULTRY,
        "Meat" => MEAT,
        "GroundMeat" => GROUND,
        // Fish and eggs have no published log-reduction target: the FDA standard
        // for fish is a *temperature* (63 °C for 15 s), which the static checker
        // already enforces. Inventing a log target here would be fabrication.
        "Seafood" | "Egg" => &[],
        _ => &[],
    }
}

/// What the cook actually achieved, per pathogen.
#[derive(Clone, Copy, Debug)]
pub struct SafetyResult {
    pub name: &'static str,
    pub achieved: f64,
    pub target: f64,
}

impl SafetyResult {
    pub fn pass(&self) -> bool {
        self.achieved + 1e-9 >= self.target
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The published figure: 6.5-log Salmonella in ground beef takes
    /// 6.5 × D₆₀ = 6.5 × 5.48 = 35.62 minutes at 60 °C.
    #[test]
    fn ground_beef_matches_the_published_time() {
        let p = GROUND_SALMONELLA;
        let minutes = p.target_log * p.d_ref_min;
        let achieved = p.log_reduction(60.0, minutes * 60.0);
        assert!(
            (achieved - 6.5).abs() < 1e-6,
            "expected 6.5 log, got {achieved}"
        );
    }

    /// One z-value hotter divides the time by ten.
    #[test]
    fn a_z_step_is_ten_times_faster() {
        let p = GROUND_SALMONELLA;
        let at_ref = p.log_reduction(60.0, 60.0);
        let at_z = p.log_reduction(60.0 + p.z_c, 60.0);
        assert!((at_z / at_ref - 10.0).abs() < 1e-6);
    }

    /// Below the floor, nothing is credited — otherwise long warm holds would
    /// accumulate a false safety margin.
    #[test]
    fn no_credit_below_the_floor() {
        let p = GROUND_SALMONELLA;
        assert_eq!(p.log_reduction(54.0, 3600.0), 0.0);
        assert!(p.log_reduction(54.4, 3600.0) > 0.0);
    }

    /// Above the cap the rate stops growing, so a sear cannot report 10^29 log.
    #[test]
    fn above_the_cap_the_rate_is_frozen() {
        let p = GROUND_SALMONELLA;
        let at_cap = p.log_reduction(MAX_CREDIT_ABOVE_C, 60.0);
        let far_above = p.log_reduction(250.0, 60.0);
        assert!((at_cap - far_above).abs() < 1e-9);
    }

    /// A poultry cook at 74 °C passes; at 60 °C for the same time it does not.
    #[test]
    fn poultry_needs_more_than_sixty_degrees() {
        let salmonella = POULTRY_SALMONELLA;
        assert!(salmonella_at(salmonella, 74.0).pass());
        assert!(!salmonella_at(salmonella, 60.0).pass());
    }

    fn salmonella_at(p: Pathogen, temp: f64) -> SafetyResult {
        SafetyResult {
            name: p.name,
            achieved: p.log_reduction(temp, 600.0),
            target: p.target_log,
        }
    }
}
