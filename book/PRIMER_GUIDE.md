# Writing a primer

Every deep-dive lesson has a `primer.md` next to its `README.md`. The primer is the first chapter of the lesson in the PDF books, and it reads fine on GitHub too. It teaches what the lesson and its exercises take for granted: the mental model, the reason Rust works this way, and the background a reader needs before the details make sense.

## What a primer is for

The lesson README is a tour of the rules, with quizzes and graded exercises. The primer comes first and answers different questions:

- **What is the idea, and why does it exist?** The problem the feature solves, what other languages do instead, and what Rust trades for it.
- **How should I picture it?** One or two mental models, with an ASCII diagram where a picture helps.
- **What do the exercises assume?** Read `src/exercises.rs`, `src/solutions.rs` and `tests/exercises.rs`. List the APIs, traits, idioms and concepts they use that the README does not teach (or only uses in passing), and explain each one briefly.
- **Which words matter?** A short glossary of the terms the lesson uses.
- **What do people get wrong?** Misconceptions, especially ones carried over from other languages.

A primer does not repeat the lesson. If the README already explains something well, point to its section instead of explaining it again.

## Shape

Use this outline. Rename or drop a section when it does not fit; keep the order.

```text
# Primer: <the lesson's title>

*One or two sentences: what this primer gives you, and that the lesson follows.*

## The big picture          the problem, the idea, where it sits in Rust
## Mental model             how to picture it (diagrams welcome)
## Why Rust does it this way  design reasons and trade-offs, briefly compared with C, C++, Go, Java, Python or JavaScript where that helps
## Before the exercises     what src/exercises.rs and the tests assume, item by item
## Words to know            a glossary as a bullet list: **term**: meaning
## Common misconceptions    as a bullet list
## Where to go next         2 to 5 links to official docs (the Book, the Reference, std docs, the Rustonomicon, the async book, crate docs)
```

Length: about 1,200 to 2,000 words. Two to five code examples is typical.

## Code in a primer

Every `rust` code block must be backed by a file the checker runs, exactly like lesson code. `cargo xtask check` fails if a block has no backing file or differs from it.

- **Runs:** add `examples/pNN_<what>.rs` (`p` for primer, `NN` a two-digit counter in primer order). Its first line is `// Primer: <section heading>`. Add `// expect-stdout:` with the exact output when the output is deterministic, or `// expect: panic`, `// expect: exit-code N`, `// expect: no-run`. Under the block write:

  ```text
  ▶ Run: `cargo run -p <package> --example pNN_<what>`
  ```

- **Must not compile:** add `snippets/pNN_<what>.rs` whose first lines are `// Primer: <section heading>` and `// expect-error: E0xxx` (or a bare `// expect-error` for errors without a code). It must be a complete program whose only error is the one you are showing. Under the block write:

  ```text
  ▶ Must fail with E0xxx: [snippets/pNN_<what>.rs](snippets/pNN_<what>.rs)
  ```

- **The block must equal the file** without its `// Primer` line and its `// expect...` lines. When the file is only `fn main() { ... }`, the block may show just the body of `main`, dedented by four spaces. Nothing else may differ: same comments, same spacing.
- Put printed output in a comment on the line that prints it (`println!("{n}"); // 42`), matching the `expect-stdout` block.
- Diagrams, shell commands and output go in `text` or `sh` blocks; those are not checked.
- Quote compiler messages only from real output of the pinned toolchain (`rustc --edition 2024`).

Check one lesson with `cargo xtask check course/<part>/<lesson>`.

## Style

- Plain, direct English, second person. Short paragraphs.
- No em dashes or en dashes; use a colon, a comma, parentheses or a new sentence.
- Accurate for Rust 1.97 and edition 2024. When a claim depends on a version (a stabilisation, a crate version), say which.
- Link only to official documentation with stable URLs.
- Inline code in backticks. Bold sparingly, for the term being defined.
