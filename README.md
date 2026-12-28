# chef-lang

A new programming language called **Chef** — designed and built from scratch.

> Status: early design. Nothing is implemented yet; this repo holds the spec, notes, and build log.

## Why another language?

Chef is a place to explore ideas that mainstream languages make awkward:

- **Explicit data flow.** Values move between named steps instead of hiding in mutable scope.
- **Composable recipes.** Every unit of code is a named "recipe" with declared inputs and outputs.
- **Readable by default.** Syntax should be boring and predictable; cleverness belongs in libraries, not in grammar.

## Core ideas

| Concept   | Meaning                                                        |
|-----------|----------------------------------------------------------------|
| Recipe    | A named, reusable unit of code (the only kind of function)      |
| Ingredient| An input to a recipe                                            |
| Yield     | The output of a recipe                                          |
| Step      | A single operation inside a recipe                              |
| Pantry    | The standard library / imported packages                        |
| Kitchen   | A running program — a set of recipes being executed             |

## Sketch

```
recipe Greet(ingredient name: Text) -> yield greeting: Text
  step fold: "Hello, " + name + "!"
  serve fold
end
```

Everything above is subject to change. See [`LOG.md`](./LOG.md) for decisions and dead ends as they happen.

## Roadmap

- [ ] Pin down the grammar
- [ ] Write the parser
- [ ] Build the interpreter
- [ ] Error messages a human can read
- [ ] First real program written in Chef
- [ ] Self-host (ambitious)

## Repo layout

```
chef-lang/
├── README.md   # this file
└── LOG.md      # running build log
```

Layout will grow as the compiler takes shape (`src/`, `spec/`, `examples/`).

## License

Not chosen yet.
