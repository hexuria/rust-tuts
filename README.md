# Rust Tutorials

A three-part Rust course: the basics, advanced Rust, and idiomatic design patterns. Each lesson is a deep dive with code, "predict what happens" quizzes (answers are folded under **Answer**), four graded exercises with hints and solutions, and a cheat sheet.

## Learning path

Work through the parts in order. Each part has an overview page with a short version of every lesson, then one deep dive per lesson.

### [Part 1: Rust Basics](course/01-basics/README.md)

1. [Variables, mutability, shadowing and constants](course/01-basics/01-variables/README.md)
2. [Basic types, properly](course/01-basics/02-types/README.md)
3. [Functions and expressions](course/01-basics/03-functions/README.md)
4. [Control flow, properly](course/01-basics/04-control-flow/README.md)
5. [Ownership, properly](course/01-basics/05-ownership/README.md)
6. [Borrowing and references](course/01-basics/06-borrowing/README.md)
7. [Structs, enums and pattern matching](course/01-basics/07-structs-enums/README.md)
8. [Option, Result and error handling](course/01-basics/08-errors/README.md)

### [Part 2: Advanced Rust](course/02-advanced/README.md)

1. [Lifetimes in depth](course/02-advanced/01-lifetimes/README.md)
2. [Traits and generics, all the way down](course/02-advanced/02-traits-generics/README.md)
3. [Trait objects and dynamic dispatch](course/02-advanced/03-trait-objects/README.md)
4. [Closures and iterators, from the inside](course/02-advanced/04-closures-iterators/README.md)
5. [Smart pointers and interior mutability](course/02-advanced/05-smart-pointers/README.md)
6. [Fearless concurrency](course/02-advanced/06-concurrency/README.md)
7. [Async Rust, from poll to production](course/02-advanced/07-async/README.md)
8. [Macros: from macro\_rules to derive](course/02-advanced/08-macros/README.md)
9. [Unsafe Rust and FFI](course/02-advanced/09-unsafe-ffi/README.md)

### [Part 3: Rust Design Patterns](course/03-patterns/README.md)

1. [Newtype](course/03-patterns/01-newtype/README.md)
2. [Builder](course/03-patterns/02-builder/README.md)
3. [Typestate](course/03-patterns/03-typestate/README.md)
4. [RAII and guards](course/03-patterns/04-raii/README.md)
5. [Strategy: traits, closures and enums](course/03-patterns/05-strategy/README.md)
6. [State machines](course/03-patterns/06-state/README.md)
7. [Command and undo](course/03-patterns/07-command/README.md)
8. [Observer: callbacks, Weak and channels](course/03-patterns/08-observer/README.md)
9. [Visitor and enum dispatch](course/03-patterns/09-visitor/README.md)
10. [Extension and sealed traits](course/03-patterns/10-extension/README.md)

## Status

This is the first export of the interactive pages to markdown. The next step turns every lesson into a runnable Cargo crate with its examples, exercises and tests, checked in CI.
