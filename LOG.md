# Build Log

Small, dated notes on what changed, what broke, and what I learned. Newest first.

## 2026-12-29 — Day 7: the pantry leaves the compiler (ADR 005, step 1)

The first data migration is done. `data/pantry.toml` now holds all 89 ingredients with
their class, tags, taste markers and aroma; the binary embeds a copy so `dish` still works
with no setup, and `DISH_PANTRY=<path>` swaps in a project file.

**How it was done.** The TOML was generated from the existing Rust array by a script rather
than retyped, so the values are provably identical. A hand-written 200-line TOML subset
parser keeps the zero-dependency rule intact.

**Proof it did not change behaviour.** The tomato soup still scores aroma 0.89, saltiness
0.67, umami 0.60 — the same numbers as before the migration. Then setting basil aroma to 0
in an override file drops aroma to 0.82, which confirms the override path is live rather
than decorative.

**Still to migrate:** safety minimums, conflicts, transitions, techniques, and the sensory
constants. The last one needs a version number, because changing it invalidates every
`predict(...)` in every recipe.

## 2026-12-29 — ADR 005: rules are code, values are data

**Raised:** most of what is currently compiled into the binary is *data*, not language. The
pantry, the USDA minimums, the conflict list, the transition thresholds and the sensory
constants are all hardcoded in Rust. That is wrong, and it has three costs:

- the pantry cannot be updated without recompiling,
- a different cuisine, region or regulation needs a fork,
- the 195-country dataset has nowhere to live.

**Decided:** split on a single line — **rules are code, values are data.**

| Belongs to the language (code) | Belongs to data (loaded at check time) |
|---|---|
| Grammar, types, dimensions | Ingredient entries and their taste markers |
| Unit conversion factors | Safety minimums per class (USDA values) |
| The *rule* "food must reach its class minimum" | *What* that minimum is |
| The *rule* "proteases conflict with gelling" | The list of protease-bearing ingredients |
| Sensory formulas (the maths) | The constants inside them (1.5 % salt, 5400 s) |
| Action signatures and required capabilities | Which techniques exist, and their ceilings |

The test for which side something is on: **if changing it should not require a code review,
it is data.**

**Packaging.** Ship a default data file embedded in the binary so `dish` works with no
setup, and allow a project file to override or merge it. This is how compilers ship target
definitions and how linters ship rule sets; there is no reason to invent a new mechanism.

**Migration, in order.**
1. `pantry.rs` → `data/pantry.toml` (ingredients, tags, taste markers, aroma).
2. `ast.rs` safety table → `data/safety.toml` (per-class minimum, rest time, strictness, source).
3. `check.rs` conflict list → `data/conflicts.toml`.
4. `check.rs` transitions → `data/transitions.toml`.
5. `methods.rs` → `data/techniques.toml`.
6. Sensory constants → `data/model.toml`, versioned, because changing them invalidates every
   `predict(...)` in every recipe.

**Consequence worth stating.** Once the model constants are data and versioned, a recipe's
predictions are only meaningful against a stated model version. The recipe should record
which one it was tested against — the same reason `predict` exists.

**Not moved.** Unit factors and dimension checks stay in code: they are the type system, and a
data file that could redefine a gram would make every recipe unportable.

## 2026-12-29 — Day 6: preparation, spice blends, predict/measure, evaluate

Asked to encode "two foods that cannot be combined" into the language. Researched first, and
the research changed the design.

**Most of the folklore is myth.** Shrimp + vitamin C, milk + fish, milk + citrus, "food
combining" — all debunked, no mechanism. A language that encoded them would spread
superstition with the authority of a compiler. So they are deliberately absent, and
`docs/incompatibilities.md` says so explicitly with sources.

**What is real is chemistry.** Fresh pineapple/kiwi/papaya/figs carry proteases (bromelain,
actinidin, papain, ficin) that digest gelatin and milk proteins. Acid curdles milk. Salt kills
yeast on contact.

**Implemented: tags + conflict rules.**
- Ingredients take tags: `ingredient pineapple: Fruit = 200 g [proteolytic]`
- `Acid` implies `acidic`, `Leavener` implies `leavener`
- The checker unions tags per vessel and per served plate, then matches against four
  mechanism-backed rules (one error, three warnings)
- `recipe X { exclude sesame }` + `[allergen:sesame]` → error if the excluded allergen reaches
  the plate

20/20 tests pass. Two new examples must fail: `conflict-gelatin.dish`, `allergen.dish`.

**Known wrong, deliberately.** Heating inactivates bromelain, so a `heat` step rescues the
gelatin — but the checker does not model that yet, so it still complains. Conservative in the
generous direction. Fixing it needs process-aware tags: a trait that a process can *remove*,
which is the same machinery the safety pass already uses.

**Out of scope, stated.** Drug–food interactions (grapefruit + statins, tyramine + MAOIs)
depend on the individual's prescription, not the recipe. A cooking language should not hold a
drug database.

## 2026-12-29 — Day 4: deep research — pasteurisation is computable

Researched food-science models, FDA regulation and the adjacent software market. Wrote
`docs/research-findings.md`.

