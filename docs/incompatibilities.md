# What cannot be mixed

Why this file exists: "which two foods must never be combined" is one of the most
misinformation-dense questions in cooking. A language that encodes the folklore would spread
superstition with the authority of a compiler. So this file separates what is **real** from
what is **myth**, and only the real part is in the code.

---

## The short answer

Very few food pairs are genuinely dangerous together. Almost every famous "deadly
combination" is folklore.

| Claim | Verdict |
|---|---|
| Shrimp + vitamin C = arsenic poisoning | **Myth.** Debunked repeatedly, including by Thai health authorities. The arsenic compounds in shellfish are organic and not converted at any plausible dose ([Snopes][snopes]). |
| Milk + fish = white patches / poison | **Myth.** No mechanism, no evidence. |
| Milk + citrus curdles in the stomach | **Myth.** Stomach acid curdles milk regardless of what you ate with it. |
| Fruit must be eaten alone or it "rots" | **Myth.** Food-combining diets are not supported by digestive physiology ([US News][usnews]). |
| Pineapple + gelatin will not set | **TRUE.** Bromelain digests the gelatin protein ([McGill OSS][mcgill]). |
| Acid + milk curdles | **TRUE**, and sometimes intended (paneer, ricotta). |
| Salt kills yeast on contact | **TRUE**, a standard baking technique rule. |

The pattern: **real incompatibilities are chemistry or biology. Fake ones are vibes.**

---

## The four real categories

### 1. Enzyme chemistry

Certain raw fruits contain proteases that destroy protein structures other ingredients depend
on.

| Enzyme | Source | Destroys |
|---|---|---|
| **Bromelain** | fresh pineapple | gelatin, milk proteins |
| **Actinidin** | kiwi | gelatin, milk proteins |
| **Papain** | papaya | gelatin, milk proteins |
| **Ficin** | figs | gelatin |

Canning or heating inactivates them, which is why canned pineapple sets and fresh does not.

