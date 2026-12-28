# The business case

You asked whether Dish could support small food businesses, link stock, and run a real-time
supply chain. Here is the honest version: **one part of that is a genuine wedge, and the rest
is a different company.**

## The part that is real

Every inventory system in hospitality forecasts demand from **history**: last week you used
X, so this week you will probably use X.

Dish knows **intent**. A recipe declares exactly what it consumes:

```
ingredient butter: Fat = 40 g
```

Multiply by covers and you get the exact requirement, before service, per dish, per menu:

```
$ dish plan tomato-soup.dish jollof-rice.dish greek-salad.dish --times 120

  item                     quantity
  -------------------- ------------
  butter                    4.80 kg
  cheese                   12.00 kg
  onion                    30.00 kg
  rice                     36.00 kg
  salt                      2.28 kg
  stock                     60.00 l
  tomato                  156.00 kg

  10 line(s) to procure.
```

That is not a forecast. It is a bill of materials, and it comes from the same file the
checker validated and the renderer published. **No other system in a small kitchen has that
number, because no other system knows what the recipe is made of.**

That is the wedge: *recipe-derived demand*, not history-derived demand.

## The `request` primitive

The language now has one more effect:

```
step prep {
  request(butter, 2 kg)
}
```

Like `heat`, it states an **intent** and lets a driver resolve it:

| Driver | `request(butter, 2 kg)` becomes |
|---|---|
| print | "make sure 2 kg of butter is available" |
| prose | "Make sure you have 2 kg of butter to hand." |
| procurement | a purchase order line |
| prep | a job for the commis |

That is the same architectural bet as everything else in Dish: the recipe says *what*, the
driver says *how*. A supplier integration is a driver, not a language change.

## The part that is a different company

"Real-time supply chain monitoring" is inventory management / ERP / procurement SaaS. That
market is large and extremely crowded: MarketMan, BlueCart, Craftable, Restaurant365,
Apicbase, Toast, and dozens more. Building it means supplier integrations, EDI, price
feeds, delivery windows, invoice matching, and a sales team.

Dish should **not** build that. It should be the thing that feeds it:

```
recipes → demand → [export] → existing inventory system
```

An integration, not a replacement. The 195-country dataset and the pantry are already the
shape of a catalogue; adding price and supplier columns turns `dish plan` into a purchasing
document without inventing a new product.

## Employment: the honest claim

Software does not create jobs directly. What it can do is lower the capital and skill needed
to run a food business:

- **Less waste.** Exact quantities instead of "buy a case, throw half away."
- **Fewer stockouts.** Demand known before service, not discovered during it.
- **Less admin.** The recipe, the safety record and the order come from one file.
- **Lower skill floor.** A new hire can follow checked instructions instead of relying on a
  chef's memory.

That preserves and creates employment by making small kitchens survivable — which is a real
claim, and a much weaker one than "this software creates jobs." Do not oversell it.

## What would have to be true

| Assumption | Status |
|---|---|
| Recipes are the source of truth for consumption | **True**, but only if the kitchen actually writes them in Dish |
| Small kitchens want a bill of materials | Probably — they currently estimate on a pad |
| They will author recipes in a DSL | **Unproven.** Needs an import path or an editor |
| Suppliers will accept machine orders | Sometimes; EDI is painful, email is not |
| The saving beats the switching cost | Unknown; this is the real question |

## The failure mode to avoid

Becoming an ERP. Every feature request will be "can it also track invoices / staff hours /
allergens across sites / waste logs." Each is reasonable, and together they turn a sharp
language into a bad ERP. The discipline is the same one that keeps the grammar small:

> **Dish computes what a recipe requires. It does not run the business.**

## A realistic first customer

Not a restaurant. A **small producer**: a bakery, a sauce maker, a meal-kit operator, a
caterer. They have a fixed, repeating menu, real ingredient costs, and enough volume that a
5 % waste reduction pays for software. They also already write recipes down, which is the
adoption precondition.

## What to build next, if this is the direction

1. **Prices and suppliers in the pantry** — `butter` gains a cost per kg and a supplier. Then
   `dish plan` prints money, not just grams. This is the single highest-value addition.
2. **Export** — CSV/JSON of the demand sheet, so it drops into whatever they already use.
3. **A `serves` declaration** — so `--covers 120` is exact instead of `--times 120`.
4. **Recipe import** — paste a recipe URL, get a `.dish` file. Without this, nothing else
   gets used.