**The result that matters.** Safety is not a temperature, it is a temperature *held for a
time*. The standard model is first-order death kinetics with two published numbers per
pathogen (D-value and z-value), and lethality of any temperature history is an integral:

```
LR(T) = (1 / D_ref) · 10^((T − T_ref) / z)
log reduction = ∫ LR(T(t)) dt
```

Constants are published (Baldwin 2012; FDA 2011 baseline of 6-log *Listeria* = 2 min at
70 °C, z = 7.5 °C). Beef, poultry and ground beef each have their own D/z pairs.

**Why this changes the project.** The checker was an assertion; it can become an
implementation of a standard model **validated against published table values**. Baldwin
publishes e.g. 30 mm slab at 60 °C → 6-log *Listeria* in 115 min. A correct implementation
reproduces that. That is the credibility upgrade the project needed, and it is testable.

**Also found.**
- FDA Food Code expresses safety as time-temperature curves: cool 57 → 21 °C in 2 h, then to
  5 °C within 6 h total; reheat to 57 °C within 2 h. All statically checkable.
- The HACCP software market (~$1.6–2.8 B, ~9 % CAGR) is **logging software**. Every vendor
  records what happened. None verifies a recipe before it is cooked. That is the gap.
- Allergen rollup is a graph problem, commercially crowded, legally sharp. Valuable, not
  differentiating.

**Verdict.** Good result, but it shrank the product: home cooks are out; this is B2B
verification. Dish is a **verification layer for food procedures**, not a recipe language.
Smaller claim, much stronger.

**Next.** Implement the lethality integral and unit-test it against Baldwin's tables. Until
that passes, the safety claim is unearned.

## 2026-12-29 — ADR 003: renamed Chef → Dish

**Decided:** the project is **Dish**. Repo and crates are `dishlang` / `dish-*`; the CLI is
`dish`; recipes are `.dish` files.

**Why.** "Chef" collided with two established projects — an esoteric programming language
where programs are recipes, and a configuration-management product. Searchability was near
zero and trademark risk was real. The whitepaper flagged this as the highest-severity risk
and the cheapest to fix.

**Why "Dish".** A program produces a dish. "Dish up" means to serve, which is literally the
last action in the language. Everyone knows the word, and `steak.dish` reads well.

**Searchability mitigation.** Plain "dish" is a common English word and would be as
unfindable as "Chef". So the repo, crates and docs use **`dishlang`** / `dish-*`, which is a
distinct search token, while the binary stays short: `dish run steak.dish`.

**Mechanical changes.** Workspace and crate directories renamed, `use dish_core::` paths,
binary name, example extensions, all docs. History preserved with `git mv`. 15/15 tests
still pass after the rename.

## 2026-12-29 — Day 3: whitepaper, and an uncomfortable finding

Wrote `docs/whitepaper.md`. Research turned up three things worth acting on.

**Prior art is closer than assumed.**
- **Cooklang** is a mature recipe *markup* language with a formal grammar and parser
  ecosystem. It is the nearest neighbour. The distinction that survives scrutiny: Cooklang
  says what a token **is**; Dish says what a process **does**. Markup cannot answer "does
  this reach 74 °C". That is a real difference, but it is narrower than I had assumed.
- **schema.org Recipe / RecipeML** are metadata for search engines. `recipeIngredient` is a
  `Text` field — the unit lives inside the string, so nothing is checkable.
- **FlavorDB / RecipeDB / Chef Watson** answer "what goes with what", not "what happens when
  you heat it". Different question, adjacent field, no overlap in mechanism.
- **Cookidoo (100k+ guided recipes) and Moley** are executable but vendor-locked. Their
  formats are moats, not products. That is the actual opening for a portable format.

**The name is a problem.** "Dish" is already (a) a well-known esoteric programming language
where programs are recipes, and (b) a major configuration-management product. Searchability
is near zero and trademark risk is real. Recorded as a high-severity risk. Cheap to fix now,
expensive later.

**The honest conclusion.** The valuable part is not the language — it is the checker and the
effect boundary. The valuable users are not home cooks — they are publishers verifying
recipes at scale, commercial kitchens documenting HACCP limits, and hardware vendors wanting
a portable format. Home cooks will not write code, and pretending otherwise is how this
project would fail.

**Also written down, deliberately:** it cannot taste; tacit craft does not type; a wrong
checker is worse than no checker; "all world cuisine" is unbounded scope.

## 2026-12-29 — Day 2: types that know about food, and a checker that refuses to poison you

Researched culinary classification and USDA food safety, then made the type system carry
the result.

**Added.**
- Ingredient **classes**: `Poultry`, `Meat`, `GroundMeat`, `Seafood`, `Egg`, `Dairy`,
  `Vegetable`, `Grain`, `Fruit`, `Liquid`, `Fat`, `Acid`, `Leavener`, `Sweetener`,
  `Seasoning`.
- **Safety pass.** The checker walks the recipe symbolically — which food is in which
  vessel, which vessels are hot, the highest core temperature the recipe explicitly
  guarantees — and compares it to the USDA table at `serve`.
