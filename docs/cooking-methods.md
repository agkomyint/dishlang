# Cooking methods

Why this file exists: the language must not invent technique names. Everything Dish
exposes has to trace back to how cooking actually works, or the simulation is fiction.

## The claim this file defends

**There are three families of heat application, and every named technique in world
cuisine belongs to one, or is a combination of two.**

That is what makes "cook every dish in the world" a tractable language problem. Soup,
steak, biryani, ramen, bread, curry — different parameters over the same primitives.

| Family | What transfers heat | Techniques |
|---|---|---|
| **Dry heat** | hot air, hot metal, radiant energy, or hot fat | sear, sauté, pan-fry, deep-fry, stir-fry, roast, bake, grill, broil |
| **Moist heat** | water, steam, stock | poach, simmer, boil, steam, blanch |
| **Combination** | dry then moist, or moist then dry | braise, stew, sous-vide |

Sources: Culinary Institute of America, *3 Types of Cooking Methods*
(<https://www.ciachef.edu/blog/3-types-of-cooking-methods-foods-love/>); Auguste Escoffier
School of Culinary Arts, *25 Cooking Techniques Every Cook Should Know*
(<https://www.escoffier.edu/blog/culinary-arts/techniques-every-cook-should-know/>).

Note the awkward case: **frying is a dry-heat method** even though oil is a liquid, because
no water is the cooking medium. The classification is about the heat medium, not about
whether something is wet.

## The axis that actually matters: heat transfer

Culinary families are useful to humans. For a simulation, the physically meaningful axis
is *how* heat arrives, because each mode needs a different equation.

| Mode | Mechanism | Kitchen examples |
|---|---|---|
| **Conduction** | direct contact between solids | pan-searing, griddle, contact grill |
| **Convection** | a moving fluid carries heat | oven air, deep-fryer oil, simmering water, steam |
| **Radiation** | electromagnetic, no medium | flame, glowing element, infrared, microwave |

Source: WebstaurantStore, *Types of Heat Transfer in Cooking*
(<https://www.webstaurantstore.com/blog/4340/types-of-heat-transfer-in-cooking.html>).

Real cooking uses all three at once: an oven heats the surface by radiation from the
element and walls, convection moves the air, and conduction carries heat inward through
the food. Dish models them one at a time, and says so.

## Two temperature ceilings that explain most of cooking

1. **Water cannot exceed 100 °C at sea level.** So moist heat cannot brown. Anything
   browned was, at that moment, dry-heat cooking. This is why braising sears first.
2. **Maillard browning starts around 140–150 °C** at the surface. Below that you get
   cooking without crust.

Both are encoded in the model: `browning` only accumulates above 140 °C, and the `boil`
technique targets 100 °C.

## Techniques Dish exposes

`dish methods` prints this table from `crates/dish-core/src/methods.rs`, which is the
single source of truth.

| Technique | Family | Transfer | Ceiling | Expands to |
|---|---|---|---|---|
| `sear` | dry | conduction | 260 °C | heat → place → wait |
| `pan_fry` | dry | conduction | 200 °C | heat → place → wait |
| `deep_fry` | dry | convection | 200 °C | heat → place → wait |
| `roast` | dry | convection | 250 °C | place → hold_at |
| `grill` | dry | radiation | 300 °C | heat → place → wait |
| `boil` | moist | convection | 100 °C | heat |
| `steam` | moist | convection | 100 °C | heat → place → wait |
| `poach` | moist | convection | 95 °C | heat → place → wait |
| `braise` | combination | convection | 100 °C | heat → place → wait → hold_at |
| `sous_vide` | combination | convection | 100 °C | place → hold_at |

The right-hand column is the important one. **Techniques are compositions, not syntax.**
That is why adding a cuisine never means changing the grammar.

## What this file does *not* claim

- The ceilings are typical, not universal. Altitude changes the boiling point; a pressure
  cooker raises it to ~120 °C, which is exactly why it can brown and braise in minutes.
- Many techniques are missing (`blanch`, `smoke`, `cure`, `ferment`, `temper`, `reduce`).
  Each is a composition of existing primitives, and each needs its own parameters before
  it is worth adding.
- "Family" is a teaching taxonomy, not physics. The simulation uses transfer mode.

## Next

Pressure cooking is the highest-value addition, because it breaks the 100 °C ceiling that
the current model hard-codes. It needs a `Pressure` type and a saturation-temperature
table, not a new keyword.
