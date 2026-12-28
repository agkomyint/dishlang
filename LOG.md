# Build Log

Small, dated notes on what changed, what broke, and what I learned. Newest first.

## 2026-12-29 — ADR 002: Rust, with a hardware-agnostic effect boundary

**Supersedes ADR 001 (Go).** ADR 001 was written for a toy tree-walking interpreter.
The actual goal is different: Chef programs describe **real cooking that people eat**,
with a physical simulation of heat, moisture and browning — and the language must be
able to drive real cooking hardware later without being rewritten.

**Decided:** Chef's reference implementation is written in **Rust**, structured as a
pure core behind an effect boundary.

**Why the goal changed the answer.**
- **Units at compile time.** Cooking's #1 bug class is unit confusion (g vs ml, °C vs °F,
  power vs energy). `uom` makes these distinct types; a temperature cannot be added to a
  mass. Go and C cannot express this.
- **Exhaustive matching as a food-safety mechanism.** Adding a `Doneness` state must break
  the build until every branch handles it. A silent default branch can serve raw chicken.
- **Determinism.** No GC means the same recipe twice yields the same core temperature,
  which is a precondition for debugging a failed cook.
- **Real-time capable.** No runtime and no GC pauses, so a future control loop is possible.
- **Memory safety where the output is edible.** A use-after-free in a heat solver yields a
  wrong core temperature, and a wrong core temperature is a health hazard.
- **Embedded path.** `no_std` + `embassy` lets the same code run on a cooker's MCU.

**Architecture (the important part).**
A Chef program never names a device. It names an *intent*: `heat(pan, power: 1.2 kW,
until: surface 180 °C)`. Resolution happens in a driver.

```
recipe source → lexer → parser → AST          (pure)
             → type check: units, doneness     (pure)
             → simulation core                 (pure, deterministic)
                 emits a timeline of physical states
             → trait Cooker { heat, wait, stir, measure }
                 ├── sim      (visual renderer)
                 ├── print    (human instructions)
                 └── hardware (hob, oven, circulator)
```

The visual layer is a *consumer* of the same state timeline that decides doneness, so an
animation can never claim the food is done when the physics says otherwise.

**Consequences / accepted costs.**
- Longer compile times than Go, growing with dependencies. Accepted: correctness and
  determinism outrank iteration speed for food that people eat.
- Rust's learning curve is real. Mitigated by keeping the core small and pure, and by
  confining complexity to the physics module.
- If the solver ever becomes the bottleneck, FFI to C/Fortran rather than rewriting.

**Honest risk.** The language is the easy part. The hard part is the empirical thermal
model — heat conduction, evaporation, Maillard kinetics — which needs real measurements
and months of calibration. Rust supplies the frame, not the model.

## 2026-12-28 — Day 0 (later) — ADR 001: implementation language is Go

**Decided:** Chef's reference implementation is written in **Go**.

**Context.** This is a lifetime project, so the decision was made on decade-scale
maintenance risk rather than build speed. Measured build times on the dev machine
were a wash at this scale (Go ~1.0s incremental, Rust ~0.6–0.9s), so build speed
was not a tiebreaker.

**Why Go won.**
- Near-zero language churn: no editions, no ecosystem treadmill, `gofmt` fixes style forever.
- Stdlib + vendoring means almost no third-party dependencies to rot over 20 years.
- Small language surface — still fully readable after long gaps away from the project.
- Easiest for future contributors to onboard.
- Empirically proven for exactly this job: Go's own compiler, type checker, and `go/ast` are written in Go in the interface + type-switch style.

**Accepted cost.** No sum types and no exhaustive `switch`, so adding an AST node type
is not compiler-checked. Mitigation: every AST node implements a marker method
(`nodeExpr()`), and a `go/ast`-style visitor plus a test that asserts every node type
is handled keeps the gap covered.

**Would revisit Go → Rust if any of these become true:**
1. Chef must be embeddable as a library where a garbage collector is unacceptable.
2. Chef must be performance-competitive with Go or C itself.
3. Chef must compile to native code with no runtime.

**Rejected:** Rust (borrow checker fights shared/cyclic AST structures early; crate churn
and editions are a decade-scale tax for a solo maintainer). C (memory safety burden is
too high for lifetime solo maintenance).

**Note.** The lifetime asset is the language design — grammar, semantics, error messages —
not the host language. A working implementation is what proves the design deserves 20 years.

## 2026-12-28 — Day 0

- Created the project. Name: **Chef**.
- Wrote the first README with the core vocabulary: recipe, ingredient, yield, step, pantry, kitchen.
- Decision: no mutable global state in the language. State lives in values passed between steps.
- Decision: one kind of callable — the recipe. No separate "function" vs "method" split.
- Open question: how do we handle side effects (I/O) without special syntax?
- Open question: is `serve` the right keyword for returning a value?

Next up: sketch the grammar for a single recipe, then decide on a tokenizer strategy.
