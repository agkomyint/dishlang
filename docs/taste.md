# Taste

You cannot derive flavour from physics. Anyone who tells you otherwise is selling
something. But you *can* compute a **sensory profile** from state the simulation already
tracks, and that is enough to test a recipe.

The distinction that makes this honest:

> **Taste cannot be automated. Tasting can be made reproducible.**

## What a taste model can be

Nine numbers, each a proxy with a stated mechanism:

| Dimension | Computed from | Mechanism |
|---|---|---|
| `juiciness` | retained water ÷ initial water | water is what makes meat feel wet |
| `tenderness` | myosin denaturation + collagen conversion − actin penalty | three proteins, three effects |
| `aroma` | Maillard accumulation | browning *is* the roasted note |
| `umami` | Maillard + water-loss concentration | glutamate concentrates as water leaves |
| `saltiness` | salt mass ÷ total mass | 1.5 % by mass reads fully seasoned |
| `sourness` | acid mass ÷ total mass | 0.8 % reads fully sour |
| `sweetness` | sugar mass ÷ total mass | 8 % reads fully sweet |
| `bitterness` | peak surface temp above 200 °C | pyrolysis, not Maillard |
| `doneness` | core temperature | how far through the range it got |

### The three-protein tenderness model

This is the one worth getting right, because "tender" is not monotonic in temperature.

- **Myosin** denatures 40–52 °C. This is what makes meat firm and opaque — and pleasant.
- **Collagen** converts to gelatin only above ~70 °C, and only *slowly*: hours, not minutes.
- **Actin** denatures above ~73 °C. This is what makes meat dry and chalky.

So a medium-rare steak (57 °C) is tender because myosin is done and actin is untouched.
A braise at 85 °C for three hours is tender for a *different reason* — collagen gave up.
A chicken breast at 80 °C is tender-ish but drier, because actin went.

One temperature, three mechanisms, and the model has to distinguish them or it will tell you
a medium-rare steak is "underdone".

## What it looks like

```
$ dish run examples/sear-steak.dish --driver sim

  taste profile  (proxies computed from state — not perception)
  juiciness   #################... 0.83
  tenderness  ##############...... 0.70
  aroma       ######.............. 0.31
  umami       #####............... 0.24
  saltiness   ################.... 0.79
  sourness    .................... 0.00
  sweetness   .................... 0.00
  bitterness  .................... 0.00
  doneness    #######............. 0.35

  verdict: balanced
```

And because it is just numbers, it can be **asserted**:

```
recipe SearSteak {
  ...
  expect(juiciness, at_least: 0.70)
  expect(tenderness, at_least: 0.60)
  expect(saltiness, at_least: 0.60)
}
```

```
$ dish test examples/sear-steak.dish
  pass  juiciness   at_least 0.70       actual 0.83
  pass  tenderness  at_least 0.60       actual 0.70
  pass  saltiness   at_least 0.60       actual 0.79
  all expectations met.
```

That is the test pipeline. Change the recipe, run `dish test`, find out whether you made it
drier before you cook it.

## It already caught a bad recipe

`examples/roast-chicken.dish` is **safe** — it reaches 74 °C — but the taste model says:

```
  juiciness   0.00      verdict: dry
  aroma       1.00
```

45 minutes at 200 °C uncovered, with no fat barrier, dries a bird out. The safety checker
would have passed it. The taste model is the one that complains.

## What this is *not*

1. **Not perception.** These are proxies. A real sensory panel measures human response;
   these numbers correlate with it at best.
2. **Not calibrated.** The constants (1.5 % salt, 5400 s collagen half-time, 0.8 % acid) are
   reasoned estimates, not fitted to data. They are good for *relative* comparison — did this
   change make it juicier? — not for absolute claims.
3. **Not flavour.** No volatile aroma compounds, no aroma-release modelling, no interaction
   between salt and perceived sweetness. `umami` is a crude two-term proxy.
4. **Not texture.** No chewiness, no crust crispness, no mouthfeel. `tenderness` is protein
   chemistry, not mechanical testing.
5. **One moisture scalar.** Water is lumped across the whole piece. This over-dries long oven
   cooks, because a real bird keeps interior water while its surface dries.

## The fourth layer: human tasting, made reproducible

The thing that makes this a *pipeline* rather than a toy is pinning the human step to
everything else:

```
recipe + model version + measured curve + taster verdict = a reproducible experiment
```

If the recipe hash and model version match, the same tasting can be repeated. That is what
"testing taste" actually means — not automating the tongue, but making the experiment
repeatable so a taster's verdict is evidence rather than anecdote.

## Next

1. **Calibrate against a panel.** Ten tasters, ten recipes, regress the weights. Until then
   every constant is a guess with a citation-shaped story.
2. **Separate surface and interior moisture.** One scalar is the model's biggest lie.
3. **Aroma chemistry.** Volatile release is a real field; it is not the same as browning.
4. **Shape factors.** Bulky items are still heated by a slab approximation with a fudge
   factor of 1.8.
