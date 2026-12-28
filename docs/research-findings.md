# Research findings

What a deep pass over food science, regulation and the adjacent software market says about
whether Dish is worth building, and what it should actually be.

Date: 2026-12-29. Companion to [`whitepaper.md`](whitepaper.md).

---

## Method

Four questions, each researched separately:

1. Can food safety be *computed*, not just asserted?
2. What regulatory rules are mechanically checkable?
3. Is there an existing market, and what does it actually do?
4. What do established food-science sources say about modelling cooking?

---

## Finding 1 — Pasteurisation is computable, and the constants are published

This is the most important result in the project so far.

Food safety is not a temperature. It is **a temperature held for a time**. The standard model
is a first-order death rate, expressed as two numbers per pathogen:

- **D-value** — time at a reference temperature for a 10× (1-log) reduction.
- **z-value** — the temperature rise that divides the D-value by 10.

The lethality of any temperature history is then an integral:

```
lethal rate  LR(T) = (1 / D_ref) · 10^((T − T_ref) / z)
log reduction = ∫ LR(T(t)) dt
```

Source: Baldwin, *A Practical Guide to Sous Vide Cooking*, Appendix A
(<https://douglasbaldwin.com/sous-vide.html>), and Baldwin, *Sous Vide Cooking: A Review*,
Int. J. Gastronomy and Food Science (2012)
(<https://douglasbaldwin.com/Baldwin-IJGFS-Preprint.pdf>).

### The constants

| Pathogen / food | D-value | z | Target |
|---|---|---|---|
| **Universal conservative baseline** (FDA 2011) | 6-log *Listeria* = 2 min at 70 °C | 7.5 °C | applies to all foods |
| Beef — *E. coli* | D₅₅ = 19.35 min | 4.87 °C | 5-log |
| Beef — *Salmonella* | D₅₅ = 13.18 min | 7.58 °C | 6.5-log |
| Beef — *Listeria* | D₅₅ = 12.66 min | 9.22 °C | 6-log |
| Poultry — *Salmonella* | D₆₀ = 4.68 min | 6.45 °C | 7-log |
| Poultry — *Listeria* | D₆₀ = 5.94 min | 5.66 °C | 6-log |
| Ground beef — *Salmonella* | D₆₀ = 5.48 min | 6.0 °C | 6.5-log = **35.6 min at 60 °C** |

### Two hard boundaries

- **52.3 °C** — *C. perfringens* stops multiplying here, so it is the floor of the danger
  zone for sous-vide purposes.
- **54.4 °C (130 °F)** — the lowest bath temperature commonly recommended, because below it
  the time to reach a safe reduction becomes impractically long (≈2.5 h for a 25 mm patty).

### Why this matters for Dish

Dish currently checks **peak temperature only**. That is conservative for poultry and simply
*wrong* for sous-vide, where a chicken breast at 60 °C for 30 minutes is safe and at 60 °C
for 30 seconds is not.

With the integral above, Dish can compute the actual log reduction of a recipe's temperature
history and compare it to the target. That turns the safety pass from a rule of thumb into
**applied food science**.

**Critically, it is falsifiable.** Baldwin publishes table values — for example, a 30 mm slab
at 60 °C reaching 6-log *Listeria* in 115 minutes. A correct implementation must reproduce
those numbers. That gives Dish a test suite that is validated against published science
rather than against its author's opinion. This is the single biggest credibility upgrade
available to the project.

---

## Finding 2 — The regulatory rules are mechanically checkable

The FDA Food Code expresses safety as **time-temperature curves**, which is exactly the
shape a checker can reason about.

| Rule | Requirement | Source |
|---|---|---|
| **Cooling** | 57 °C → 21 °C within **2 h**, then to 5 °C within **6 h total** | FDA Food Code 2022, 3-501.14 |
| **Reheating for hot holding** | to 57 °C within **2 h** | FDA Food Code 2022, 3-403.11 |
| **Hot holding** | ≥ 57 °C | FDA Food Code 2022 |
| **Cold holding** | ≤ 5 °C | FDA Food Code 2022 |
| **Danger zone dwell** | ≤ 2 h (1 h above 32 °C ambient) | USDA FSIS |

Sources: FDA Food Code 2022 (<https://www.fda.gov/media/164194/download>); the two-stage
cooling rule is summarised in FDA's employee guidance
(<https://www.fda.gov/media/181882/download>).

**Consequence:** a `cool(to:, within:)` primitive with a two-stage constraint is not a
feature request — it is a compliance requirement, and it is statically checkable. A recipe
that says "cool to 5 °C" with no schedule can be flagged; one that cools too slowly for its
mass can be flagged too.

This is also where the model stops being decorative: cooling rate depends on mass, geometry
and container depth, which is real physics, not a heuristic.

---

## Finding 3 — Allergens are a graph problem, not a physics problem

The UK/EU regulate **14 allergens**; the US FASTER Act added **sesame** as a 9th major
allergen. Natasha's Law requires full ingredient and allergen labelling on pre-packed
for-direct-sale food.

Commercial products already do ingredient-level allergen rollup (Access Group, Ideagen,
and others — see <https://www.theaccessgroup.com/en-gb/hospitality/software/allergen-nutritional-management/>).

For Dish this is cheap and high-value: an ingredient carries allergen tags; a recipe
inherits the union of its ingredients; `serve` can emit the allergen set. It requires no
physics and no validation, only a correct data model. It is also the one feature that
directly prevents harm to a specific, identifiable person.

**Honest note:** it is also the least differentiated — this is the most crowded corner of the
market, and getting it *wrong* is legally worse than not shipping it.

---

## Finding 4 — The market exists, and it is documentation, not verification

Estimates for food-safety/HACCP compliance software vary by source and should be treated as
indicative, not precise:

| Source | Figure |
|---|---|
| Dataintelo | $2.8 B (2025) → $5.9 B (2034), 8.7 % CAGR |
| Strategic Market Research | $1.6 B (2024) → $2.8 B (2030), 9.7 % CAGR |
| Growth Market Reports | restaurant segment $1.28 B (2024) → $3.02 B (2033) |

Representative vendors: Safe Food Pro, FoodDocs, Jolt, Operandio, Safefood 360° (Ideagen),
FoodComply, Squizify, Kitchen Brains.

**The important observation is not the size. It is what these products do.**

Every one of them is a **logging and documentation** system: digital checklists, connected
thermometers, HACCP plan generation, audit-ready records. They record what happened after
the fact, so an inspector can see it.

**None of them verifies a recipe before it is cooked.** None can answer "does this procedure
actually achieve the required lethality?" They store the answer a human wrote down. They do
not compute it.

That is the gap, and it is a real one: Dish is a *compiler and a prover* in a market of
*clipboards*. The two are complementary — Dish would emit the critical limits that these
systems then monitor.

---

## Finding 5 — Prior art confirmed, and the moat is narrow

Re-confirmed from the whitepaper pass:

- **Cooklang** — recipe markup, structure inside prose. Says what a token *is*.
- **schema.org Recipe / RecipeML** — SEO metadata; ingredients are strings.
- **FlavorDB / RecipeDB / Chef Watson** — flavour pairing, not process.
- **Cookidoo / Moley** — executable but vendor-locked.

No system combines executable process semantics, a physical model, computable safety, and a
device abstraction. But each individual piece exists somewhere, so the defensible claim is
narrow: **verification, not invention.**

---

## Verdict: did the research give a good result?

**Yes — but it shrank the product, which is the useful outcome.**

### What got stronger

1. **The safety checker can be validated against published science.** Before this pass, the
   checker was an assertion. Now it can be an implementation of a standard model with a test
   suite that reproduces published table values. That is the difference between a demo and a
   tool.
2. **The regulatory hooks are real and mechanical.** Cooling curves, reheating, holding
   temperatures — all time-temperature constraints, all checkable.
3. **The market gap is genuine and precisely located.** A $1–3 B market of logging tools that
   cannot verify a recipe.
4. **The physics has a well-defined target.** Sous-vide is the one technique where the model
   is simple, published, and where cooks already trust numbers over judgement. Start there.

### What got weaker, or was ruled out

1. **Home cooks are definitively out.** Nothing in the research supports a consumer product.
   The value is B2B: publishers, caterers, manufacturers, appliance OEMs.
2. **"Cook every dish in the world" is not a product.** It is a research programme with no
   buyer.
3. **Flavour and deliciousness remain out of scope.** No amount of physics gets there.
4. **Allergens are valuable but crowded and legally sharp.**
5. **The liability exposure is real.** Computing a safety verdict means making a claim. The
   only defence is validation, published method, and never overstating.

### The one-sentence result

> Dish is not a recipe language. It is a **verification layer for food procedures** — it
> proves a recipe reaches the required lethality, then emits it for any device that
> implements the contract.

That is a smaller claim than the original ambition and a much stronger one.

---

## Recommended next steps, in order

1. **Implement the lethality integral** and unit-test it against Baldwin's published tables.
   Until this passes, the safety claim is unearned.
2. **Add `wait(until:, for:)` and `cool(to:, within:)`** — time-aware primitives, since both
   the physics and the regulation need them.
3. **Calibrate the thermal model** with a thermocouple. Lethality is only as good as the
   temperature history fed into it.
4. **Allergen rollup** — cheap, high value, but do it after the safety core is trustworthy.
5. **A driver conformance suite** — the portability claim is only real if two drivers agree.

---

## References

1. Baldwin, D. *A Practical Guide to Sous Vide Cooking.*
   <https://douglasbaldwin.com/sous-vide.html> — see Appendix A for the mathematics.
2. Baldwin, D. *Sous Vide Cooking: A Review.* Int. J. Gastronomy and Food Science, 2012.
   <https://doi.org/10.1016/j.ijgfs.2011.11.002>
3. FDA. *Food Code 2022.* <https://www.fda.gov/media/164194/download>
4. FDA. *Cooling Cooked Time/Temperature Control for Safety Foods.*
   <https://www.fda.gov/media/181882/download>
5. USDA FSIS. *"Danger Zone" (40 °F–140 °F).*
   <https://www.fsis.usda.gov/food-safety/safe-food-handling-and-preparation/food-safety-basics/danger-zone-40f-140f>
6. FoodSafety.gov. *Cook to a Safe Minimum Internal Temperature.*
   <https://www.foodsafety.gov/food-safety-charts/safe-minimum-internal-temperatures>
7. Dataintelo. *HACCP Compliance Software Market.* <https://dataintelo.com/report/haccp-compliance-software-market>
8. Strategic Market Research. *Food Safety HACCP Software Market.*
   <https://www.strategicmarketresearch.com/market-report/food-safety-haccp-software-market>
9. Access Group. *Allergen & Nutritional Management Software.*
   <https://www.theaccessgroup.com/en-gb/hospitality/software/allergen-nutritional-management/>
