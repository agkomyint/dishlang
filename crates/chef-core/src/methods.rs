//! Cooking methods, as used by the language.
//!
//! Everything here is sourced from culinary-school classification (CIA, Escoffier)
//! rather than invented. The important structural claim: **there are only three
//! families of heat application**, and every named technique in world cuisine is a
//! member of one of them, or a combination of two.
//!
//! | Family | Heat transfer | Techniques |
//! |---|---|---|
//! | Dry heat | conduction (contact), convection (air/fat), radiation (IR/flame) | sear, sauté, pan-fry, deep-fry, stir-fry, roast, bake, grill, broil |
//! | Moist heat | convection through water/steam | poach, simmer, boil, steam, blanch |
//! | Combination | dry then moist | braise, stew, sous-vide (moist then dry) |
//!
//! Sources:
//! - Culinary Institute of America, "3 Types of Cooking Methods"
//!   https://www.ciachef.edu/blog/3-types-of-cooking-methods-foods-love/
//! - Auguste Escoffier School of Culinary Arts, "25 Cooking Techniques"
//!   https://www.escoffier.edu/blog/culinary-arts/techniques-every-cook-should-know/
//! - WebstaurantStore, "Types of Heat Transfer in Cooking"
//!   https://www.webstaurantstore.com/blog/4340/types-of-heat-transfer-in-cooking.html

#![allow(dead_code)]

/// How heat physically reaches the food. This is the axis that actually matters
/// to a simulation — much more than the marketing name of the technique.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Transfer {
    /// Direct contact with a hot solid: pan, griddle, stone.
    Conduction,
    /// Moving fluid: air in an oven, oil in a fryer, water in a pot.
    Convection,
    /// Electromagnetic: flame, glowing element, infrared, microwave.
    Radiation,
}

/// The three culinary families.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    DryHeat,
    MoistHeat,
    Combination,
}

/// A named technique. `primitives` is the expansion the interpreter performs —
/// this is why the language does not need a keyword per cuisine.
pub struct Technique {
    pub name: &'static str,
    pub family: Family,
    pub transfer: Transfer,
    /// Maximum achievable temperature of the medium, in °C. Water caps at 100
    /// at sea level, which is why moist heat cannot brown.
    pub medium_max_c: f64,
    pub primitives: &'static str,
    pub note: &'static str,
}

pub const TECHNIQUES: &[Technique] = &[
    // ---- Dry heat ----
    Technique {
        name: "sear",
        family: Family::DryHeat,
        transfer: Transfer::Conduction,
        medium_max_c: 260.0,
        primitives: "heat → place → wait",
        note: "Very hot pan, short time, surface only. Maillard starts around 140–150 °C.",
    },
    Technique {
        name: "pan_fry",
        family: Family::DryHeat,
        transfer: Transfer::Conduction,
        medium_max_c: 200.0,
        primitives: "heat → place → wait",
        note: "Moderate fat, more contact than searing, cooks through.",
    },
    Technique {
        name: "deep_fry",
        family: Family::DryHeat,
        transfer: Transfer::Convection,
        medium_max_c: 200.0,
        primitives: "heat → place → wait",
        note: "Oil as the heat medium. 160–190 °C typical; water in food limits core temperature near 100 °C.",
    },
    Technique {
        name: "roast",
        family: Family::DryHeat,
        transfer: Transfer::Convection,
        medium_max_c: 250.0,
        primitives: "place → hold_at",
        note: "Oven, dry air, no liquid. Browning on the surface, gentle core rise.",
    },
    Technique {
        name: "grill",
        family: Family::DryHeat,
        transfer: Transfer::Radiation,
        medium_max_c: 300.0,
        primitives: "heat → place → wait",
        note: "Radiant heat from below plus conduction from the bars.",
    },
    // ---- Moist heat ----
    Technique {
        name: "boil",
        family: Family::MoistHeat,
        transfer: Transfer::Convection,
        medium_max_c: 100.0,
        primitives: "heat",
        note: "Vigorous. Water cannot exceed 100 °C at sea level, so it cannot brown.",
    },
    Technique {
        name: "steam",
        family: Family::MoistHeat,
        transfer: Transfer::Convection,
        medium_max_c: 100.0,
        primitives: "heat → place → wait",
        note: "Latent heat transfer, faster than boiling for many vegetables, no leaching.",
    },
    Technique {
        name: "poach",
        family: Family::MoistHeat,
        transfer: Transfer::Convection,
        medium_max_c: 95.0,
        primitives: "heat → place → wait",
        note: "70–85 °C liquid. Delicate proteins; no agitation.",
    },
    // ---- Combination ----
    Technique {
        name: "braise",
        family: Family::Combination,
        transfer: Transfer::Convection,
        medium_max_c: 100.0,
        primitives: "heat → place → wait → hold_at",
        note: "Sear first for flavour, then low liquid, covered, long time. Collagen → gelatin needs time at 70–90 °C.",
    },
    Technique {
        name: "sous_vide",
        family: Family::Combination,
        transfer: Transfer::Convection,
        medium_max_c: 100.0,
        primitives: "place → hold_at → (sear)",
        note: "Sealed, precise water bath, then browned after. Pasteurisation is time-at-temperature, not just peak.",
    },
];
