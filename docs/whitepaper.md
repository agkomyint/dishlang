# Dish: a language for executable recipes

**A whitepaper — what this is for, what it is not for, and whether it should exist**

Status: draft, December 2026. Written against the Day 2 implementation (`6e6add9`).

---

## Abstract

Recipes are written in prose. Prose cannot be executed, tested, scaled, type-checked, or
handed to a machine. Every attempt to fix this has solved a *different* part of the
problem: recipe markup languages made recipes parseable, computational gastronomy made
flavour computable, appliance platforms made cooking guided — but none of them made a
recipe *executable with a physical model and a safety guarantee*.

Dish is a small language whose programs are recipes. It states intent rather than device
settings, composes named techniques from a handful of physical primitives, simulates heat
and moisture, and — most importantly — **checks food-safety temperatures at compile time**.

This paper argues three things:

1. **The valuable part is not the language.** It is the checker and the effect boundary.
2. **The valuable use cases are narrow**: recipe verification at scale, commercial kitchen
   documentation, hardware-portable recipes, and precision cooking. Home cooks are not one
   of them.
3. **Most of the ambition is currently unjustified.** The physics is a placeholder, the
   safety model is peak-temperature only, and the biggest obstacle is not code — it is
   empirical food science.

---

## 1. The problem

### 1.1 Recipes are not programs, and it costs lives

A recipe like "roast until cooked through" is unfalsifiable. It has no semantics, so no
tool can check it, and a cook cannot verify it without a thermometer they were never told
to use.

The cost is not abstract. The WHO estimates roughly **866 million illnesses and 1.52
million deaths annually** from contaminated food ([WHO][who]). The CDC estimates about
**9.9 million domestically acquired illnesses and 931 deaths per year in the US** from
seven major pathogens alone ([CDC][cdc]), with roughly 53,300 hospitalisations ([GAO][gao]).
Undercooking is one contributing failure mode among many — not the largest, but the one
most amenable to static verification, because it is a temperature threshold.

### 1.2 Four specific gaps

| Gap | Consequence |
|---|---|
| **No executable semantics** | A recipe cannot be run, so it cannot be tested or automated |
| **No dimensional types** | "1 cup" vs "200 g" vs "180 °C" are all strings; unit errors are undetectable |
| **No safety verification** | Core-temperature requirements live in a separate government PDF, not in the recipe |
| **No device abstraction** | A recipe written for a Thermomix is meaningless on an oven, and vice versa |

### 1.3 Why existing formats don't close them

**Recipe markup (schema.org `Recipe`, RecipeML, hRecipe).** Descriptive metadata: name,
ingredients as strings, steps as strings, times, yield. Built for search engines and
shopping lists. `recipeIngredient` is a `Text` field — the unit is inside the string, so
nothing can be checked. RecipeML tried XML around 2000 and died of verbosity
([Cooklang][cooklang-design]).

**Cooklang.** The best current answer to "structure inside prose." Ingredient annotations
inside readable text, a formal grammar, a parser ecosystem. Genuinely good, and the closest
prior art to Dish. But it is a *markup language*: it tells software what a token **is**, not
what a process **does**. Its own authors note it does not encode nutrition, leaving that to
external databases ([Cooklang][cooklang-design]). Nothing in it can answer "does this
recipe reach 74 °C?"

**Computational gastronomy (FlavorDB, RecipeDB, Chef Watson).** FlavorDB maps 936
ingredients to 25,595 flavour molecules; RecipeDB holds 118,000+ recipes from 74 countries
([FlavorDB][flavordb], [Goel & Bagler][bagler]). This is a real and valuable field, and it
answers a *different question*: **what goes with what**, not **what happens when you heat
it**. Bagler himself notes that capturing taste is still only a coarse approximation.

**Appliance platforms (Thermomix Cookidoo, Anova, June, Moley).** Cookidoo ships 100,000+
guided recipes that automatically adjust time, temperature and speed
([Thermomix][cookidoo]). Moley sells a robotic kitchen that replicates chef recipes
([Moley][moley]). These are *executable* — but vendor-locked, closed, and with no portable
semantics. A recipe for one machine is not a recipe for another.

