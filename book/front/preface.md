# Preface

This book is the [rust-tuts](https://github.com/hexuria/rust-tuts) course in print form. It has three parts: Rust basics, advanced Rust, and design patterns in Rust. It is written for programmers who want to understand Rust properly, not only get code past the compiler.

## How the book is built

The book is generated from the course repository by one command, `cargo xtask book`. Nothing in it is typed twice:

- Each chapter is one lesson of the course. It starts with a **primer**: the big picture, a mental model, why Rust works the way it does, and the background the exercises take for granted. The lesson itself follows: rules, worked examples, quizzes and graded exercises.
- Every Rust code block in the text is backed by a file in the lesson's Cargo package. The course checker compiles and runs each one on rustc 1.97.0 (edition 2024): runnable examples must print what the text says, and blocks that must fail must fail with the error the text names.
- The exercise stubs and reference solutions at the end of each chapter are read from the lesson crate when the book is built, so they are always the code that the tests check.
- Quiz answers and folded solutions are collected at the end of each chapter. Where the text had an answer, you will find a link to it, and each answer links back.

## How to use it

Read a chapter's primer first, then the lesson. Predict the result of each quiz before you look up the answer. Then do the exercises in the real crate, not on paper:

```sh
git clone https://github.com/hexuria/rust-tuts
cd rust-tuts
cargo test -p basics-05-ownership                      # your work in src/exercises.rs
cargo test -p basics-05-ownership --features solutions # the reference solutions
cargo run -p basics-05-ownership --example s02_moves   # any example named under a code block
```

The line under each code block names the file behind it and the command that runs it. The repository's `SETUP.md` explains how to install the pinned toolchain.

Work through the parts in order: later lessons assume earlier ones. The design patterns part assumes you are comfortable with traits, generics, closures and smart pointers from the advanced part.

## Conventions

- `code` in running text is Rust or a shell command.
- A block with no highlighting is output, a diagram or a shell session.
- Links point inside this book when the target is in it, and to the repository on GitHub otherwise.