- **Expansion.** Techniques are now compositions expanded into primitives by
  `expand.rs`, which is the single source of truth for both the interpreter and the
  checker. They cannot disagree about what a recipe does.
- 10 techniques: sear, pan_fry, deep_fry, roast, grill, boil, steam, poach, braise,
  sous_vide. New primitives: `hold_at`, `remove`, `cool`, `season`, `combine`.
- `dish methods` prints the taxonomy with sources.
- `docs/cooking-methods.md`, `docs/food-safety.md` — every rule traceable.

**Decisions.**
- **Techniques are not syntax.** `sear` expands to `heat → place → wait`. Adding a cuisine
  must never change the grammar, or "all world cuisine" becomes an unbounded grammar.
- **The checker requires an explicit core temperature.** It cannot infer core temp from
  "oven at 200 °C for 45 min", so a recipe must state what it claims and the checker
  verifies the claim. A recipe that never states one has proven nothing.
- **Severity depends on class, not on convenience.** Poultry, ground meat and eggs are
  hard errors below the USDA minimum. Whole cuts and fish warn instead, because serving
  beef at 54 °C is a real chef's choice — but the warning says plainly it is not a safety
  guarantee. Silently picking either side would be lying to somebody.
- `Liquid` is initialised with `Volume`, not `Mass`. Found by the onion-soup example
  failing to compile — the checker was right, the model of "a litre of stock" was missing.

**Known wrong.** Safety is peak-temperature only. Real pasteurisation is
time-at-temperature, so sous-vide is modelled conservatively and incorrectly. Documented
rather than hidden.

**Next.** Time-at-temperature, then pressure cooking (the one change that breaks the
100 °C ceiling).

## 2026-12-29 — Day 1: the scaffold runs

Built the first working implementation in Rust. Workspace, four crates:

- `dish-core` — lexer, parser, AST, checker, `trait Cooker`, interpreter. Pure, no I/O.
- `dish-sim` — lumped-capacitance model, emits a state timeline.
- `dish-driver` — `PrintDriver` (human steps) and `SimDriver` (physics).
- `dish-cli` — the `dish` binary.

**What works.** `dish run examples/sear-steak.dish --driver sim` parses, checks, interprets
and simulates a steak end to end. 8 checker tests pass.

**Decisions made while building.**
- The action vocabulary stays tiny: `heat`, `place`, `wait`, `stir`, `rest`. World cuisine
  comes from composition and from growing the pantry, not from growing the grammar. If a
  new dish needs new syntax, the design is wrong.
- Interpret the recipe, compile the engine. The `.dish` file is walked; units, physics and
  drivers are compiled Rust. Fast iteration without giving up a fast runtime.
- `trait Cooker` lives in `dish-core`, not in `dish-driver`. The effect boundary is part of
  the language's definition, not an implementation detail.
- A `Food` may be initialised with a `Mass` — the first exception the checker needed. Kept
  narrow and explicit rather than loosening the rule generally.

**Bugs found and fixed while testing.**
- Checker rejected `ingredient steak: Food = 250 g` (declared Food, initialised Mass).
  Fixed by allowing exactly that pair.
- Browning accumulated past 1.0; clamped.
- Timeline recorded the same instant twice at driver hand-offs; deduplicated.

**Honest state of the model.** Two nodes, surface and core, six constants tuned by eye.
The numbers look plausible for a steak and mean nothing. It is not validated and must not
be used for food safety.

**Next.** One thermocouple and a pan of water. Calibrate before adding features — a bigger
language on top of a fictional model is just a bigger fiction.

## 2026-12-29 — ADR 002: Rust, with a hardware-agnostic effect boundary

**Supersedes ADR 001 (Go).** ADR 001 was written for a toy tree-walking interpreter.
The actual goal is different: Dish programs describe **real cooking that people eat**,
with a physical simulation of heat, moisture and browning — and the language must be
able to drive real cooking hardware later without being rewritten.

**Decided:** Dish's reference implementation is written in **Rust**, structured as a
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
A Dish program never names a device. It names an *intent*: `heat(pan, power: 1.2 kW,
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

**Decided:** Dish's reference implementation is written in **Go**.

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
1. Dish must be embeddable as a library where a garbage collector is unacceptable.
2. Dish must be performance-competitive with Go or C itself.
3. Dish must compile to native code with no runtime.

**Rejected:** Rust (borrow checker fights shared/cyclic AST structures early; crate churn
and editions are a decade-scale tax for a solo maintainer). C (memory safety burden is
too high for lifetime solo maintenance).

**Note.** The lifetime asset is the language design — grammar, semantics, error messages —
not the host language. A working implementation is what proves the design deserves 20 years.

## 2026-12-28 — Day 0

- Created the project. Name: **Dish**.
- Wrote the first README with the core vocabulary: recipe, ingredient, yield, step, pantry, kitchen.
- Decision: no mutable global state in the language. State lives in values passed between steps.
- Decision: one kind of callable — the recipe. No separate "function" vs "method" split.
- Open question: how do we handle side effects (I/O) without special syntax?
- Open question: is `serve` the right keyword for returning a value?

Next up: sketch the grammar for a single recipe, then decide on a tokenizer strategy.
