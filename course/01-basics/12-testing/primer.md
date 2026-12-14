# Primer: Testing and documentation

*This primer explains what a Rust test really is, how to decide what to test, and the library tools the exercises use without the lesson teaching them. The lesson, with every attribute and command, follows.*

## The big picture

Rust's type checker and borrow checker rule out whole classes of bugs before your program runs: null dereferences, data races, use after free, a forgotten `match` arm. They cannot tell you whether `to_roman(1994)` returns `"MCMXCIV"`. Logic errors are still yours to catch, and tests are how you catch them.

Rust's answer has three parts, all in the standard toolchain:

- **The test harness** (libtest) runs functions marked `#[test]`. No framework to pick, no runner to install: `cargo test` works in every project.
- **Three kinds of tests**, distinguished by where they live and what they can see: unit tests inside the crate, integration tests in `tests/`, and doctests in documentation comments.
- **Documentation as code.** `cargo doc` turns `///` comments into HTML, and every example in those comments is compiled and run by `cargo test`, so examples cannot quietly go stale.

The lesson covers the attributes, the macros and the command line. This primer is about the model underneath and about writing tests that are worth having.

## Mental model

### A test is a function that does not panic

There is no magic in `#[test]`. The harness collects every marked function, runs each one (normally on a separate thread, several at a time), and records a failure when the test panics. `assert_eq!` and friends are ordinary macros that panic with a helpful message. Here is the core idea in a few lines of plain Rust:

```rust
use std::thread;

fn passing() {
    assert_eq!(2 + 2, 4);
}

fn failing() {
    assert_eq!(2 + 2, 5, "arithmetic is broken");
}

fn main() {
    // Roughly what libtest does: run each test function on a thread of its own
    // and count a panic as a failure. The panic message goes to stderr.
    let tests: [(&str, fn()); 2] = [("passing", passing), ("failing", failing)];
    for (name, test) in tests {
        let ok = thread::spawn(test).join().is_ok();
        println!("test {name} ... {}", if ok { "ok" } else { "FAILED" });
    }
}
```

▶ Run: `cargo run -p basics-12-testing --example p01_harness_in_miniature`

Everything else follows from this. A panic in one test does not stop the others, because the harness catches it and moves on. `#[should_panic]` flips the verdict. A test that returns `Result` fails on `Err` instead of a panic. And because tests share a process and run concurrently, anything global (environment variables, the current directory, a file path) is shared between them.

### Three builds, three points of view

```text
                       compiled with   sees                     runs as
unit tests             cfg(test)       everything, via          one binary per
(#[cfg(test)] mod)                     use super::*             lib or bin target
integration tests      a normal build  the pub API only         one binary per
(tests/*.rs)           of your library                          file in tests/
doctests               a normal build  the pub API only         merged into one binary
(/// ``` blocks)       of your library                          where possible (2024)
```

The table explains most surprises. A `#[cfg(test)]` helper exists only in the first row. A doctest must write `use basics_12_testing::...` because it sits outside your crate. The lesson's section "Running tests: selecting and controlling them" shows a real run with all three.

## Why Rust does it this way

Many languages keep tests in a separate tree and need a third-party framework: JUnit for Java, pytest for Python, Jest or Vitest for JavaScript. Go is the closest relative: `go test` is built in, and test files sit next to the code. Rust goes one step further and lets unit tests live in the *same file*, in a child module. Because privacy in Rust is per module (lesson 11), a child module may call its parent's private functions, so you can test internals without making them public and without reflection tricks. `#[cfg(test)]` then removes that module from normal builds, so test code costs nothing in your binary.

Doctests come from the same idea: documentation that is not checked drifts. Python has `doctest` too, but in Rust it is on by default for every library, so a library's examples are compiled and run every time its own tests run.