**Food-science simulation.** Heat-transfer models for food exist in the literature —
finite-difference and finite-element solvers, validated against thermocouple data. They are
not exposed to cooks, and no recipe format carries their parameters.

**The gap, stated precisely:** no format combines (a) executable process semantics,
(b) a physical model, (c) safety typing, and (d) a device abstraction. Each existing system
holds one or two of the four.

---

## 2. What Dish is

### 2.1 The shape

```
  recipe source (.dish)
          │
   lexer → parser → AST                    pure
          │
   checker: units · shape · safety         pure
          │
   expand: techniques → primitives         pure
          │
   interpreter ──► trait Cooker            the effect boundary
          │
   ┌──────┴───────┬──────────────┐
   │ print        │ sim          │ hardware
   │ human steps  │ physics      │ hob, oven, …
   └──────────────┴──────────────┘
```

### 2.2 Four design commitments

**Intent, not device.** A recipe says `heat(pan, power: 1.2 kW, until: 180 °C)`. It never
says "turn the dial to 7." The mapping to a GPIO pin, a printed instruction, or an
animation belongs to a *driver* implementing one trait. This is the commitment that makes
hardware a plugin instead of a rewrite.

**Techniques are compositions, not keywords.** `sear` is not in the grammar; it expands to
`heat → place → wait`. Ten techniques ship today. The grammar has ~10 keywords and should
stay that way. If a new cuisine requires new syntax, the design is wrong.

**Small language, large pantry.** Soup and steak are both heat + water + time with different
parameters. World cuisine is covered by composition and by growing a library of ingredient
definitions and physics parameters — not by growing the grammar.

**The checker is the product.** Everything else is infrastructure.

### 2.3 The type system

Every number carries a dimension; every ingredient carries a class.

- `Mass`, `Volume`, `Temperature`, `Power`, `Time` — dimension-checked against every
  argument. `heat(pan, power: 20 °C)` does not compile.
- 15 food classes. Five carry USDA safety rules: `Poultry` 74 °C, `GroundMeat` 71 °C,
  `Egg` 71 °C, `Meat` 63 °C + 3 min rest, `Seafood` 63 °C ([FoodSafety.gov][fsis]).

The checker walks the recipe symbolically — which food is in which vessel, which vessels
are hot, **the highest core temperature the recipe explicitly guarantees** — and compares
that against the class rule at `serve`.

```
error (line 5): `chicken` (Poultry) must reach 74 °C, but this recipe only guarantees
60 °C — USDA: poultry 165 °F / 74 °C, all parts. Add `wait(until: 74 °C)`.
```

**A deliberate restriction:** the checker cannot infer core temperature from "oven at
200 °C for 45 min," because oven air is not food. So a recipe must *state* the core
temperature it claims to reach. A recipe that never states one has proven nothing, and the
language refuses to pretend otherwise. This is simultaneously the feature and the adoption
barrier — see §4.

**Severity is not uniform.** Poultry, ground meat and eggs are hard errors below the USDA
minimum: there is no safe alternative. Whole cuts and fish *warn*, because serving beef at
54 °C is a real chef's choice — but the warning says plainly it is not a safety guarantee.
Silently picking a side would be lying to somebody.

---

## 3. Where Dish is useful

Ordered by how defensible the case is.

### 3.1 Strongest: recipe verification at scale

A publisher with 5,000 recipes has no way to know which ones are unsafe. Dish makes that a
CI job:

```
for f in recipes/*.dish; do dish check "$f" || exit 1; done
```

Any recipe serving poultry below 74 °C fails the build. This is the same argument as
typescripting a large JS codebase: the value scales with the number of recipes, not the
elegance of the language.

**Who cares:** food publishers, meal-kit companies, institutional caterers, recipe
aggregators, supermarket recipe platforms.

### 3.2 Strong: commercial kitchen documentation and HACCP

HACCP plans require documented critical limits and monitoring. Today that is a binder of
prose plus a log sheet. A Dish recipe *is* the critical limit, in machine-readable form, and
the sim driver emits a monitoring timeline. The recipe and its verification stop being
separate documents that drift apart.

### 3.3 Strong: a portable recipe format for hardware

