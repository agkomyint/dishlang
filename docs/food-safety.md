# Food safety

Why this file exists: Dish makes a safety claim, so the claim needs a source and a stated
limit. Everything below is from USDA FSIS / FoodSafety.gov. Nothing here is a substitute
for a thermometer.

## Safe minimum internal temperatures

Source: FoodSafety.gov, *Cook to a Safe Minimum Internal Temperature*
(<https://www.foodsafety.gov/food-safety-charts/safe-minimum-internal-temperatures>,
last reviewed 2024-11-21).

| Food | Minimum | Rest | Dish type | Severity |
|---|---|---|---|---|
| Poultry — all parts, ground, stuffing | 74 °C / 165 °F | — | `Poultry` | **error** |
| Ground meat and sausage | 71 °C / 160 °F | — | `GroundMeat` | **error** |
| Egg dishes | 71 °C / 160 °F | — | `Egg` | **error** |
| Beef, pork, lamb, veal — steaks, roasts, chops | 63 °C / 145 °F | 3 min | `Meat` | warning |
| Fish and shellfish | 63 °C / 145 °F | — | `Seafood` | warning |
| Leftovers / reheated | 74 °C / 165 °F | — | `Food` | — |

Rest time matters because the interior continues to heat after the food leaves the heat
source. A 3-minute rest is part of the USDA rule for whole cuts, not a chef's flourish.

## The danger zone

Bacteria multiply fastest between **4 °C and 60 °C (40–140 °F)**, doubling in as little as
20 minutes. Food should not sit in that band for more than **2 hours** (1 hour above 32 °C
ambient).

Source: USDA FSIS, *"Danger Zone" (40 °F–140 °F)*
(<https://www.fsis.usda.gov/food-safety/safe-food-handling-and-preparation/food-safety-basics/danger-zone-40f-140f>).

## How Dish enforces this

The checker walks the recipe symbolically, tracking:

- which food is in which vessel,
- whether that vessel has been heated,
- **the highest core temperature the recipe explicitly guarantees**.

Then, at `serve`, it compares against the table above.

```
error (line 5): `chicken` (Poultry) must reach 74 °C, but this recipe only guarantees
60 °C — USDA: poultry 165 °F / 74 °C, all parts. Add `wait(until: 74 °C)`.
```

### Why the checker demands an explicit `wait(until:)`

It cannot know a core temperature from "roast at 200 °C for 45 minutes." Oven air
temperature is not food temperature. So the language requires recipes to state the core
temperature they claim to reach, and the checker verifies the claim against the class.

This is a deliberate restriction: **a recipe that never states a core temperature has not
proven anything**, and the language will not pretend it has.

## The medium-rare exception, stated honestly

USDA says whole-muscle beef should reach 63 °C. Dishs serve steak at 54 °C. Both of those
are true, and a language that silently picks one is lying to somebody.

Dish's rule:

- **Poultry, ground meat, eggs → error.** There is no safe alternative; the risk is not a
  matter of taste.
- **Whole cuts and fish → warning.** Serving below the USDA figure is allowed, loudly
  flagged, and explicitly labelled *not a safety guarantee*.

The distinction is not arbitrary: pathogens live on the *surface* of intact muscle, so a
seared exterior plus a 54 °C interior is a lower-risk proposition than the same
temperature in ground meat, where surface contamination is mixed throughout.

## What Dish does **not** do

- **No time-at-temperature model.** Pasteurisation is a function of both temperature and
  time (a chicken held at 60 °C for 30 minutes is safe; at 60 °C for 30 seconds it is not).
  The checker compares peak temperature only. This is conservative for poultry but wrong
  for sous-vide, where time is the whole point.
- **No cooling rule.** The 2-hour danger-zone limit is not enforced, because the model has
  no wall clock.
- **No cross-contamination tracking.** Nothing knows that the board used for raw chicken
  is now touching salad.
- **No allergen model.**
- **The simulation is not validated.** It is a placeholder. Never use it instead of a
  thermometer.

## Next

Time-at-temperature is the highest-value safety addition, because it is what sous-vide
actually relies on. It needs `wait(until:, for:)` and a pasteurisation table (D-value and
z-value per pathogen), not a new type.