Source: McGill Office for Science and Society, *Why can't I use fresh pineapple to make
Jell-O?* (<https://www.mcgill.ca/oss/article/general-science-you-asked/why-cant-i-use-fresh-pineapple-make-jell-o>)

### 2. Acid chemistry

| Pair | Effect | Usually |
|---|---|---|
| Acid + milk protein | curdles | a defect in cream sauces, intended in paneer and ricotta |
| Acid + leavener | reacts immediately | intended in buttermilk biscuits, a failure if it happens before the oven |
| Acid + delicate egg proteins | grainy | defect in custards |

### 3. Allergens

The only category where the harm is to a **specific, identifiable person**, and the only one
that is legally regulated. The UK/EU regulate 14 allergens; the US FASTER Act added sesame as
a 9th major allergen; Natasha's Law requires full labelling on pre-packed for-direct-sale
food.

This is a data-model problem, not a physics problem, which makes it the cheapest high-value
feature in the project — and the most dangerous to get wrong.

### 4. Drug–food interactions

Real and medically serious: grapefruit inhibits CYP3A4 and raises statin blood levels;
tyramine-rich aged foods plus MAOIs cause hypertensive crisis; vitamin K-rich greens
antagonise warfarin.

**Deliberately out of scope.** These depend on the individual's prescription, not on the
recipe. A cooking language should not hold a drug database.

---

## How Dish encodes it

### Traits

Ingredients carry **tags** in square brackets:

```
ingredient pineapple: Fruit = 200 g [proteolytic]
ingredient gelatin:   Food  = 10 g  [gelling]
ingredient tahini:    Food  = 60 g  [allergen:sesame]
```

Some traits are implied by the class, so you don't repeat yourself:

| Class | Implied tag |
|---|---|
| `Acid` | `acidic` |
| `Leavener` | `leavener` |

### Rules

The checker unions the tags of everything sharing a vessel, and everything on the served
plate, then compares against this table (`crates/dish-core/src/check.rs`):

| Tag A | Tag B | Severity | Mechanism |
|---|---|---|---|
| `proteolytic` | `gelling` | **error** | proteases digest gelatin; it will never set |
| `proteolytic` | `milk_protein` | warning | proteases make milk proteins bitter |
| `acidic` | `milk_protein` | warning | acid curdles milk proteins |
| `salt` | `live_yeast` | warning | direct salt contact kills yeast |

Example:

```
$ dish check examples/conflict-gelatin.dish
error (line 7): `pineapple` and `gelatin`: proteases (bromelain, papain, actinidin)
digest gelatin, so it will never set — heat the fruit first, or use canned
```

### Two things that cannot be served together

A recipe can promise to exclude an allergen:

```
recipe SesameFreeHummus {
  exclude sesame
  ingredient tahini: Food = 60 g [allergen:sesame]
  ...
}
```

```
$ dish check examples/allergen.dish
error (line 6): `tahini` contains allergen `sesame`, which this recipe excludes
```

That is the "cannot be served together" rule: **not** a folkloric pairing, but a promise the
recipe makes about what reaches the plate.

---

## What Dish deliberately refuses to encode

| Refused | Why |
|---|---|
| Shrimp + vitamin C | myth; no mechanism at any plausible dose |
| Milk + fish | myth; no mechanism |
| Milk + citrus as a *health* hazard | only a texture effect, already covered by acid + milk protein |
| "Food combining" rules | not supported by digestive physiology |
| Drug–food interactions | depends on the individual's prescription, not the recipe |
| Religious dietary law (kashrut, halal) | a policy layer, not chemistry — see below |

The distinction matters. A compiler that says "never mix fish and milk" is not being careful,
it is being wrong with authority.

---

## Limitations, stated plainly

1. **Tags are declared by hand.** There is no pantry yet, so the language does not know that
   pineapple is proteolytic unless you say so. A real implementation needs an ingredient
   database.
2. **Co-presence is approximated.** Conflicts are detected when ingredients share a vessel or
   a plate. An ingredient added by `season()` is not tracked.
3. **No quantities.** A trace of lemon and 500 ml of cream curdle differently. The checker is
   binary.
4. **No processing state.** Heating inactivates bromelain. The checker does not know that a
   `heat` step rescued the gelatin, so it will still complain. Conservative, but wrong in the
   generous direction.
5. **Allergen data is only as good as what you declare.** A false negative here is a
   hospital visit.

Point 4 is the most interesting gap: it needs a "this enzyme was denatured" state, which is
the same machinery as the safety pass — a trait that can be *removed* by a process.

---

## Next

1. **Process-aware tags.** `heat` above a threshold should clear `proteolytic` and
   `live_yeast`. This closes limitation 4 and makes the checker correct rather than
   conservative.
2. **A pantry.** Ship a small, sourced ingredient database so tags are not hand-written.
3. **Quantity-aware conflicts.** Ratio thresholds, not booleans.
4. **A dietary policy layer** for kashrut/halal/vegan, as an opt-in rule set rather than
   built-in chemistry.

---

## References

1. McGill Office for Science and Society. *Why can't I use fresh pineapple to make Jell-O?*
   <https://www.mcgill.ca/oss/article/general-science-you-asked/why-cant-i-use-fresh-pineapple-make-jell-o>
2. Snopes. *Shrimp, Vitamin C and Arsenic.* <https://www.snopes.com/fact-check/prawn-shopped/>
3. US News. *Debunking the Myth of Food Combining.*
   <https://health.usnews.com/health-news/blogs/eat-run/2015/05/12/debunking-the-myth-of-food-combining>
4. FDA. *Food Allergens.* <https://www.fda.gov/food/food-allergens>
5. UK FSA. *Natasha's Law / allergen labelling.*
   <https://www.food.gov.uk/business-guidance/allergan-information>

[snopes]: https://www.snopes.com/fact-check/prawn-shopped/
[usnews]: https://health.usnews.com/health-news/blogs/eat-run/2015/05/12/debunking-the-myth-of-food-combining
[mcgill]: https://www.mcgill.ca/oss/article/general-science-you-asked/why-cant-i-use-fresh-pineapple-make-jell-o
