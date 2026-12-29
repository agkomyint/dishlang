# Dish

A language for **programmable recipes**.

A recipe is a program. Running it simulates real cooking — heat, moisture, browning — and
the same program can later drive real hardware, because a recipe never names a device.

```
recipe RoastChicken {
  ingredient chicken: Poultry = 900 g
  ingredient oven: Vessel
  ingredient salt: Seasoning

  step prep {
    season(chicken, with: salt)
    place(chicken, in: oven)
  }

  step roast {
    hold_at(oven, at: 200 °C, for: 45 min)
    wait(until: 74 °C)
  }

  serve chicken
}
```

Change that `74` to `60` and the recipe **stops compiling**:

```
error (line 14): `chicken` (Poultry) must reach 74 °C, but this recipe only guarantees
60 °C — USDA: poultry 165 °F / 74 °C, all parts. Add `wait(until: 74 °C)`.
```

That is the point of the project: **food safety is a type rule, checked before you cook.**

## Status

Early, but real. It parses, type-checks, safety-checks, and simulates. The physics is a
placeholder — see [Limits](#limits).

## Three ideas

**1. Recipes state intent, never devices.**

```
heat(pan, power: 1.2 kW, until: 180 °C)
```

Whether that becomes a printed instruction, a simulation, or a GPIO write is decided by a
**driver**. That is what makes "works today, drives a cooker tomorrow" possible.

**2. Techniques are compositions, not keywords.**

`sear` is not in the grammar. It expands to `heat → place → wait`. Adding a cuisine never
means changing the syntax, which is how one small language can cover world cooking.

**3. The checker enforces the parts that can hurt you.**

Units, argument shape, and USDA safe internal temperatures — all at check time.

```
  recipe source (.dish)
          │
   lexer → parser → AST           pure
          │
   checker: units · shape · safety   pure
          │
   expand: techniques → primitives   pure
          │
   interpreter ──► trait Cooker      the effect boundary
          │
   ┌──────┴───────┬──────────────┐
   │ print        │ sim          │ hardware (later)
   │ human steps  │ physics      │ hob, oven, …
   └──────────────┴──────────────┘
```

## The type system

Every number carries a dimension, and every ingredient carries a class.

| Declared as | Initialised with | Safety rule |
|---|---|---|
| `Mass`, `Volume`, `Temperature`, `Power`, `Time` | same dimension only | — |
| `Vessel` | — | — |
| `Seasoning` | — | — |
| `Poultry` | mass | **error** below 74 °C |
| `GroundMeat` | mass | **error** below 71 °C |
| `Egg` | mass | **error** below 71 °C |
| `Meat` | mass | warning below 63 °C, warns without a rest |
| `Seafood` | mass | warning below 63 °C |
| `Vegetable`, `Grain`, `Fruit`, `Dairy`, `Liquid`, `Fat`, `Acid`, `Leavener`, `Sweetener` | mass or volume | none |

So these are all rejected before anything is cooked:

```
heat(pan, power: 20 °C, until: 180 °C)        → `power` expects Power but got Temperature
rest(steak, until: 250 g)                     → `until` expects Temperature but got Mass
steam(thigh, in: pan, for: 180 °C)            → `for` expects Time but got Temperature
serve pan                                     → only food can be served
serve chicken   (never cooked)                → served without being cooked at all
pineapple + gelatin                           → proteases digest gelatin; it will never set
tahini under `exclude sesame`                 → contains allergen `sesame`
```

## Tags: what cannot be mixed, and what cannot be served

Ingredients carry **tags** for properties the checker reasons about:

```
ingredient pineapple: Fruit = 200 g [proteolytic]
ingredient gelatin:   Food  = 10 g  [gelling]
ingredient tahini:    Food  = 60 g  [allergen:sesame]
```

`Acid` implies `acidic` and `Leavener` implies `leavener`, so you don't repeat yourself.

| Tag A | Tag B | Severity | Mechanism |
|---|---|---|---|
| `proteolytic` | `gelling` | **error** | proteases digest gelatin; it will never set |
| `proteolytic` | `milk_protein` | warning | proteases make milk proteins bitter |
| `acidic` | `milk_protein` | warning | acid curdles milk proteins |
| `salt` | `live_yeast` | warning | direct salt contact kills yeast |

And a recipe can promise what will never reach the plate:

```
recipe SesameFreeHummus {
  exclude sesame
  ingredient tahini: Food = 60 g [allergen:sesame]
}
```

```
error: `tahini` contains allergen `sesame`, which this recipe excludes
```

**What Dish refuses to encode:** shrimp + vitamin C, milk + fish, "food combining" — these are
myths with no mechanism. A compiler that repeats them is wrong with authority. Details:
[`docs/incompatibilities.md`](docs/incompatibilities.md).

### Why the checker demands an explicit core temperature

It cannot know a core temperature from "roast at 200 °C for 45 minutes" — oven air is not
food. So a recipe must state the core temperature it claims to reach, and the checker
verifies the claim against the class. A recipe that never states one has not proven
anything, and the language will not pretend it has.

### The medium-rare exception

USDA says whole-muscle beef reaches 63 °C. Dishs serve steak at 54 °C. Both are true, so
Dish **warns** rather than refusing, and says plainly that it is not a safety guarantee:

```
warning (line 6): `steak` (Meat) is served at 57 °C, below the USDA figure of 63 °C —
USDA: steaks, roasts, chops 145 °F / 63 °C + 3 min rest.
Allowed as a chef's choice; this is not a safety guarantee.
```

Poultry, ground meat and eggs get no such latitude. Details and sources:
[`docs/food-safety.md`](docs/food-safety.md).

## Cooking methods

Three families — dry heat, moist heat, combination — and the physically meaningful axis is
heat transfer: conduction, convection, radiation. Dish exposes 10 techniques as documented
compositions:

```
$ dish methods
technique    family        heat         max
sear         DryHeat       Conduction   260 °C
  Very hot pan, short time, surface only. Maillard starts around 140–150 °C.
  expands to: heat → place → wait
...
```

Two ceilings explain most of cooking, and both are in the model: **water cannot exceed
100 °C**, so moist heat cannot brown; and **Maillard starts near 140 °C**, so `browning`
only accumulates above it. Full taxonomy with sources:
[`docs/cooking-methods.md`](docs/cooking-methods.md).

## Primitives

| Primitive | Meaning |
|---|---|
| `heat(vessel, power, until)` | apply power until the surface reaches a temperature |
| `hold_at(vessel, at, for)` | hold a vessel at a temperature for a duration |
| `place(food, in)` / `remove(food, from)` | move food in or out of a vessel |
| `wait(until)` | cook to a core temperature, or hold for a duration |
| `stir(vessel)` | agitate |
| `rest(food, until)` | off the heat, finish by carryover |
| `cool(food, to)` | chill |
| `season(food, with)` | add seasoning |
| `combine(food, into)` | add to a vessel |

Techniques (`sear`, `pan_fry`, `deep_fry`, `roast`, `grill`, `boil`, `steam`, `poach`,
`braise`, `sous_vide`) expand into these.

## Vessels are appliances

A vessel declares what it can **do**, and each action declares what it **needs**. The checker
matches the two, so you cannot sear in an oven.

```
ingredient pan:  Vessel [conduction]
ingredient oven: Vessel [temperature_control]
ingredient pot:  Vessel [conduction, holds_liquid]
```

| Capability | Means | Required by |
|---|---|---|
| `conduction` | a hot surface food can touch | `heat`, `sear`, `pan_fry` |
| `holds_liquid` | can hold water | `boil`→`boil`, `steam`, `braise` |
| `holds_oil` | can hold hot oil | `deep_fry` |
| `temperature_control` | holds a set temperature | `hold_at`, `roast`, `sous_vide` |

```
$ dish check examples/wrong-appliance.dish
error (line 11): `oven` cannot do `heat` — it needs the `conduction` capability
(direct contact with a hot surface); declared: temperature_control
```

### Why steps are not functions

`step prep { … }` is a **label on a block**, not a function. Cooking is linear: you cannot
call a step twice in parallel, it takes no arguments and returns nothing. Steps exist so the
recipe reads like a procedure and so diagnostics can say "step sear".

What is genuinely missing is **sub-recipes** — a soup that calls `Stock`. Because cooking is
linear, that composition is *inlining with parameter substitution*, not a call: no recursion,
no returns, no parallel invocation. It is not built yet, and pretending otherwise would
invent semantics a kitchen does not have.

## Taste, and `dish test`

You cannot derive flavour from physics — but you can compute a **sensory profile** from state
the simulation already tracks, and then *assert* on it.

```
$ dish run examples/sear-steak.dish --driver sim
  taste profile  (proxies computed from state — not perception)
  juiciness   #################... 0.83
  tenderness  ##############...... 0.70
  aroma       ######.............. 0.31
  umami       #####............... 0.24
  saltiness   ################.... 0.79
  bitterness  .................... 0.00
  doneness    #######............. 0.35
  verdict: balanced
```

Because those are numbers, a recipe can make promises about them:

```
recipe SearSteak {
  expect(core, at_least: 54 °C)
  expect(juiciness, at_least: 0.70)
  expect(tenderness, at_least: 0.60)
  expect(duration, at_most: 15 min)
}
```

```
$ dish test examples/sear-steak.dish
  pass  core        at_least 54.0 °C    actual 57.2 °C
  pass  juiciness   at_least 0.70       actual 0.83
  pass  tenderness  at_least 0.60       actual 0.70
  pass  duration    at_most 900 s      actual 340 s
  all expectations met.
```

That is the test pipeline: change the recipe, run `dish test`, find out whether you made it
drier before you cook it. It already caught one: `roast-chicken.dish` is *safe* but the taste
model reports `verdict: dry`.

The three-protein tenderness model (myosin 40–52 °C, collagen >70 °C over hours, actin >73 °C)
is why a medium-rare steak is not called "underdone". Details and honest limits:
[`docs/taste.md`](docs/taste.md).

## One file, six outputs

The `.dish` file is the source of truth. Everything else is a rendering of it.

```
$ dish check  soup.dish                  # grammar, units, safety, conflicts, appliances
$ dish test   soup.dish                  # run the simulation, check the assertions
$ dish run    soup.dish --driver print   # numbered instructions in the terminal
$ dish run    soup.dish --driver sim     # temperature timeline + taste profile
$ dish render soup.dish --format html    # a publishable page
$ dish menu   soup.dish bread.dish       # combined profile + balance
$ dish plan   soup.dish --times 120      # demand sheet for a service
```

`dish render` is the answer to "who uses this besides programmers": an author writes Dish,
the reader gets a normal recipe page — ingredients, equipment, prose method, safety note and
taste profile, with no code in sight.

```
1. Heat the pot over 800 W until it reaches 110 °C.
2. Put the butter in the pot.
3. Put the onion in the pot.
4. Cook for 10 minutes.
```

See [`docs/language.md`](docs/language.md) for the complete vocabulary and grammar, and
[`docs/tomato-soup.html`](docs/tomato-soup.html) for a rendered example.

## Build and run

Rust 1.75+, no external crates.

```
cargo build
cargo test
cargo run -p dish-cli -- check examples/roast-chicken.dish
cargo run -p dish-cli -- check examples/unsafe-chicken.dish   # must fail
cargo run -p dish-cli -- run   examples/sear-steak.dish --driver print
cargo run -p dish-cli -- run   examples/sear-steak.dish --driver sim
cargo run -p dish-cli -- test  examples/sear-steak.dish
cargo run -p dish-cli -- methods
```

## Layout

```
crates/dish-core/     lexer, parser, AST, checker, expansion, effect trait, interpreter
crates/dish-sim/      lumped-capacitance heat model, state timeline
crates/dish-driver/   PrintDriver, SimDriver
crates/dish-cli/      the `dish` binary
examples/             recipes, including one that must be rejected
docs/                 cooking methods and food safety, with sources
data/pantry.toml      ingredients, tags and taste markers  (edit this, not the compiler)
data/cuisines.db      195 countries, 195 dishes, sourced
```

## Limits

Honest list, so nobody trusts this further than it deserves:

- **The physics is one-dimensional and uncalibrated.** Fourier conduction on a slab with 12
  nodes, literature thermal properties, and an empirical shape factor of 1.8 for bulky items.
  The structure is right; the constants have never seen a thermocouple. **Not safe for
  food-safety decisions.**
- **Taste is a proxy, not perception.** Nine numbers from state, uncalibrated against any
  sensory panel. Good for relative comparison, not absolute claims.
- **One moisture scalar.** Water is lumped across the piece, which over-dries long oven cooks.
- **Peak temperature only.** Real pasteurisation is time-at-temperature. Sous-vide is
  therefore modelled wrongly, conservatively.
- No danger-zone clock, no cross-contamination tracking.
- No pantry yet — ingredients are declared, not looked up.
- No `if`, no loops, no sub-recipes. Deliberately: semantics first.
- 10 techniques, not the full repertoire. `blanch`, `smoke`, `cure`, `ferment`, `reduce`,
  `temper` are compositions of existing primitives, each awaiting real parameters.
- No pressure cooking, which is the one addition that breaks the 100 °C ceiling.

The next real step is not more language. It is a thermocouple and a pan of water, so the
model has something true to be checked against.

## Design decisions

Recorded in [`LOG.md`](./LOG.md) as ADRs, including the reversal from Go to Rust and why.

## Whitepaper

[`docs/whitepaper.md`](docs/whitepaper.md) — what this is for, what it is **not** for, the
prior art (schema.org, Cooklang, FlavorDB, Cookidoo, Moley), where it is genuinely useful,
where it fails, and what would have to be true for it to matter.

[`docs/research-findings.md`](docs/research-findings.md) — the deep pass: pasteurisation is
computable from published D- and z-values, the FDA cooling curve is checkable, and the
existing market is logging software that cannot verify a recipe.

[`docs/taste.md`](docs/taste.md) — the sensory model: nine proxies, the three-protein
tenderness model, and why taste cannot be automated but tasting can be made reproducible.

[`docs/cuisines.md`](docs/cuisines.md) — ~50 national dishes across every continent with
their ingredient breakdown and taste shape, plus the `dish menu` balance check.

Short version: **the language is the cheap part, the checker is the product, and the physics
is the bottleneck.**

## License

Not chosen yet.
