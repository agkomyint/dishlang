# Scale, supply, and the farm

What changes when a recipe is cooked for 4 people versus 400, and what Dish should add next.

## The principle

**Scale changes cooking qualitatively, not just numerically.** Doubling a recipe does not
double a cooking time; it more than quadruples the distance from the centre to the surface,
so heat takes longer to arrive and the food spends longer in the danger zone.

A language that only multiplies numbers is wrong at scale. That is the gap worth closing, and
it is the one place a recipe compiler can beat a human with a calculator.

## What is now in the language

### `serves`

```
recipe TomatoSoup {
  serves 4
  ...
}
```

Now `--covers` is exact:

```
$ dish plan tomato-soup.dish --covers 120
  tomato   24.00 kg      # 800 g × 30
  onion     4.50 kg
  stock    15.00 l
```

Before, `--times 30` made the author do the division. Now the recipe knows its own yield.

### `danger_zone`

The danger zone is a **clock**, not a temperature: 4–60 °C, two hours maximum
([USDA FSIS][dz]). The simulation now accumulates time in that band, and a recipe can assert
on it:

```
expect(danger_zone, at_most: 2 h)
```

That is the single most important safety rule in food service, and it is the one that fails
first when you scale up.

## What big-batch cooking actually needs

| Operation | Rule | Status |
|---|---|---|
| Cooling | 57 → 21 °C in 2 h, then to 5 °C in 6 h total | **not modelled** |
| Reheating | to 57 °C within 2 h | **not modelled** |
| Hot holding | ≥ 57 °C | **not modelled** |
| Cold holding | ≤ 5 °C | **not modelled** |
| Danger-zone dwell | ≤ 2 h cumulative | **done** |
| Cross-contamination | sanitise between raw and ready-to-eat | **not modelled** |

The cooling rule is the one that bites. A 200 L pot of stock cannot be cooled in a walk-in
overnight — it needs an ice paddle, shallow pans, or a blast chiller. **That is a physics
problem the language can actually check**, and nothing else on the market does.

## Ranked proposals

### P0 — Scale-aware geometry

Today the model derives thickness from mass with an isometric assumption and a fudge factor.
At scale that breaks: a 500 L kettle is not a scaled-up saucepan.

Add `volume` as the geometry driver, and model three shapes (slab, cylinder, sphere) chosen
by vessel class. Then cooling and heating times become real predictions instead of a guess.

**Why first:** every other scale feature depends on it.

### P0 — Timed constraints

```
cool(stock, to: 5 °C, within: 6 h)
reheat(soup, to: 74 °C, within: 2 h)
hot_hold(soup, at: 57 °C)
```

The checker can then prove a schedule meets the FDA rule, or fail the build. This is the
single most defensible feature in the project: **a recipe that cannot be cooled safely at
that batch size does not compile.**

### P1 — Cross-contamination as vessel state

Vessels already carry state (capabilities, and tags cleared by heat). Extend it: a board
used for raw chicken is `contaminated` until `sanitize(board)` clears it.

```
place(chicken, on: board)      # board becomes contaminated
place(salad,   on: board)      # error: board is contaminated
sanitize(board)                # clears it
```

Same machinery as bromelain denaturing. Novel, cheap, and it prevents a real class of
outbreak.

### P1 — Yield loss

```
ingredient onion: Vegetable = 1 kg [trim: 85%]
```

Peeling and trim mean 1 kg of onions yields 850 g of usable product. Chefs cost on yield, not
on purchase weight. Without it, every cost figure Dish produces is wrong by 10–25 %.

### P2 — Cost and supplier in the pantry

`butter` gains a price per kg and a supplier. Then `dish plan` prints **money**, not grams:

```
  butter    4.80 kg   £38.40   (supplier: Dairy Co)
  total              £412.60
```

This is the feature that turns the project into something a business would pay for.

### P2 — Seasonality and substitution

- `tomato` has months. A menu can warn that a dish is out of season.
- `substitute(butter -> ghee)` with a stated taste delta, so the taste profile updates and the
  author sees the consequence.

Substitution with a *taste consequence* is genuinely novel: no recipe format models it.

### P3 — Lot traceability

Each ingredient carries a lot id; the recipe records which lots went in. Then a recall is a
query, not a week of paperwork. This is a real regulatory direction (US FSMA 204), and it is
almost free once ingredients are structured.

### P3 — The farmer's side

The interesting inversion: if a menu and a covers forecast are known, then the **demand for
produce over a year is computable**. That is a crop plan:

```
$ dish plan --menu spring.dish --covers 120 --weeks 12 --by-farm
  tomatoes   2.9 t over 12 weeks — plant 340 plants
  onions     1.1 t — plant 0.4 ha
```

Nobody connects recipe demand to planting schedules. The same language that tells a kitchen
what to buy could tell a farm what to grow. That is the innovation worth chasing, and it is
only possible because recipes are structured.

## What not to add

| Tempting | Why not |
|---|---|
| `if` / loops | The recipe is a plan, not a program. Branching belongs in the driver. |
| Staff scheduling | Different product. |
| Invoicing, payroll | Different product. |
| A UI | Different product. |
| Nutrition analysis | A data problem with legal exposure; use a database. |
| Taste *quality* scores | Perception is not computable. Proxies only. |

The discipline is the same as the grammar's: every addition must be something the **checker**
can use. If it is only data, it belongs in the pantry. If it is only presentation, it belongs
in a driver.

## The honest gap

Everything above assumes the physics is calibrated. It is not. Geometry is an approximation
with a shape factor, thermal properties are literature values, and no thermocouple has ever
touched this model. **Scale features built on an uncalibrated model produce confident wrong
answers**, which is worse than no answers.

Order of work, honestly: calibrate → geometry → timed constraints → everything else.

[dz]: https://www.fsis.usda.gov/food-safety/safe-food-handling-and-preparation/food-safety-basics/danger-zone-40f-140f