Every appliance vendor invents its own recipe format. A recipe expressed in intent
(`hold_at(oven, at: 180 °C, for: 25 min)`) can be lowered to any device that implements the
trait. That is a genuine network-effect argument — the value is in the format being shared,
which is exactly what Moley and Thermomix cannot offer because their formats are moats, not
products.

### 3.4 Moderate: precision cooking

Sous-vide is already computational: temperature, time, and pasteurisation tables. It is the
one technique where the physical model is simple, well-understood, and where cooks already
accept numbers over judgement. Dish's current model is *wrong* here (peak temperature only,
no time-at-temperature), which makes this the highest-value technical gap — see §6.

### 3.5 Moderate: teaching

Error messages teach. A student who writes 60 °C for chicken gets told why 74 °C, with the
source. That is better pedagogy than a textbook footnote, because it arrives at the moment
of the mistake.

### 3.6 Speculative: a substrate for process research

Computational gastronomy predicts flavour. It does not predict *process*. A language with a
physical model gives that field something it lacks: a shared, executable representation of
what a recipe does, so process models can be compared against each other.

---

## 4. Where Dish is *not* useful

This section is the reason to trust the rest of the paper.

### 4.1 It cannot taste

Flavour, seasoning balance, texture, aroma, and whether a dish is *good* are not derivable
from heat and moisture. FlavorDB-style molecular data is a separate science with separate
data. Dish can tell you the chicken is safe. It cannot tell you it is delicious, and any
claim otherwise would be dishonest.

### 4.2 Home cooks will not write code

This is the largest adoption risk, and it is fatal if ignored. Nobody types
`hold_at(oven, at: 200 °C, for: 45 min)` on a Tuesday. The realistic authoring paths are a
graphical editor, an LLM front-end that emits Dish, or import from existing recipe text —
none of which exist yet. **A language without an authoring story has no users**, regardless
of its merits.

### 4.3 Tacit skill does not type

Most of cooking is judgement: knife work, when the onions are "done," how a dough feels,
whether a pan is hot enough. These are not expressible as primitives without losing the
thing that makes them work. Dish models the *thermal* process, which is the part that is
physical and checkable. It does not model craft.

### 4.4 The simulation is the bottleneck, not the language

Six constants tuned by eye. No conduction through a solid, no evaporative cooling, no
Maillard kinetics, no validation against a thermocouple. A language is only as honest as its
model, and this model is currently decorative. **More language features on top of a
fictional model produce a larger fiction.**

### 4.5 A wrong checker is worse than no checker

If the safety pass has a false negative — a recipe that passes but is unsafe — it grants
false confidence, which is worse than the honest ambiguity of prose. The current model
already has a known false-negative class: sous-vide, where safety is time-at-temperature and
Dish only compares peak temperature. Any deployment that implies safety guarantees without
addressing this is negligent.

### 4.6 Liability

A language that says "this recipe is safe" is making a health claim. That has legal weight
in a way that "here is a recipe" does not. This is not a reason to stop; it is a reason to
be precise about what is claimed, and to never let the tool imply a guarantee it cannot
make.

### 4.7 "All world cuisine" is an unbounded ambition

The honest scope is: a small grammar, a growing pantry, and 10 techniques that compose.
Claiming full coverage of world cuisine would require encoding cultural technique, regional
ingredient behaviour, and equipment variation — an unbounded project with no finish line.
The grammar must stay small or the project dies of its own scope.

### 4.8 Complexity is not free

A sandwich does not need a compiler. For most cooking, prose is better: faster to write,
richer in nuance, and human-optimised. Dish's value appears only where verification,
automation, or scale is required. Applying it everywhere would be a net loss.

---

## 5. Risks

| Risk | Severity | Mitigation |
|---|---|---|
| **Name collision** | ~~High~~ Resolved | Originally named "Chef", which collides with an established esoteric language (recipes as programs, 2002) *and* a major configuration-management product. **Renamed to Dish on 2026-12-29.** Repo and crates are `dishlang` / `dish-*` so the name is searchable; the CLI is `dish`; recipes are `.dish`. |
| False safety confidence | High | Never imply guarantee; document known false negatives; validate against thermocouples |
| Model invalidity | High | Calibration harness before more features |
| No authoring story | High | Editor / LLM front-end / import path |
| Hardware fragmentation | Medium | Trait is the contract; publish conformance tests |
| Scope creep | Medium | Grammar frozen; pantry only |
| Solo-maintainer sustainability | Medium | Small core, no external dependencies, ADR log |

