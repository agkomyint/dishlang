# Chef

A language for **programmable recipes**.

A recipe is a program. Running it simulates real cooking — heat, moisture, browning — and
the same program can later drive real hardware, because a recipe never names a device.

```
recipe SearSteak {
  ingredient steak: Food = 250 g
  ingredient pan: Vessel

  step heat_pan {
    heat(pan, power: 1.2 kW, until: 180 °C)
  }

  step sear {
    place(steak, in: pan)
    wait(until: 54 °C)
  }

  step finish {
    rest(steak, until: 57 °C)
  }

  serve steak
}
```

```
$ chef run examples/sear-steak.chef --driver sim
recipe `SearSteak` — 2 ingredient(s), 3 step(s)

  simulation timeline
     time     pan   surface     core   browning  moisture
   ------   -----   -------   ------   --------  --------
      30s    135°       87°     6.3°       0.00      0.75
      90s    191°      173°    15.7°       0.14      0.62
     180s    195°      168°    31.8°       0.73      0.28
     330s    195°      166°    54.1°       1.00      0.00
     354s    137°      153°    57.1°       1.00      0.00

  final: core 57.1 °C, surface 152.8 °C, browning 1.00, moisture 0.00
```

## Status

Early, but real. It parses, type-checks, and simulates. It does **not** yet model
conduction through a solid, evaporation, or Maillard kinetics properly — see
[Limits](#limits).

## The one idea that matters

A recipe states an **intent**, not a device:

```
heat(pan, power: 1.2 kW, until: 180 °C)
```

Whether that becomes a printed instruction, a simulation, or a GPIO write is decided by a
**driver**. That is what makes "works today, drives a cooker tomorrow" possible without
rewriting the language.

```
  recipe source (.chef)
          │
   lexer → parser → AST           pure
          │
   checker: units + shape         pure
          │
   interpreter ──► trait Cooker   the effect boundary
          │
   ┌──────┴───────┬──────────────┐
   │ print        │ sim          │ hardware (later)
   │ human steps  │ physics      │ hob, oven, …
   └──────────────┴──────────────┘
```

## Why the checker matters

Every number carries a dimension. `250 g` and `180 °C` are different types, so this is
rejected before anything is cooked:

```
heat(pan, power: 20 °C, until: 180 °C)
  → line 4: `power` expects Power but got Temperature
```

A missing argument, an unknown action, an undeclared ingredient, serving a pan — all
caught at check time. See [`crates/chef-core/tests/checker.rs`](crates/chef-core/tests/checker.rs);
the tests are the spec.

## Small language, large pantry

The grammar is deliberately tiny — ingredients, steps, actions, quantities, serve. It is
not meant to grow into a list of cuisines. Soup and steak are both *heat + water + time*
with different parameters, so world cuisine is covered by **composition**, and by growing
the pantry (ingredient definitions, techniques, physics parameters) rather than the syntax.

Action vocabulary today:

| Action | Meaning |
|---|---|
| `heat(vessel, power, until)` | apply power until the surface reaches a temperature |
| `place(food, in: vessel)` | put food into a vessel |
| `wait(until)` | cook until a core temperature, or hold for a duration |
| `stir(vessel)` | agitate |
| `rest(food, until)` | off the heat, finish by carryover |

## Build and run

Rust 1.75+ (no external crates).

```
cargo build
cargo test
cargo run -p chef-cli -- check examples/sear-steak.chef
cargo run -p chef-cli -- run   examples/sear-steak.chef --driver print
cargo run -p chef-cli -- run   examples/sear-steak.chef --driver sim
```

## Layout

```
crates/chef-core/     lexer, parser, AST, checker, effect trait, interpreter   (pure)
crates/chef-sim/      lumped-capacitance heat model, state timeline
crates/chef-driver/   PrintDriver, SimDriver
crates/chef-cli/      the `chef` binary
examples/             recipes
```

## Limits

Honest list, so nobody trusts this further than it deserves:

- **The physics is a placeholder.** Two nodes, surface and core, tuned by eye for a 250 g
  steak. It is not measured, not validated, and **not safe for food-safety decisions**.
- No conduction through a solid, no evaporation cooling, no Maillard kinetics, no pH.
- No pantry yet — ingredients are declared, not looked up.
- No `if`, no loops, no sub-recipes. Deliberately: semantics first.
- Windows console is assumed UTF-8 for `°`.

The next real step is not more language. It is a thermocouple and a pan of water, so the
model has something true to be checked against.

## Design decisions

Recorded in [`LOG.md`](./LOG.md) as ADRs, including the reversal from Go to Rust and why.

## License

Not chosen yet.
