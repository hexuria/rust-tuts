# Overview examples

The code from [the Rust Basics overview page](../README.md), as runnable examples and
compile-fail snippets. Each file starts with the overview section it belongs to.

- `examples/`: `cargo run -p basics-00-overview --example <name>`. Exercise solutions are
  examples too (with a small `main` added where the solution is only a function).
- `snippets/`: programs that must fail to compile; the `// expect-error:` header names the
  error code rustc must report.

Check everything with `cargo xtask check course/01-basics/00-overview`. This package has no
exercises module: the graded exercises live in the deep-dive lessons (`01-variables/` onwards).
