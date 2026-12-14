# Overview examples

The code from [the overview page](../README.md) of this part (package `patterns-00-overview`).

- `examples/`: every block on that page that runs, named `lNN_K_...` (lesson NN; K is 1 for the lesson code, 2 for the quiz, 3 for the exercise solution). Run one with `cargo run -p patterns-00-overview --example <name>`.
- `snippets/`: the quiz programs that must fail to compile, each with an `// expect-error: <code>` header.

Check everything with `cargo xtask check course/03-patterns/00-overview`.
