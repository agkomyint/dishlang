# Language reference

Everything an author needs to write a `.dish` file. If it is not in here, the language does
not have it.

## Grammar

```ebnf
recipe      := "recipe" IDENT "{" item* "}"
item        := ingredient | step | serve | serves | exclude | expect

ingredient  := "ingredient" IDENT ":" type ("=" value)? taglist? ";"?
taglist     := "[" tag ("," tag)* "]"
tag         := IDENT (":" IDENT)?

step        := "step" IDENT "{" action* "}"
action      := IDENT "(" args? ")" ";"?
args        := arg ("," arg)*
arg         := IDENT ":" value | value

value       := NUMBER unit? | STRING | IDENT
unit        := IDENT

serve       := "serve" IDENT ";"?
serves      := "serves" NUMBER ";"?
exclude     := "exclude" IDENT ("," IDENT)* ";"?
expect      := "expect" "(" IDENT ("," IDENT ":" value)? ")" ";"?
```

Comments start with `#`. Semicolons are optional. Whitespace is insignificant.

## Types

Every ingredient declares a type. The type decides what the checker allows and what safety
rule applies.

| Type | Initialised with | Safety rule |
|---|---|---|
| `Mass` `Volume` `Temperature` `Power` `Time` | the same dimension | — |
| `Vessel` | nothing; takes capability tags | — |
| `Seasoning` | mass | — |
| `Poultry` | mass | **error** below 74 °C |
| `GroundMeat` | mass | **error** below 71 °C |
| `Egg` | mass | **error** below 71 °C |
| `Meat` | mass | warning below 63 °C; warns without a rest |
| `Seafood` | mass | warning below 63 °C |
| `Dairy` `Vegetable` `Grain` `Fruit` `Liquid` `Fat` `Acid` `Leavener` `Sweetener` `Food` | mass, or volume for liquids | none |

`Acid` implies the `acidic` tag. `Leavener` implies `leavener`.

## Units

| Dimension | Units |
|---|---|
| Mass | `g` `kg` |
| Volume | `ml` `l` |
| Temperature | `°C` |
| Power | `W` `kW` |
| Time | `s` `min` `h` |

A bare number with no unit is dimensionless — used for taste assertions like `0.6`.

## Tags

Tags on an ingredient carry properties the checker reasons about. Some come free from the
pantry if the ingredient name is known.

| Tag | Meaning |
|---|---|
| `proteolytic` | contains an enzyme that digests protein (bromelain, papain, actinidin) |
| `gelling` | sets into a gel (gelatin, agar) |
| `milk_protein` | will curdle when acidified |
| `live_yeast` | killed by direct salt contact |
| `salt` | salty |
| `acidic` | implied by type `Acid` |
| `allergen:<name>` | e.g. `allergen:sesame`, `allergen:peanut` |
| `conduction` | vessel: a hot surface food can touch |
| `holds_liquid` | vessel: can hold water |
| `holds_oil` | vessel: can hold hot oil |
| `temperature_control` | vessel: holds a set temperature |

## Actions

### Primitives

| Action | Arguments | Requires |
|---|---|---|
| `heat` | `vessel`, `power: Power`, `until: Temperature` | vessel `conduction` |
| `hold_at` | `vessel`, `at: Temperature`, `for: Time` | vessel `temperature_control` |
| `place` | `food`, `in: Vessel` | — |
| `remove` | `food`, `from: Vessel` | — |
| `wait` | `until: Temperature` or `until: Time` | — |
| `stir` | `vessel` | — |
| `rest` | `food`, `until: Temperature` | — |
| `cool` | `food`, `to: Temperature` | — |
| `season` | `food`, `with: Seasoning` | — |
| `combine` | `food`, `into: Vessel` | — |
| `blend` | `food` | — |
| `dry` | `food` — removes surface water so it can brown | — |
| `temper` | `food`, `to: Temperature` — before cooking | — |
| `chop` | `food`, `size: "dice"` / `"mince"` / `"slice"` | — |
| `fry` | `vessel`, `at: Temperature`, `for: Time` | vessel `holds_oil` |
| `request` | `item`, `qty: Mass` or `Volume` | — |