What Rust leaves out on purpose: there is no built-in mocking library and no fixtures system. Traits fill the role of mocks (the lesson's "Fakes through traits" section), and plain functions fill the role of fixtures. Crates such as `proptest` (property-based testing) and `insta` (snapshot testing) add more when you need it.

### What makes a test worth having

- **Boundaries.** Bugs live at the edges: 0, 1, the maximum, one past it. Exercise 1's table tests 3999 and 4000; exercise 4 tests the largest value that fits a `u64` and the first that does not.
- **Invariants.** Some properties must hold for *every* input, whatever the exact answer is. `ex2_shares_add_up` checks 350 inputs against three properties (the right length, the right sum, shares that differ by at most one) instead of listing 350 expected vectors. That is property-based testing done by hand; `proptest` generates the inputs for you and shrinks a failing one to the smallest example.
- **Errors, one per rule.** Exercise 4's error table has one row per rule, so a failing row names the rule you broke.
- **Determinism.** A test that reads the real clock, the network or a random number generator can pass today and fail tomorrow (a **flaky** test). Put the dependency behind a trait and hand the code a fake, as exercise 5 does.

## Before the exercises

**Comparing `Option<String>` with a string literal.** The table test in `ex1_roman_table` writes `to_roman(n).as_deref()`. `Option<String>` and `Option<&str>` are different types, so they cannot be compared directly. `as_deref` borrows the inside of the option through `Deref`, turning `&Option<String>` into `Option<&str>`:

```rust
let got: Option<String> = Some("IV".to_string());
// Option<String> and Option<&str> are different types, so this does not compile:
// assert_eq!(got, Some("IV"));
// as_deref borrows the String inside as a &str, without moving or cloning:
println!("{}", got.as_deref() == Some("IV")); // true
println!("{}", got.is_some()); // true: `got` is still usable
```

▶ Run: `cargo run -p basics-12-testing --example p02_as_deref`

The solution keeps its numeral table in a `const` array of `(u32, &str)` pairs and loops over it with `for (value, symbol) in TABLE`. A `for` loop takes array elements by value (arrays implement `IntoIterator` since Rust 1.53), and the tuple pattern unpacks each pair.

**`#[should_panic(expected = ...)]` and `assert!` with a message.** Exercise 2 must panic with a message that *contains* `parts must be greater than zero`. `assert!(parts > 0, "parts must be greater than zero")` does exactly that, and unlike `debug_assert!` it stays active in release builds.

**Characters, not bytes.** `slugify` must handle `"Crème brûlée"`. A `&str` is UTF-8, so `len()` counts bytes, while `chars()` yields Unicode scalar values one at a time. The ASCII helpers then answer per character:

```rust
let word = "Crème";
println!("{} bytes, {} chars", word.len(), word.chars().count()); // 6 bytes, 5 chars

// chars() yields Unicode scalar values; `è` is one char, and it is not ASCII.
let kinds: Vec<String> = word
    .chars()
    .map(|c| format!("{c}:{}", if c.is_ascii_alphanumeric() { "keep" } else { "other" }))
    .collect();
println!("{}", kinds.join(" ")); // C:keep r:keep è:other m:keep e:keep

println!("{}", 'E'.to_ascii_lowercase()); // e
```

▶ Run: `cargo run -p basics-12-testing --example p03_chars_not_bytes`

So `è` counts as a separator, which is why the expected slug is `"cr-me-br-l-e"`.

**How `ex3_slugify_has_a_doctest` reads your source.** `include_str!("../src/exercises.rs")` embeds a file's contents as a `&'static str` at compile time, with the path relative to the file that contains the macro. The test then scans the doc comment above `pub fn slugify` for an `# Examples` heading and an `assert_eq!(slugify(..), ..)` line inside a code fence. The two `#[cfg(feature = ...)]` lines in front of `let src` are attributes on statements: only one of the two `let`s is compiled. For the doctest itself, remember it is an outside crate: start it with `use basics_12_testing::exercises::slugify;`.

**Checked arithmetic, chained.** Exercise 4 must report `Overflow` instead of panicking or wrapping. Three tools combine: `str::parse::<u64>` returns `Err` when the digits do not fit, `checked_mul` and `checked_add` return `None` on overflow, and `Option::ok_or` turns a `None` into the error you choose:

```rust
fn hours_plus(total: u64, digits: &str) -> Result<u64, &'static str> {
    // Parsing fails on overflow too: "99999999999999999999" does not fit a u64.
    let n: u64 = digits.parse().map_err(|_| "too big")?;
    n.checked_mul(3600) // Option<u64>: None on overflow
        .and_then(|secs| total.checked_add(secs)) // still None if either step overflowed
        .ok_or("too big") // Option -> Result
}

fn main() {
    println!("{:?}", hours_plus(1800, "1")); // Ok(5400)
    println!("{:?}", hours_plus(0, "99999999999999999999")); // Err("too big")
    println!("{:?}", hours_plus(u64::MAX, "1")); // Err("too big")
}
```

▶ Run: `cargo run -p basics-12-testing --example p04_checked_arithmetic`

`Duration::from_secs(total)` then builds the result; the tests compare `Duration` values with `==`.

**Why the fake clock needs `Cell`.** In the exercise 5 tests, the session holds `&clock` while the test calls `clock.advance(..)`. With a plain `u64` field, `advance` would need `&mut self`, and the borrow checker refuses a mutable borrow while a shared one is alive:

```rust
struct FakeClock {
    now: u64,
}

impl FakeClock {
    fn advance(&mut self, secs: u64) {
        self.now += secs;
    }
}

struct Session<C> {
    clock: C,
}

fn main() {
    let mut clock = FakeClock { now: 0 };
    let session = Session { clock: &clock };
    clock.advance(30); // error[E0502]: cannot borrow `clock` as mutable because it is also borrowed as immutable
    println!("{}", session.clock.now);
}
```

▶ Must fail with E0502: [snippets/p05_advance_with_mut_self.rs](snippets/p05_advance_with_mut_self.rs)

`Cell<u64>` is **interior mutability**: `get` copies the value out and `set` replaces it, both through `&self`. That is safe because a `Cell` never hands out a reference to its contents, and a `Cell` cannot be shared between threads. The given `impl<C: Clock + ?Sized> Clock for &C` is a **blanket impl**: it makes every shared reference to a clock a clock, so `Session<&FakeClock>` works. `self` there has type `&&C`, hence `(**self).now()`, and `?Sized` lets `C` be a trait object, so `&dyn Clock` qualifies too:

```rust
use std::cell::Cell;

trait Clock {
    fn now(&self) -> u64;
}

// A shared reference to any clock is a clock: (**self) goes from &&C to C.
// ?Sized lets C be a trait object too, so &dyn Clock is a Clock.
impl<C: Clock + ?Sized> Clock for &C {
    fn now(&self) -> u64 {
        (**self).now()
    }
}

struct FakeClock {
    now: Cell<u64>,
}

impl FakeClock {
    fn advance(&self, secs: u64) {
        // &self is enough: Cell lets us replace the Copy value inside.
        self.now.set(self.now.get() + secs);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> u64 {
        self.now.get()
    }
}

struct Watcher<C: Clock> {
    clock: C,
}

fn main() {
    let fake = FakeClock { now: Cell::new(10) };
    let by_ref = Watcher { clock: &fake }; // Watcher<&FakeClock>
    let by_dyn: Watcher<&dyn Clock> = Watcher { clock: &fake };
    println!("{} {}", by_ref.clock.now(), by_dyn.clock.now()); // 10 10
    fake.advance(5); // allowed while both watchers still borrow `fake`
    println!("{} {}", by_ref.clock.now(), by_dyn.clock.now()); // 15 15
}
```

▶ Run: `cargo run -p basics-12-testing --example p06_cell_and_ref_impl`

Finally, `saturating_sub` (subtraction that stops at 0) keeps `remaining()` from underflowing once the timeout has passed. Smart pointers and `?Sized` get full treatment in the advanced part; for now, these few lines are all exercise 5 needs.

## Words to know

- **test harness**: the code that finds, runs and reports tests; for `#[test]` that is libtest.
- **test target**: one test binary that Cargo builds: the library's unit tests, one per `tests/*.rs` file, and the doctests.
- **unit test**: a test inside the crate, usually in `#[cfg(test)] mod tests`, with access to private items.
- **integration test**: a file in `tests/`, a separate crate that sees only the public API.
- **doctest**: a code block in a doc comment, compiled and run as an outside crate.
- **regression test**: a test added for a bug you fixed, so the bug cannot come back unnoticed.
- **test double**: anything that stands in for a real dependency in a test. A **stub** returns canned answers, a **fake** is a small working implementation (a clock you can advance), a **mock** also records calls so the test can check them.
- **property**: a statement that must hold for every input, such as "the shares add up to the total".
- **flaky test**: a test whose result changes between runs without a code change.
- **interior mutability**: changing a value through a shared reference, with a type such as `Cell` that makes it safe.

## Common misconceptions

- **"Tests run one after another, top to bottom."** They run concurrently in an order you do not control. Tests that touch shared global state need `--test-threads=1` or, better, no shared state.
- **"`assert!` is removed in release builds."** Only the `debug_assert!` family is. `assert!` always runs, in tests and in production code.
- **"Integration tests can use my `#[cfg(test)]` helpers."** Your library is built without `cfg(test)` for them. Put shared helpers in `tests/common/mod.rs`, or make them public.
- **"Mocking needs a framework."** A trait and a small struct in `mod tests` cover most cases with no dependencies, and generic code pays nothing for it at run time.
- **"Doc comments in my binary are tested."** Doctests run for library targets only.
- **"Every test passed, so the code is correct."** Tests show the cases you thought of. Boundaries, invariants and one error case per rule make that set much larger for little effort.

## Where to go next

- The Book, chapter 11: [Writing automated tests](https://doc.rust-lang.org/book/ch11-00-testing.html)
- The rustdoc book: [Documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html)
- std docs: [`std::cell::Cell`](https://doc.rust-lang.org/std/cell/struct.Cell.html) and [`Option::as_deref`](https://doc.rust-lang.org/std/option/enum.Option.html#method.as_deref)
- [proptest](https://docs.rs/proptest) for property-based testing
