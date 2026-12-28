# Build Log

Small, dated notes on what changed, what broke, and what I learned. Newest first.

## 2026-12-28 — Day 0

- Created the project. Name: **Chef**.
- Wrote the first README with the core vocabulary: recipe, ingredient, yield, step, pantry, kitchen.
- Decision: no mutable global state in the language. State lives in values passed between steps.
- Decision: one kind of callable — the recipe. No separate "function" vs "method" split.
- Open question: how do we handle side effects (I/O) without special syntax?
- Open question: is `serve` the right keyword for returning a value?

Next up: sketch the grammar for a single recipe, then decide on a tokenizer strategy.