### Techniques

Techniques are compositions. They expand into primitives, so they cost the grammar nothing.

| Technique | Arguments | Expands to |
|---|---|---|
| `sear` | `food`, `in: Vessel`, `power: Power`, `until: Temperature` | heat → place → wait |
| `boil` | `vessel`, `power: Power` | heat |
| `steam` | `food`, `in: Vessel`, `for: Time` | heat → place → wait |
| `braise` | `food`, `in: Vessel`, `until: Temperature`, `for: Time` | heat → place → wait → hold_at |
| `roast` | `food`, `in: Vessel`, `at: Temperature`, `for: Time` | place → hold_at |
| `sous_vide` | `food`, `in: Vessel`, `at: Temperature`, `for: Time` | place → hold_at |
| `deep_fry` | `food`, `in: Vessel`, `at: Temperature`, `for: Time` | place → fry |

## Assertions

`expect` makes a recipe testable. `dish test` runs the simulation and checks each one.

| Target | Dimension | Meaning |
|---|---|---|
| `core` | Temperature | final core temperature |
| `surface` | Temperature | peak surface temperature |
| `duration` | Time | total simulated time |
| `danger_zone` | Time | seconds the core spent between 4 and 60 °C |
| `browning` | number 0–1 | Maillard development |
| `moisture` | number 0–1 | retained water |
| `juiciness` `tenderness` `aroma` `umami` `richness` `saltiness` `sourness` `sweetness` `bitterness` `doneness` | number 0–1 | sensory proxies |
| `safe` | — | final core meets the class minimum |

Comparisons are `at_least` or `at_most`.

### Predict and measure are not the same thing

A simulation must never claim a measurement. The language separates them:

| Keyword | Means | Effect |
|---|---|---|
| `expect(t, at_least: X)` | **assert** — a requirement | failing it fails the build |
| `predict(t, value: X)` | **predict** — what the author expects the model to say | drift beyond 10 % is reported |
| `measure(t, value: X)` | **measure** — an observation from a real cook | compared to the prediction; never fails |

```
predict(aroma, value: 0.89)     # model should say 0.89
measure(core, value: 94 °C)     # I measured 94 °C with a probe
```

`measure` is how the model gets calibrated: it records the error instead of hiding it.

## A complete recipe

```
# Tomato soup — an author's file, start to finish.

recipe TomatoSoup {
  ingredient tomato: Fruit = 800 g
  ingredient onion: Vegetable = 150 g
  ingredient stock: Liquid = 500 ml
  ingredient butter: Fat = 40 g
  ingredient salt: Seasoning = 12 g
  ingredient pot: Vessel [conduction, holds_liquid]

  step sweat {
    heat(pot, power: 800 W, until: 110 °C)
    place(butter, in: pot)
    place(onion, in: pot)
    wait(until: 10 min)
  }

  step build {
    combine(tomato, into: pot)
    combine(stock, into: pot)
    season(tomato, with: salt)
    wait(until: 25 min)
  }

  serve tomato

  expect(saltiness, at_least: 0.60)
  expect(umami, at_least: 0.40)
  expect(duration, at_most: 45 min)
}
```

## The author's loop

```
$ dish check  soup.dish      # grammar, units, safety, conflicts, appliances
$ dish test   soup.dish      # run the simulation, check the assertions
$ dish run    soup.dish --driver print     # instructions in the terminal
$ dish run    soup.dish --driver sim       # temperature timeline + taste profile
$ dish render soup.dish --format html      # a publishable page
$ dish menu   soup.dish bread.dish         # combined profile + balance
$ dish plan   soup.dish --times 120       # demand sheet for a service
```

One file, six outputs. The `.dish` file is the source of truth; everything else is a
rendering of it.

## What the language does not have

- No `if`, no loops, no variables. Steps are sequential blocks.
- No sub-recipes yet. Composition would be inlining with parameters, because cooking is
  linear — no recursion, no returns.
- No quantities as variables: every number is written literally.
- No parallel steps. A kitchen has one cook.