The name problem deserved emphasis, and it was fixed first: it was the cheapest problem to
solve and the most expensive to ignore. Two established projects already owned "Chef". The
project is now **Dish** — a program produces a dish, and "dish up" is to serve, which is
literally the last action in the language.

---

## 6. What would make this real

In order, with the reasoning:

1. ~~**Rename.**~~ Done — 2026-12-29, "Chef" → "Dish".
2. **Time-at-temperature safety.** Peak temperature is the wrong model for sous-vide and
   for any long low cook. Needs `wait(until:, for:)` plus a pasteurisation table (D-value
   and z-value per pathogen). This closes the most serious known false negative.
3. **Calibration.** One thermocouple, a pan of water, 20 minutes of data, and a fit. Until
   the model matches reality, every downstream feature is speculation.
4. **A conformance suite for drivers.** A hardware driver is only correct if it satisfies
   the same observable behaviour as the simulator. This is what makes the format portable
   in practice rather than in principle.
5. **One authoring path.** Pick one: an LLM front-end is fastest to build and most likely
   to be used.
6. **Pressure cooking.** The single addition that breaks the 100 °C ceiling and unlocks a
   whole family of techniques.

---

## 7. Conclusion

The defensible claim is narrow and worth making:

> **A recipe that states its intent can be checked, simulated, and run on any device that
> implements the same contract — and the check can catch the one class of error that
> hospitalises people.**

Everything beyond that — flavour, craft, world cuisine, robotic kitchens — is either a
different field or an aspiration that the current implementation does not support.

The language is the cheap part. The checker is the product. The physics is the bottleneck.
And the first thing to fix is the name.

---

## References

[who]: https://www.who.int/activities/estimating-the-burden-of-foodborne-diseases
[cdc]: https://www.cdc.gov/food-safety/php/data-research/foodborne-illness-burden/index.html
[gao]: https://www.gao.gov/products/gao-25-107606
[fsis]: https://www.foodsafety.gov/food-safety-charts/safe-minimum-internal-temperatures
[cooklang-design]: https://cooklang.org/blog/37-designing-a-recipe-markup-language/
[flavordb]: https://cosylab.iiitd.edu.in/flavordb/
[bagler]: https://pubmed.ncbi.nlm.nih.gov/35092414/
[cookidoo]: https://www.thermomix.com/pages/cookidoo-app
[moley]: https://www.moley.com/

1. WHO. *Estimating the burden of foodborne diseases.*
   <https://www.who.int/activities/estimating-the-burden-of-foodborne-diseases>
2. CDC. *Estimates: Burden of Foodborne Illness in the United States.*
   <https://www.cdc.gov/food-safety/php/data-research/foodborne-illness-burden/index.html>
3. US GAO. *Food Safety: Status of Foodborne Illness in the U.S.*, GAO-25-107606.
   <https://www.gao.gov/products/gao-25-107606>
4. FoodSafety.gov. *Cook to a Safe Minimum Internal Temperature.* (reviewed 2024-11-21)
   <https://www.foodsafety.gov/food-safety-charts/safe-minimum-internal-temperatures>
5. USDA FSIS. *"Danger Zone" (40 °F–140 °F).*
   <https://www.fsis.usda.gov/food-safety/safe-food-handling-and-preparation/food-safety-basics/danger-zone-40f-140f>
6. Cooklang. *What Goes Into Designing a Recipe Markup Language.*
   <https://cooklang.org/blog/37-designing-a-recipe-markup-language/>
7. Goel M., Bagler G. *Computational gastronomy: A data science approach to food.*
   J Biosci, 2022. <https://pubmed.ncbi.nlm.nih.gov/35092414/>
8. FlavorDB, IIIT-Delhi. <https://cosylab.iiitd.edu.in/flavordb/>
9. Culinary Institute of America. *3 Types of Cooking Methods.*
   <https://www.ciachef.edu/blog/3-types-of-cooking-methods-foods-love/>
10. Vorwerk. *Cookidoo guided recipes.* <https://www.thermomix.com/pages/cookidoo-app>
11. Moley Robotics. <https://www.moley.com/>
