# Build Log

Small, dated notes on what changed, what broke, and what I learned. Newest first.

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
