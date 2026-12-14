*Rust Basics · Deep dive 12 of 12*

# Testing and documentation

Rust ships a test runner and a documentation tool with every toolchain, so `cargo test` and `cargo doc` work in any project with no setup. This deep dive covers unit tests, integration tests and doctests, how to select which tests run, how to write documentation that stays correct because it is compiled and run, and a few habits that keep a test suite readable: naming, tables, fakes and float comparisons. Every code block is backed by a file in this crate that is checked with rustc 1.97 on the 2024 edition.

**Sections:** [1 · #[test] and asserts](#tests) · [2 · Panics, Result, ignore](#panics) · [3 · Unit tests](#unit) · [4 · Integration tests](#integration) · [5 · Running tests](#running) · [6 · Doc comments](#docs) · [7 · Doctests](#doctests) · [8 · Organizing tests](#organize) · [9 · Fakes and floats](#fakes) · [Exercises](#exercises) · [Cheat sheet](#recap)

## How to use this lesson

This lesson is about test code, and test code only runs under `cargo test`. Examples in `examples/` are binaries, and `cargo test` does not run the `#[test]` functions of an example unless you name it (`cargo test --example <name>`). So the code this lesson shows lives in two places:

- **Test code** (unit tests, doctests, the integration test) is real code in this crate's library: [`src/demo/`](src/demo/) and [`tests/demo_money.rs`](tests/demo_money.rs). The line under such a block says which file holds it and which command runs it, for example `▶ Tested by cargo test -p basics-12-testing demo::asserts`.
- **Everything else** follows the usual rule: runnable blocks are examples in [`examples/`](examples/) (`cargo run -p basics-12-testing --example <name>`), and blocks that must fail to compile are files in [`snippets/`](snippets/) whose header names the error.

Which command runs what:

| Command | Runs |
|---|---|
| `cargo test -p basics-12-testing` | the demo unit tests, the demo integration test, the demo doctests, and the exercise tests (which fail until you solve them) |
| `cargo test -p basics-12-testing --features solutions` | the same, with the exercises swapped for the reference solutions, plus the doctests in `src/solutions.rs`. This is what `cargo xtask check` runs, so every demo test and doctest is checked |
| `cargo test -p basics-12-testing --features failing-demo --lib failing` | [`src/demo/failing.rs`](src/demo/failing.rs), six tests that fail on purpose so you can read real failure output |
| `cargo xtask check course/01-basics/12-testing` | every example, snippet, test and doctest of this lesson |

Output quoted in this lesson comes from real runs on the pinned toolchain. Your timings, the order of test lines, the hash in `target/debug/deps/...` and the thread ids in panic messages will differ.

The exercises are in [`src/exercises.rs`](src/exercises.rs). Run `cargo test -p basics-12-testing` until the exercise tests pass. Reference solutions are in [`src/solutions.rs`](src/solutions.rs).

<a id="tests"></a>

## `#[test]` and the assert macros

A test is a function with no arguments marked `#[test]`. `cargo test` compiles your crate in test mode, collects every `#[test]` function, runs each one on its own thread, and reports which ones panicked. A test passes if it returns without panicking and fails if it panics. That is the whole model; everything else in this lesson builds on it.

The assert macros are how a test panics with a useful message:

- `assert!(cond)` panics if `cond` is `false`.
- `assert_eq!(left, right)` panics if `left != right`, and prints both values with `Debug`.
- `assert_ne!(left, right)` panics if `left == right`.

All three take an optional message after the required arguments, written like `format!`. Use it: the message is the only context you get when a test fails in CI.

```rust
// src/demo/asserts.rs
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[derive(Debug, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn mirror(p: Point) -> Point {
    Point { x: -p.x, y: p.y }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 2), 4);
    }

    #[test]
    fn add_is_commutative() {
        let (a, b) = (3, 5);
        assert!(
            add(a, b) == add(b, a),
            "add({a}, {b}) should equal add({b}, {a})"
        );
    }

    #[test]
    fn mirror_flips_x_only() {
        let p = mirror(Point { x: 3, y: 4 });
        assert_eq!(p, Point { x: -3, y: 4 }, "mirror gave {p:?}");
        assert_ne!(p.x, 3);
    }
}
```

▶ Tested by `cargo test -p basics-12-testing demo::asserts` ([src/demo/asserts.rs](src/demo/asserts.rs); the file adds doc comments and one more test, `prints_progress`)

`assert_eq!` compares through references, so `p` is still usable after it, which is why the message can print `{p:?}`. The `#[cfg(test)] mod tests` wrapper is explained in [section 3](#unit).

The macros are not test-only. They are ordinary macros that panic, so you can use them in any code to check an invariant. `debug_assert!`, `debug_assert_eq!` and `debug_assert_ne!` do the same but are only checked when `debug_assertions` is on, which by default means debug builds and tests, so they cost nothing in a release build:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let (a, b) = (3, 5);
    assert!(add(a, b) == add(b, a), "add({a}, {b}) should equal add({b}, {a})");
    assert_eq!(add(2, 2), 4);
    assert_ne!(add(2, 2), 5, "2 + 2 is never 5");
    debug_assert!(add(0, 0) == 0); // checked in debug builds only
    println!("all assertions passed");
}
```

▶ Run: `cargo run -p basics-12-testing --example s01_assert_macros`

### What a failure looks like

When `assert_eq!` fails, it panics with the expression's message, then both values:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    assert_eq!(add(2, 2), 5, "2 + 2 should be {}", 5);
}
```

▶ Run: `cargo run -p basics-12-testing --example s01_assert_eq_failure` (panics on purpose)

```text
thread 'main' (30094) panicked at course/01-basics/12-testing/examples/s01_assert_eq_failure.rs:13:5:
assertion `left == right` failed: 2 + 2 should be 5
  left: 4
 right: 5
```

Inside `cargo test`, the same panic is captured and printed in a `failures:` block at the end of the run, under the test's full path. This is real output from `cargo test -p basics-12-testing --features failing-demo --lib failing`, trimmed to three of its six tests:

```text
running 6 tests
test demo::failing::assert_eq_fails ... FAILED
test demo::failing::assert_fails ... FAILED
test demo::failing::structs_differ ... FAILED
...

failures:

---- demo::failing::assert_eq_fails stdout ----

thread 'demo::failing::assert_eq_fails' (2036) panicked at course/01-basics/12-testing/src/demo/failing.rs:11:5:
assertion `left == right` failed: 2 + 2 should be 5
  left: 4
 right: 5
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- demo::failing::assert_fails stdout ----

thread 'demo::failing::assert_fails' (2037) panicked at course/01-basics/12-testing/src/demo/failing.rs:17:5:
expected no items, got [1, 2, 3]

---- demo::failing::structs_differ stdout ----

thread 'demo::failing::structs_differ' (2042) panicked at course/01-basics/12-testing/src/demo/failing.rs:22:5:
assertion `left == right` failed
  left: Point { x: -1, y: 2 }
 right: Point { x: 1, y: 2 }

failures:
    demo::failing::assert_eq_fails
    demo::failing::assert_fails
    demo::failing::structs_differ
    ...

test result: FAILED. 0 passed; 6 failed; 0 ignored; 0 measured; 24 filtered out; finished in 0.00s
```

Three things to notice. `assert!` with a message prints only your message, not the condition, so make the message say what was expected and what happened. `assert!` without a message prints `assertion failed: <the condition as written>`. And `assert_eq!` with no message still shows both sides, which is why it beats `assert!(a == b)` for equality.

The left and right sides of `assert_eq!` have no fixed meaning. Many codebases write `assert_eq!(actual, expected)`; pick one order and keep it.

### assert_eq! needs Debug

To print both sides on failure, `assert_eq!` and `assert_ne!` need the values to implement `Debug` as well as `PartialEq`:

```rust
#[derive(PartialEq)]
struct Meters(u32);

fn main() {
    assert_eq!(Meters(3), Meters(3));
}
```

▶ Must fail with E0277: [snippets/s01_assert_eq_needs_debug.rs](snippets/s01_assert_eq_needs_debug.rs)

```text
error[E0277]: `Meters` doesn't implement `Debug`
 --> course/01-basics/12-testing/snippets/s01_assert_eq_needs_debug.rs:8:5
  |
8 |     assert_eq!(Meters(3), Meters(3));
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `Debug` is not implemented for `Meters`
  |
  = note: add `#[derive(Debug)]` to `Meters` or manually `impl Debug for Meters`
```

The fix is `#[derive(Debug, PartialEq)]`. Deriving `Debug` on your own types is almost always worth it for this reason alone.

**Quiz:** `Meters` derives `PartialEq` but not `Debug`. Which of these compiles?

```rust
assert!(Meters(3) == Meters(3));      // (1)
assert_eq!(Meters(3), Meters(3));     // (2)
```

- **A.** Both
- **B.** Only (1)
- **C.** Only (2)

<details>
<summary>Answer</summary>

**B.** Only (1)

`assert!` only needs a `bool`, and `==` only needs `PartialEq`. `assert_eq!` also has to print both values if they differ, so it needs `Debug` (E0277 above). That's also why `assert!(a == b)` gives worse failure messages: it can't show the values.

▶ Run: `cargo run -p basics-12-testing --example quiz_s01_assert_without_debug`

▶ Must fail with E0277: [snippets/s01_assert_eq_needs_debug.rs](snippets/s01_assert_eq_needs_debug.rs)

</details>

<a id="panics"></a>

## Expecting panics, returning Result, ignoring tests

### `#[should_panic]`

Some functions are supposed to panic on bad input. `#[should_panic]` inverts the rule for one test: it passes only if the body panics.

```rust
// src/demo/panics.rs
pub fn percent(part: u32, whole: u32) -> u32 {
    if whole == 0 {
        panic!("whole must not be zero (part was {part})");
    }
    part * 100 / whole
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic]
    fn zero_whole_panics() {
        percent(1, 0);
    }

    #[test]
    #[should_panic(expected = "whole must not be zero")]
    fn zero_whole_panics_with_message() {
        percent(1, 0);
    }
}
```

▶ Tested by `cargo test -p basics-12-testing demo::panics` ([src/demo/panics.rs](src/demo/panics.rs))

Plain `#[should_panic]` passes on *any* panic, including an unrelated bug such as an index out of bounds or an arithmetic overflow. Add `expected = "..."` so the test also checks the panic message. `expected` is matched as a substring of the message, so you don't have to repeat the dynamic part (`part was 1`).

A should-panic test can fail in two ways, and the runner says which. Real output from the failing demo:

```text
---- demo::failing::did_not_panic stdout ----
note: test did not panic as expected at course/01-basics/12-testing/src/demo/failing.rs:27:4

---- demo::failing::panicked_with_another_message stdout ----

thread 'demo::failing::panicked_with_another_message' (2039) panicked at course/01-basics/12-testing/src/demo/panics.rs:10:9:
whole must not be zero (part was 1)
note: panic did not contain expected string
      panic message: "whole must not be zero (part was 1)"
 expected substring: "negative"
```

### Tests that return Result

A test can return `Result<(), E>` where `E: Debug`. It passes on `Ok(())` and fails on `Err`. This lets you use `?` instead of `.unwrap()` on every fallible step:

```rust
// inside mod tests in src/demo/panics.rs
use std::error::Error;
use std::num::ParseIntError;

#[test]
fn parses_then_computes() -> Result<(), ParseIntError> {
    let part: u32 = "21".parse()?;
    let whole: u32 = "84".parse()?;
    assert_eq!(percent(part, whole), 25);
    Ok(())
}

#[test]
fn any_error_type() -> Result<(), Box<dyn Error>> {
    let whole: u32 = "200".parse()?;
    let text = std::str::from_utf8(b"50")?;
    assert_eq!(percent(text.parse()?, whole), 25);
    Ok(())
}
```

▶ Tested by `cargo test -p basics-12-testing demo::panics` ([src/demo/panics.rs](src/demo/panics.rs))

`Box<dyn Error>` takes any error type, as in `main` (see [Option, Result and error handling](../08-errors/README.md)). When such a test returns `Err`, the failure shows the error's `Debug` form, with no line number:

```text
---- demo::failing::returned_err stdout ----
Error: ParseIntError { kind: InvalidDigit }
```

That missing location is the trade-off: `?` is shorter, but an `.expect("parsing the fixture")` tells you where it broke. To check that something *does* fail, don't return `Err`; assert on it:

```rust
#[test]
fn bad_input_is_an_err() {
    let r: Result<u32, _> = "abc".parse::<u32>();
    assert!(r.is_err());
    let e = r.unwrap_err();
    assert_eq!(e.to_string(), "invalid digit found in string");
}
```

▶ Tested by `cargo test -p basics-12-testing demo::panics` ([src/demo/panics.rs](src/demo/panics.rs))

You can't combine the two styles: `#[should_panic]` on a function that returns `Result` is rejected with "functions using `#[should_panic]` must return `()`".

### `#[ignore]`

`#[ignore]` keeps a test compiled but skips it in a normal run. Use it for tests that are slow or need something the usual machine lacks (a network service, a large file). Give the reason; it shows up in the output:

```rust
#[test]
#[ignore = "slow: adds up ten million numbers"]
fn big_sum_does_not_overflow_u64() {
    let total: u64 = (1..=10_000_000u64).sum();
    assert_eq!(total, 50_000_005_000_000);
}
```

▶ Tested by `cargo test -p basics-12-testing demo::panics -- --include-ignored` ([src/demo/panics.rs](src/demo/panics.rs))

```text
test demo::panics::tests::big_sum_does_not_overflow_u64 ... ignored, slow: adds up ten million numbers
```

Run only the ignored tests with `cargo test -- --ignored`, or everything with `cargo test -- --include-ignored`. An ignored test that nobody ever runs rots, so put the `--ignored` run in CI or a nightly job.

**Quiz:** `percent(7, 0)` panics with `whole must not be zero (part was 7)`. Does this test pass?

```rust
#[test]
#[should_panic(expected = "zero")]
fn expected_is_a_substring() {
    percent(7, 0);
}
```

- **A.** Yes
- **B.** No: `expected` must match the whole message
- **C.** No: `expected` needs the exact message including `(part was 7)`

<details>
<summary>Answer</summary>

**A.** Yes

`expected` is a substring match, so `"zero"` is enough. That's convenient but loose: a different panic that also mentions "zero" would pass too. Pick a substring that only your panic contains.

▶ Tested by the `expected_is_a_substring` test in [src/demo/panics.rs](src/demo/panics.rs) (`cargo test -p basics-12-testing expected_is_a_substring`)

</details>

<a id="unit"></a>

## Unit tests: `#[cfg(test)] mod tests`

The convention is to put unit tests in the same file as the code they test, in a child module:

<!-- not checked: the skeleton that every file in src/demo/ fills in -->
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ... { }
}
```

Each line has a job:

- `#[cfg(test)]` compiles the module only when the crate is built for testing (`cargo test` passes `--test` to rustc, which turns on `cfg(test)`). A normal `cargo build` skips it entirely, so test code and test-only helpers never end up in your binary.
- `mod tests` is an ordinary module named `tests` by convention. Its full path becomes part of every test name: `demo::money::tests::parse_price_table`.
- `use super::*;` imports everything from the parent module, private items included, so the tests can call them by their short names.

### Testing private functions

Rust's privacy rule is that a private item is visible in the module where it is defined *and in that module's descendants*. `tests` is a child of the module it tests, so it can call private functions. There's no special test visibility to learn; it's the normal rule.

```rust
// src/demo/money.rs
/// Parses a price like `"12.50"` or `"3"` into cents.
pub fn parse_price(s: &str) -> Option<u64> {
    let (whole, frac) = split_price(s)?;
    let whole: u64 = whole.parse().ok()?;
    let frac: u64 = match frac.len() {
        0 => 0,
        1 => frac.parse::<u64>().ok()? * 10,
        2 => frac.parse().ok()?,
        _ => return None,
    };
    whole.checked_mul(100)?.checked_add(frac)
}

/// Splits `"12.50"` into `("12", "50")` and `"3"` into `("3", "")`.
fn split_price(s: &str) -> Option<(&str, &str)> {
    let (whole, frac) = match s.split_once('.') {
        Some((w, f)) if !f.is_empty() => (w, f),
        Some(_) => return None, // "3."
        None => (s, ""),
    };
    let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || !digits(whole) || !digits(frac) {
        return None;
    }
    Some((whole, frac))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_price_is_private_but_testable() {
        assert_eq!(split_price("12.50"), Some(("12", "50")));
        assert_eq!(split_price("3"), Some(("3", "")));
        assert_eq!(split_price("3."), None);
        assert_eq!(split_price("+3"), None); // u64::from_str would accept "+3"
    }
}
```

▶ Tested by `cargo test -p basics-12-testing demo::money` ([src/demo/money.rs](src/demo/money.rs); the file's doc comments are longer, and its `tests` module also holds the table tests of section 8)

Should you test private functions? Test them when they hold real logic that is awkward to reach through the public API, like `split_price` here: the digit check exists because `"+3".parse::<u64>()` succeeds, and a direct test pins that down. Don't test private functions that only shuffle data around; those tests break on every refactor without catching bugs. The public behaviour is the contract, so test it first.

Test-only helpers go inside `mod tests` too, or behind their own `#[cfg(test)]`. A fixture builder or a fake (see [section 9](#fakes)) that lives there costs nothing in the real build.

**Quiz:** What does this program print with `cargo run`?

```rust
#[cfg(test)]
fn only_in_tests() -> u32 {
    42
}

fn main() {
    println!("cfg!(test) = {}", cfg!(test));
    // only_in_tests(); // what if you uncomment this?
}
```

- **A.** `cfg!(test) = true`
- **B.** `cfg!(test) = false`, and uncommenting the call is a compile error
- **C.** `cfg!(test) = false`, and uncommenting the call prints nothing extra

<details>
<summary>Answer</summary>

**B.** `cfg!(test) = false`, and uncommenting the call is a compile error

`cargo run` builds without `cfg(test)`, so `cfg!(test)` is `false` and `only_in_tests` does not exist at all. rustc says so: `error[E0425]: cannot find function `only_in_tests` in this scope`, with a note "found an item that was configured out".

▶ Run: `cargo run -p basics-12-testing --example quiz_s03_cfg_test`

▶ Must fail with E0425: [snippets/quiz_s03_cfg_test_fn_missing.rs](snippets/quiz_s03_cfg_test_fn_missing.rs)

</details>

<a id="integration"></a>

## Integration tests: the `tests/` directory

Unit tests check pieces from the inside. Integration tests check your library the way a user would: from outside, through its public API only. Cargo treats every `.rs` file directly in `tests/` as an integration test:

```text
course/01-basics/12-testing/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   └── demo/money.rs
└── tests/
    ├── common/
    │   └── mod.rs        shared helpers, not a test crate
    ├── demo_money.rs     one test crate
    └── exercises.rs      another test crate
```

The rules that follow from how Cargo builds them:

- **Each file is its own crate.** Cargo compiles `tests/demo_money.rs` and `tests/exercises.rs` separately, each linked against your library, and runs each as its own test binary (you'll see one `Running tests/...` line per file). They can't see each other.
- **Only the public API.** The test crate refers to your library by its crate name (`basics_12_testing`, the package name with `-` turned into `_`) and can use only `pub` items. That's the point: if an integration test needs a private function, your public API is missing something.
- **No `#[cfg(test)]` needed.** Files in `tests/` are only compiled by `cargo test`.
- **Your library is built normally.** It is compiled *without* `cfg(test)` when linked into an integration test, so its `#[cfg(test)]` items don't exist there (that's the quiz below).
- **Binary-only crates can't be integration tested.** A `tests/` file can't import anything from `src/main.rs`. The usual layout is a thin `main.rs` that calls into `lib.rs`, where all the logic and the tests live.

```rust
// tests/demo_money.rs
mod common;

use basics_12_testing::demo::money::parse_price;

#[test]
fn parses_typical_prices() {
    common::assert_price("12.50", 1250);
    common::assert_price("0.99", 99);
}

#[test]
fn rejects_words() {
    assert_eq!(parse_price("twelve"), None);
}
```

▶ Tested by `cargo test -p basics-12-testing --test demo_money` ([tests/demo_money.rs](tests/demo_money.rs))

### Sharing helpers: tests/common/mod.rs

To share code between integration test files, put it in `tests/common/mod.rs` and declare `mod common;` in each file that uses it. Use the `mod.rs` form, not `tests/common.rs`: Cargo would treat `common.rs` as one more test crate and print a pointless `running 0 tests` section for it. Cargo only treats `tests/*.rs` and `tests/<name>/main.rs` as test crates, so `tests/common/mod.rs` is just a module.

```rust
// tests/common/mod.rs
use basics_12_testing::demo::money::parse_price;

/// Asserts that `input` parses to `cents`, naming the input on failure.
pub fn assert_price(input: &str, cents: u64) {
    assert_eq!(parse_price(input), Some(cents), "parse_price({input:?})");
}
```

▶ Tested by `cargo test -p basics-12-testing --test demo_money` ([tests/common/mod.rs](tests/common/mod.rs))

Because `common` is compiled into each test crate separately, a helper that one test file doesn't use triggers a `dead_code` warning in that crate. Put `#![allow(dead_code)]` at the top of `common/mod.rs` once you have several test files using different helpers.

### Private means private, from outside

An integration test is outside code, so a private function is out of reach. This program stands in for one, with `money` playing the library:

```rust
mod money {
    pub fn parse_price(s: &str) -> Option<u64> {
        let (whole, _frac) = split_price(s)?;
        whole.parse::<u64>().ok().map(|w| w * 100)
    }

    fn split_price(s: &str) -> Option<(&str, &str)> {
        Some(s.split_once('.').unwrap_or((s, "")))
    }
}

fn main() {
    println!("{:?}", money::parse_price("3"));
    println!("{:?}", money::split_price("12.50"));
}
```

▶ Must fail with E0603: [snippets/s04_private_fn_from_outside.rs](snippets/s04_private_fn_from_outside.rs)

```text
error[E0603]: function `split_price` is private
  --> course/01-basics/12-testing/snippets/s04_private_fn_from_outside.rs:17:29
   |
17 |     println!("{:?}", money::split_price("12.50"));
   |                             ^^^^^^^^^^^ private function
```

**Quiz:** Your library has a public helper marked `#[cfg(test)]`, so that it stays out of release builds:

```rust
// src/lib.rs
#[cfg(test)]
pub fn sample_prices() -> Vec<&'static str> {
    vec!["12.50", "3"]
}
```

Can `tests/prices.rs` call `mylib::sample_prices()`?

- **A.** Yes, because it is `pub` and `cargo test` turns on `cfg(test)`
- **B.** No: it is a compile error, because the library is built without `cfg(test)` for integration tests
- **C.** Yes, but only with `cargo test --tests`

<details>
<summary>Answer</summary>

**B.** No: it is a compile error, because the library is built without `cfg(test)` for integration tests

`cfg(test)` is set only for the crate being compiled as a test binary. For `tests/prices.rs` that is the test file, not your library, which is compiled as a normal dependency. The function doesn't exist there, so you get `error[E0425]: cannot find function `sample_prices``, with the note "found an item that was configured out". Put such helpers in `tests/common/mod.rs` instead.

▶ Must fail with E0425: [snippets/quiz_s04_cfg_test_pub_fn.rs](snippets/quiz_s04_cfg_test_pub_fn.rs) (a module `mylib` stands in for the library, and `main` for the test file)

</details>

<a id="running"></a>

## Running tests: selecting and controlling them

`cargo test` builds and runs three kinds of test targets, in this order: the unit tests of the library (and of each binary), each integration test file, then the doctests of the library. A trimmed real run of this crate:

```text
$ cargo test -p basics-12-testing --features solutions
     Running unittests src/lib.rs (target/debug/deps/basics_12_testing-c5df11221dcff8b3)

running 24 tests
test demo::asserts::tests::mirror_flips_x_only ... ok
...
test demo::panics::tests::big_sum_does_not_overflow_u64 ... ignored, slow: adds up ten million numbers
test demo::panics::tests::expected_is_a_substring - should panic ... ok
...
test result: ok. 23 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/demo_money.rs (target/debug/deps/demo_money-e606fcbbb1b1a26b)
...
     Running tests/exercises.rs (target/debug/deps/exercises-47dcf8dc35add36b)
...
   Doc-tests basics_12_testing

running 8 tests
test course/01-basics/12-testing/src/demo/docs.rs - demo::docs (line 10) ... ignored
test course/01-basics/12-testing/src/demo/docs.rs - demo::docs::Celsius::new (line 50) - should panic ... ok
...
test result: ok. 7 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
...
```

The tests inside one binary run in parallel, so the order of the `test ... ok` lines changes from run to run. If one target fails, cargo stops before the next one; `--no-fail-fast` runs them all anyway.

### Two sets of arguments

Arguments before `--` go to cargo and pick *what to build and run*. Arguments after `--` go to the test binary (libtest) and control *how it runs*:

```sh
cargo test -p basics-12-testing --lib                 # only the library's unit tests
cargo test -p basics-12-testing --test demo_money     # only tests/demo_money.rs
cargo test -p basics-12-testing --tests               # unit and integration tests, no doctests
cargo test -p basics-12-testing --doc                 # only the doctests
cargo test -p basics-12-testing --example s01_assert_macros   # build one example as a test and run its #[test] fns

cargo test -p basics-12-testing -- --list             # list test names, run nothing
cargo test -p basics-12-testing -- --ignored          # only #[ignore] tests
cargo test -p basics-12-testing -- --include-ignored  # all tests
cargo test -p basics-12-testing -- --nocapture        # show println! output as it happens
cargo test -p basics-12-testing -- --show-output      # show stdout of passing tests at the end
cargo test -p basics-12-testing -- --test-threads=1   # run tests one at a time
```

### Filtering by name

A bare word is a filter: only tests whose full name *contains* it run. The full name includes the module path, so you can select a whole module:

```text
$ cargo test -p basics-12-testing --features solutions price
     Running unittests src/lib.rs (target/debug/deps/basics_12_testing-c5df11221dcff8b3)

running 2 tests
test demo::money::tests::split_price_is_private_but_testable ... ok
test demo::money::tests::parse_price_table ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 22 filtered out; finished in 0.00s

     Running tests/demo_money.rs (target/debug/deps/demo_money-e606fcbbb1b1a26b)

running 1 test
test parses_typical_prices ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.01s

     Running tests/exercises.rs (target/debug/deps/exercises-47dcf8dc35add36b)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 15 filtered out; finished in 0.00s
```

The filter is matched against each binary's test names, so every binary still runs and reports `filtered out`. `--exact` turns the substring match into a whole-name match. Doctests are named after their file, item and line (`src/demo/docs.rs - demo::docs::parse_celsius (line 100)`), so a filter like `parse_celsius` selects doctests too. One thing we saw on the pinned toolchain: with the filter written before `--` (`cargo test celsius`) the doctests were not run at all, while `cargo test -- celsius` and `cargo test --doc celsius` ran the three matching doctests. Use one of the latter two when you want doctests filtered.

### Output capture and threads

libtest captures what a test prints and shows it only if the test fails, so a passing suite stays quiet. The `prints_progress` test in [src/demo/asserts.rs](src/demo/asserts.rs) calls `println!`; here it is with `--nocapture`:

```text
$ cargo test -p basics-12-testing --features solutions --lib -- --nocapture prints_progress
running 1 test
checking add with negative numbers
test demo::asserts::tests::prints_progress ... ok
```

Tests run on several threads at once (by default, one per CPU). That's fast, but tests that share something outside the process (a file path, an environment variable, the current directory, a port) can interfere with each other. Prefer making them independent (a unique temp file name per test); use `--test-threads=1` as the blunt fix.

**Quiz:** Which tests does this run?

```sh
cargo test -p basics-12-testing --features solutions --lib -- --exact parse_price_table
```

- **A.** `demo::money::tests::parse_price_table`
- **B.** Nothing: 0 tests run
- **C.** `parse_price_table` and the three `demo::money::tests::cases::*` tests

<details>
<summary>Answer</summary>

**B.** Nothing: 0 tests run

`--exact` compares against the *full* name, which is `demo::money::tests::parse_price_table`. The real output is `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 24 filtered out`. Note that it still says `ok`: a filter that matches nothing is not a failure, so check the count when a test seems to pass suspiciously fast. With the full path, `--exact` runs exactly that one test.

▶ Checked by running the command above; use `-- --list` to see the full names.

</details>

<a id="docs"></a>

## Documentation comments and cargo doc

Rust has two kinds of documentation comment, written in Markdown:

- `///` documents the item that *follows* it: a function, struct, field, variant, trait, method or module declaration.
- `//!` documents the item that *contains* it. You'll see it at the top of `src/lib.rs` (the crate's front page) and at the top of a module file.

Both are sugar for an attribute: `/// Adds two numbers.` is `#[doc = " Adds two numbers."]`. Ordinary `//` comments are not documentation.

```rust
// src/demo/docs.rs (start of the file)
//! Sections 6 and 7: doc comments, intra-doc links and doctests.
//!
//! The main type is [`Celsius`]; [`parse_celsius`] reads one from text and
//! [`read_celsius`] from a file. Prices live in a different module:
//! [`crate::demo::money::parse_price`].

/// The lowest possible temperature, in degrees Celsius.
pub const ABSOLUTE_ZERO: f64 = -273.15;

/// A temperature in degrees Celsius.
///
/// Make one with [`Celsius::new`] or [`parse_celsius`], and convert it with
/// [`to_fahrenheit`](Celsius::to_fahrenheit). The field is private, so every
/// value has passed the check in `new`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Celsius(f64);

impl Celsius {
    /// Creates a temperature.
    ///
    /// # Panics
    ///
    /// Panics if `degrees` is below [`ABSOLUTE_ZERO`].
    pub fn new(degrees: f64) -> Celsius {
        assert!(degrees >= ABSOLUTE_ZERO, "{degrees} is below absolute zero");
        Celsius(degrees)
    }
}
```

▶ Built by `cargo doc -p basics-12-testing --no-deps` without warnings, so every link resolves ([src/demo/docs.rs](src/demo/docs.rs); this excerpt leaves out the `use` lines, the rest of the module doc and the doctests, which section 7 shows)

### What to write

The first paragraph is the summary: rustdoc shows it in module listings and search results, so make it one short sentence. After that, the standard library and most crates use these headings, and readers look for them:

| Heading | When |
|---|---|
| `# Examples` | almost always; these become doctests |
| `# Panics` | the function can panic, and when |
| `# Errors` | it returns `Result`, and which errors mean what |
| `# Safety` | it is an `unsafe fn`: what the caller must guarantee |

### Intra-doc links

Square brackets around a path make a link that rustdoc resolves like a `use` path, from the scope of the documented item: `` [`Celsius`] ``, `` [`Celsius::new`] ``, `` [`crate::demo::money::parse_price`] ``, or std items such as `` [`Vec::push`] ``. `` [text](Celsius::to_fahrenheit) `` gives the link your own text. Because rustdoc resolves them, a renamed item breaks the build's docs loudly instead of leaving a dead link. This is real output for a link to a method that doesn't exist:

```text
warning: unresolved link to `Celsius::to_kelvin`
 --> src/lib.rs:3:21
  |
3 | /// Converts with [`Celsius::to_kelvin`].
  |                     ^^^^^^^^^^^^^^^^^^ the struct `Celsius` has no field or associated item named `to_kelvin`
  |
  = note: `#[warn(rustdoc::broken_intra_doc_links)]` on by default
```

### cargo doc

```sh
cargo doc --open                         # build docs for your crate and its dependencies, open in a browser
cargo doc -p basics-12-testing --no-deps # only this package
cargo doc --document-private-items       # include private items (handy for your own team)
```

The output goes to `target/doc/<crate_name>/index.html`. Only public items are documented by default.

To make sure every public item has docs, turn on the `missing_docs` lint at the top of `lib.rs`:

```rust
#![warn(missing_docs)]
//! A tiny library crate.

/// Documented: no warning.
pub fn documented() {}

pub fn undocumented() {}
```

▶ Compiles with a warning, `missing documentation for a function`: [snippets/s06_missing_docs_warns.rs](snippets/s06_missing_docs_warns.rs)

**Quiz:** What happens when you compile this?

```rust
fn main() {
    greet();
}

//! Says hello.
fn greet() {
    println!("hello");
}
```

- **A.** It compiles; the comment documents `greet`
- **B.** It compiles; the comment documents the crate
- **C.** Compile error

<details>
<summary>Answer</summary>

**C.** Compile error

`//!` is an inner doc comment: it documents the enclosing item, so it may only appear before any item in its file or block. After `fn main` it is error E0753, "expected outer doc comment", and rustc suggests changing it to `///`, which would document `greet`.

▶ Must fail with E0753: [snippets/quiz_s06_inner_doc_after_item.rs](snippets/quiz_s06_inner_doc_after_item.rs)

</details>

<a id="doctests"></a>

## Doctests

A fenced code block in a doc comment is a test. `cargo test` (and `cargo test --doc`) extracts each block from the docs of your *library* crate, compiles it as a small separate crate that depends on your library, and runs it. A doctest passes if it compiles and runs without panicking. That keeps examples honest: when the API changes, a stale example fails the build.

```rust
// src/demo/docs.rs
impl Celsius {
    /// Converts to degrees Fahrenheit.
    ///
    /// # Examples
    ///
    /// ```
    /// use basics_12_testing::demo::docs::Celsius;
    ///
    /// let boiling = Celsius::new(100.0);
    /// assert_eq!(boiling.to_fahrenheit(), 212.0);
    /// ```
    pub fn to_fahrenheit(self) -> f64 {
        self.0 * 9.0 / 5.0 + 32.0
    }
}
```

▶ Tested by `cargo test -p basics-12-testing --doc` ([src/demo/docs.rs](src/demo/docs.rs))

How a block becomes a program:

- A fence with no language, or `rust`, is a Rust doctest. Any other language (`text`, `toml`, `sh`) is left alone.
- If the code has no `fn main`, rustdoc wraps it in one.
- The doctest is outside your crate, so it uses your library by its crate name and sees only public items. Write the `use` line, as a user would.
- Doctests run for library crates only. Doc comments in `src/main.rs` or in examples are not tested.
- Private items' doc comments are tested too, but their examples can't call the private item, so they're rarely useful.
- On the 2024 edition rustdoc compiles the doctests of a crate together into one binary where it can ("merged doctests"), which is much faster than one binary per block. A block that has to stand alone, such as a `compile_fail` one, is compiled on its own; that's why `cargo test --doc` prints two `running N tests` groups for this crate (8 merged doctests, then the `compile_fail` one).

### Hidden lines and ? in doctests

A line that starts with `# ` (hash, space) is compiled but hidden from the rendered docs. Use it for setup that would distract the reader, such as `use` lines or a `main` that returns `Result` so the example can use `?`:

```rust
/// ```
/// # use basics_12_testing::demo::docs::parse_celsius;
/// # fn main() -> Result<(), std::num::ParseFloatError> {
/// let t = parse_celsius("21.5C")?;
/// assert_eq!(t.to_string(), "21.5°C");
/// # Ok(())
/// # }
/// ```
```

▶ Tested by `cargo test -p basics-12-testing --doc parse_celsius` (the first example of `parse_celsius` in [src/demo/docs.rs](src/demo/docs.rs))

The reader sees two lines. There's a shorter form: if the block ends with `Ok::<(), E>(())`, rustdoc writes the `fn main() -> Result<(), E>` for you. The turbofish is needed because nothing else tells the compiler the error type:

```rust
/// ```
/// use basics_12_testing::demo::docs::parse_celsius;
///
/// let t = parse_celsius("-4 C")?;
/// assert_eq!(t.degrees(), -4.0);
/// assert!(parse_celsius("warm").is_err());
/// Ok::<(), std::num::ParseFloatError>(())
/// ```
```

▶ Tested by `cargo test -p basics-12-testing --doc parse_celsius` (the second example of `parse_celsius` in [src/demo/docs.rs](src/demo/docs.rs))

### Attributes on the fence

| Fence | Compiled | Run | Passes when |
|---|---|---|---|
| ` ``` ` | yes | yes | it runs without panicking |
| ` ```should_panic ` | yes | yes | it panics |
| ` ```no_run ` | yes | no | it compiles |
| ` ```compile_fail ` | yes | no | it fails to compile |
| ` ```ignore ` | no | no | never checked (shown as `ignored`) |
| ` ```text ` | no | no | not Rust; not a test at all |

All five Rust forms are in [src/demo/docs.rs](src/demo/docs.rs):

```rust
/// ```should_panic
/// use basics_12_testing::demo::docs::Celsius;
///
/// let _ = Celsius::new(-300.0); // below absolute zero: panics
/// ```
```

```rust
/// ```no_run
/// use basics_12_testing::demo::docs::read_celsius;
///
/// // Compiled but never run: the file does not exist where tests run.
/// let t = read_celsius("/etc/thermostat/setpoint.txt")?;
/// println!("set to {t}");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
```

```rust
/// ```compile_fail
/// use basics_12_testing::demo::docs::Celsius;
///
/// let t = Celsius(-500.0); // error[E0603]: the constructor is private
/// ```
```

```rust
//! ```ignore
//! // `thermostat` is not a real crate, so this would not compile.
//! let t = thermostat::current()?;
//! ```
```

▶ Tested by `cargo test -p basics-12-testing --doc` ([src/demo/docs.rs](src/demo/docs.rs)): `Celsius::new (line 50) - should panic ... ok`, `read_celsius (line 131) - compile ... ok`, `Celsius (line 35) - compile fail ... ok`, and `demo::docs (line 10) ... ignored`

When to use which:

- `no_run` for examples that touch the outside world: files, the network, sleeping, reading stdin. You still get the compile check, which catches most rot.
- `should_panic` to document a `# Panics` section with a real example.
- `compile_fail` to document what the type system forbids, like the private constructor above. It's the doctest version of this course's `snippets/`. Keep these blocks tiny: a `compile_fail` test passes if the code fails for *any* reason, a typo included. You can write the expected code as `compile_fail,E0603`, but on the pinned stable toolchain the code is not checked: a block marked `compile_fail,E0308` that actually fails with E0603 still passed when we tried it.
- `ignore` only for code that can't compile, like a sketch with made-up crates. It is never checked, so prefer `no_run` or `text`.

**Quiz:** A block marked ` ```ignore ` contains a typo that would not compile. What does `cargo test --doc` report for it?

- **A.** A compile error, and the run fails
- **B.** `ignored`, and the run passes
- **C.** Nothing: ignored blocks are not listed

<details>
<summary>Answer</summary>

**B.** `ignored`, and the run passes

An `ignore` block is never compiled, so rustdoc can't notice the typo. It is still listed, as `test course/01-basics/12-testing/src/demo/docs.rs - demo::docs (line 10) ... ignored`. That's exactly why `ignore` examples rot: nothing checks them. Even `cargo test --doc -- --include-ignored` doesn't check it: on the pinned toolchain that run reported the block as `ok` without compiling it.

▶ Tested by `cargo test -p basics-12-testing --doc`: the `ignore` block at the top of [src/demo/docs.rs](src/demo/docs.rs) uses a crate that doesn't exist.

</details>

<a id="organize"></a>

## Organizing tests: names and tables

### Names

A test's full path is its name in every report, so make it read as a statement of behaviour: `split_price_is_private_but_testable`, `zero_whole_panics_with_message`, `greeting_follows_the_hour`. When a test fails, the name should tell you what broke before you open the file. Avoid `test1` and `it_works`.

Nested modules group related tests and make filters useful: tests in `mod tests { mod cases { ... } }` are named `demo::money::tests::cases::...`, and `cargo test money::tests::cases` runs that group.

Each test should check one behaviour. A test that checks five unrelated things stops at the first failure and hides the other four.

### Table-driven tests

When the same check runs over many inputs, write the inputs as data and loop:

```rust
// inside mod tests in src/demo/money.rs
#[test]
fn parse_price_table() {
    let cases = [
        ("12.50", Some(1250)),
        ("3", Some(300)),
        ("0.5", Some(50)),
        ("0.05", Some(5)),
        ("1.234", None),
        ("", None),
        ("-1", None),
        ("+3", None),
        ("1.2.3", None),
        ("184467440737095517", None), // * 100 overflows u64
    ];
    for (input, expected) in cases {
        assert_eq!(parse_price(input), expected, "parse_price({input:?})");
    }
}
```

▶ Tested by `cargo test -p basics-12-testing parse_price_table` ([src/demo/money.rs](src/demo/money.rs))

Adding a case is one line, and the table reads like a specification. The message matters here: all cases share one line number, so `"parse_price({input:?})"` is what tells you *which* case failed.

### One test per case, with a macro

The table's weakness is that it stops at the first failing case. When you want each case reported separately, a small `macro_rules!` macro can generate one `#[test]` function per row:

```rust
// inside mod tests in src/demo/money.rs
mod cases {
    use super::*;

    macro_rules! price_tests {
        ($($name:ident: $input:expr => $expected:expr,)*) => {
            $(
                #[test]
                fn $name() {
                    assert_eq!(parse_price($input), $expected);
                }
            )*
        };
    }

    price_tests! {
        whole_number: "3" => Some(300),
        two_decimals: "12.50" => Some(1250),
        three_decimals_rejected: "1.234" => None,
    }
}
```

▶ Tested by `cargo test -p basics-12-testing money::tests::cases` ([src/demo/money.rs](src/demo/money.rs)): runs `whole_number`, `two_decimals` and `three_decimals_rejected`

Each row needs a name, which is extra work but gives better reports. How the macro works is covered in [Macros](../../02-advanced/08-macros/README.md). Crates such as `rstest` and `test-case` offer the same with attributes; plain loops and this macro need no dependency.

**Quiz:** What does this print before it panics?

```rust
fn main() {
    let cases = [("a", 1), ("b", 2), ("c", 3), ("d", 4)];
    for (name, n) in cases {
        println!("checking {name}");
        assert_eq!(n % 2, 1, "case {name:?}");
    }
}
```

- **A.** `checking a` to `checking d`, then a report of the two failing cases
- **B.** `checking a`, `checking b`, then a panic for case `"b"`
- **C.** Only `checking a`

<details>
<summary>Answer</summary>

**B.** `checking a`, `checking b`, then a panic for case `"b"`

`assert_eq!` panics on the first failure and the loop never resumes, so `"d"`, which would also fail, is never checked. The panic message is `assertion `left == right` failed: case "b"` with `left: 0` and `right: 1`. If you need every failing case at once, use the macro form, or collect failures into a `Vec` and assert it is empty at the end.

▶ Run: `cargo run -p basics-12-testing --example quiz_s08_table_stops_early` (panics on purpose)

</details>

<a id="fakes"></a>

## Fakes through traits, and comparing floats

### Fakes

Code that reads the clock, the network, the file system or a random number generator is hard to test, because the answer changes from run to run. The usual Rust answer is to put the dependency behind a trait, take the trait as a parameter, and pass a fake in tests:

```rust
// src/demo/fakes.rs
use std::time::{SystemTime, UNIX_EPOCH};

/// Something that knows the time of day.
pub trait Clock {
    /// Hours since midnight, 0 to 23.
    fn hour(&self) -> u32;
}

/// The real clock, in UTC.
pub struct SystemClock;

impl Clock for SystemClock {
    fn hour(&self) -> u32 {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        ((secs / 3600) % 24) as u32
    }
}

/// A greeting for the current time of day.
pub fn greeting(clock: &impl Clock) -> &'static str {
    match clock.hour() {
        5..=11 => "Good morning",
        12..=17 => "Good afternoon",
        _ => "Good evening",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fake clock: always the hour we give it.
    struct FixedClock(u32);

    impl Clock for FixedClock {
        fn hour(&self) -> u32 {
            self.0
        }
    }

    #[test]
    fn greeting_follows_the_hour() {
        assert_eq!(greeting(&FixedClock(5)), "Good morning");
        assert_eq!(greeting(&FixedClock(11)), "Good morning");
        assert_eq!(greeting(&FixedClock(12)), "Good afternoon");
        assert_eq!(greeting(&FixedClock(18)), "Good evening");
        assert_eq!(greeting(&FixedClock(0)), "Good evening");
    }
}
```

▶ Tested by `cargo test -p basics-12-testing demo::fakes` ([src/demo/fakes.rs](src/demo/fakes.rs), which also has a sanity test for `SystemClock`)

The fake lives in `mod tests`, so it never ships. The boundaries (hours 5, 11, 12, 18) are exactly the cases you could not test reliably against the real clock. Because `greeting` is generic over `impl Clock`, the fake costs nothing at run time; see [Traits and generics](../../02-advanced/02-traits-generics/README.md) for the mechanics and [Strategy](../../03-patterns/05-strategy/README.md) for the same idea as a design pattern. A fake that needs to change state through `&self` (a clock you can advance, a mailer that records what it sent) uses `Cell` or `RefCell`, which [Smart pointers](../../02-advanced/05-smart-pointers/README.md) covers; exercise 5 builds one.

Keep fakes simple. A fake that reimplements half the real thing needs tests of its own.

### Comparing floats

Floating point arithmetic rounds, so values you expect to be equal often differ in the last bits. `0.1 + 0.2` is not `0.3`:

```rust
fn main() {
    let sum: f64 = 0.1 + 0.2;
    println!("{sum}");                          // 0.30000000000000004
    println!("{}", sum == 0.3);                 // false
    println!("{}", (sum - 0.3).abs() < 1e-9);   // true
    println!("{}", f64::EPSILON);               // 0.0000000000000002220446049250313

    let a: f64 = 1e20;
    let b = a + 1e5;
    println!("{}", b - a);                      // 98304
    println!("{}", (a - b).abs() < 1e-9);       // false
    println!("{}", approx_eq(a, b, 1e-9));      // true

    let nan = f64::NAN;
    println!("{} {}", nan == nan, nan.is_nan()); // false true
}
```

▶ Run: `cargo run -p basics-12-testing --example s09_float_compare` (it includes `approx_eq` from below)

So compare with a tolerance, and pick the kind deliberately:

- **Absolute**, `(a - b).abs() < tol`, works for values near a known scale, around 1 for example.
- **Relative**, `(a - b).abs() <= tol * a.abs().max(b.abs())`, works for large values. Near `1e20`, adjacent `f64` values are thousands apart (`a + 1e5` came out 98304 above `a`), so no small absolute tolerance can pass.
- `f64::EPSILON` is the gap between 1.0 and the next `f64`. It is not a universal tolerance: it's far too strict for large values and too loose for tiny ones.
- `NaN` is not equal to anything, itself included. Test for it with `is_nan()`.

A helper that combines the absolute and relative checks:

```rust
// src/demo/float.rs
pub fn approx_eq(a: f64, b: f64, tol: f64) -> bool {
    if a == b {
        return true; // equal values, including the same infinity
    }
    if !a.is_finite() || !b.is_finite() {
        return false; // NaN, or an infinity against anything else
    }
    let diff = (a - b).abs();
    diff <= tol || diff <= tol * a.abs().max(b.abs())
}
```

▶ Tested by `cargo test -p basics-12-testing demo::float` ([src/demo/float.rs](src/demo/float.rs): tests for `0.1 + 0.2`, large values, NaN and infinities, and a doctest)

The first version of this helper had a bug: `approx_eq(f64::INFINITY, f64::MAX, 1e-9)` returned `true`, because `inf <= tol * inf` holds. The `infinities` test caught it, which is the case for writing edge cases into the table. The `approx` and `float-cmp` crates provide well-tested versions with ULP-based comparisons too.

**Quiz:** What happens?

```rust
fn main() {
    let x = f64::NAN;
    assert_eq!(x, x);
}
```

- **A.** It passes: a value always equals itself
- **B.** It panics: `NaN == NaN` is `false`
- **C.** Compile error: `f64` doesn't implement `PartialEq`

<details>
<summary>Answer</summary>

**B.** It panics: `NaN == NaN` is `false`

IEEE 754 defines NaN as unequal to everything, itself included. That's why `f64` implements `PartialEq` but not `Eq`. The panic shows `left: NaN` and `right: NaN`, which looks absurd until you remember the rule. Use `assert!(x.is_nan())`.

▶ Run: `cargo run -p basics-12-testing --example quiz_s09_nan_assert_eq` (panics on purpose)

</details>

<a id="exercises"></a>

## Graded exercises

Each exercise is a `todo!()` stub in [`src/exercises.rs`](src/exercises.rs). The tests in [`tests/exercises.rs`](tests/exercises.rs) are written in the styles this lesson teaches (tables, `#[should_panic(expected = ...)]`, a fake clock), so read them too. Try each exercise first, then open the hint, then the solution. Check your work with:

```sh
cargo test -p basics-12-testing --test exercises    # only the exercise tests
cargo test -p basics-12-testing --doc               # the doctests, for exercise 3
```

The reference solutions are in [`src/solutions.rs`](src/solutions.rs); `cargo test -p basics-12-testing --features solutions` runs the same tests, and the solution's doctest, against them.

### 1. Roman numerals, tested with a table [Warm-up]

Write `fn to_roman(n: u32) -> Option<String>`. Return `None` for 0 and for numbers above 3999, and use the subtractive forms: 4 is `"IV"`, 1994 is `"MCMXCIV"`, 3999 is `"MMMCMXCIX"`. The test `ex1_roman_table` is one table of fifteen cases; when it fails, its message names the number.

<details>
<summary>Hint</summary>

Put the 13 values with their symbols in an array from largest to smallest, subtractive pairs included: `(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), ...`. Then, for each pair, append the symbol while the rest is at least the value.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn to_roman(n: u32) -> Option<String> {
    if n == 0 || n > 3999 {
        return None;
    }
    const TABLE: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut rest = n;
    let mut out = String::new();
    for (value, symbol) in TABLE {
        while rest >= value {
            out.push_str(symbol);
            rest -= value;
        }
    }
    Some(out)
}
```

Tested in [src/solutions.rs](src/solutions.rs). The solution is itself table-driven: the data is the conversion rule.

</details>

### 2. A function that must panic with a given message [Easy-medium]

Write `fn split_evenly(total: u32, parts: u32) -> Vec<u32>` that splits `total` into `parts` shares differing by at most one, larger shares first: `split_evenly(10, 3)` is `[4, 3, 3]`, `split_evenly(2, 4)` is `[1, 1, 0, 0]`. When `parts` is 0, panic with a message containing `parts must be greater than zero`. The test is:

```rust
#[test]
#[should_panic(expected = "parts must be greater than zero")]
fn ex2_zero_parts_panics() {
    split_evenly(10, 0);
}
```

▶ Tested by `cargo test -p basics-12-testing --test exercises ex2` ([tests/exercises.rs](tests/exercises.rs))

On the stub this test already "panics", with `not yet implemented: exercise 2`. It still fails, because that message doesn't contain the expected text, which is exactly why `expected` is worth writing. Another test, `ex2_shares_add_up`, checks every `total` below 50 against every `parts` from 1 to 7.

<details>
<summary>Hint</summary>

`assert!(parts > 0, "...")` panics with your message. Then `total / parts` is the small share, and the first `total % parts` shares get one more.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn split_evenly(total: u32, parts: u32) -> Vec<u32> {
    assert!(parts > 0, "parts must be greater than zero");
    let share = total / parts;
    let extra = total % parts;
    (0..parts)
        .map(|i| if i < extra { share + 1 } else { share })
        .collect()
}
```

Tested in [src/solutions.rs](src/solutions.rs). Without the `assert!`, `total / 0` would panic anyway, but with `attempt to divide by zero`, which fails the test: the message is part of the function's contract.

</details>

### 3. Write the docs, with a doctest [Medium]

Write `fn slugify(title: &str) -> String`: keep ASCII letters and digits (letters lowercased), turn every run of other characters into a single `-`, and never start or end with `-`. `"Hello, World!"` gives `"hello-world"`, `"  Rust 2024 -- edition "` gives `"rust-2024-edition"`, `"?!"` gives `""`.

Then document it the way section 6 describes: a summary line, and an `# Examples` section whose code block calls `slugify` inside `assert_eq!`. Run `cargo test -p basics-12-testing --doc` until your doctest passes. The graded test `ex3_slugify_has_a_doctest` reads the source of `src/exercises.rs` and checks that the doc comment directly above `pub fn slugify` has an `# Examples` heading and a fenced block with a line like `assert_eq!(slugify(..), ..)`; `ex3_slugify_cases` checks the behaviour.

<details>
<summary>Hint</summary>

Track a "dash pending" flag: set it on every non-alphanumeric character, and push the `-` only when the next letter or digit arrives and the slug is not empty. That handles runs, leading and trailing separators in one pass. In the doctest, the function is reached as `basics_12_testing::exercises::slugify`.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 3: turn a title into a URL slug.
///
/// ASCII letters and digits are kept (letters lowercased). Every run of other
/// characters becomes a single `-`, and the slug never starts or ends with `-`.
///
/// # Examples
///
/// ```
/// use basics_12_testing::exercises::slugify;
///
/// assert_eq!(slugify("Hello, World!"), "hello-world");
/// assert_eq!(slugify("  Rust 2024 -- edition "), "rust-2024-edition");
/// assert_eq!(slugify("?!"), "");
/// ```
pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    let mut pending_dash = false;
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            if pending_dash && !slug.is_empty() {
                slug.push('-');
            }
            pending_dash = false;
            slug.push(c.to_ascii_lowercase());
        } else {
            pending_dash = true;
        }
    }
    slug
}
```

Tested in [src/solutions.rs](src/solutions.rs); `cargo test -p basics-12-testing --features solutions --doc slugify` runs its doctest. Non-ASCII letters count as separators, so `"Crème brûlée"` becomes `"cr-me-br-l-e"` (a test case pins that down). A real slugger would transliterate first, which is a good reason to document the behaviour.

</details>

### 4. Parse "1h30m" into a Duration [Medium-hard]

Write `fn parse_duration(s: &str) -> Result<Duration, DurationError>` for inputs like `"1h30m"` (5400 seconds), `"45s"`, `"90m"` or `"2h0m5s"`: one or more groups of digits followed by a unit `h`, `m` or `s`, units in that order and each at most once, no spaces. The error enum is given:

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum DurationError {
    Empty,
    UnknownUnit(char),
    MissingNumber,
    MissingUnit,
    OutOfOrder,
    Overflow,
}
```

▶ Defined (with a doc comment per variant) in [src/exercises.rs](src/exercises.rs)

For each non-digit character, check in this order: not `h`, `m` or `s` is `UnknownUnit(c)`; no digits before it is `MissingNumber` (`"h"`, `"1hm"`); a unit out of order or repeated is `OutOfOrder` (`"30m1h"`, `"1h1h"`). Digits left over at the end are `MissingUnit` (`"90"`, `"1h30"`), the empty string is `Empty`, and a number or total that doesn't fit in a `u64` of seconds is `Overflow`. Both tests are tables of `(input, expected)` pairs; `ex4_largest_value` checks that `"5124095576030431h15s"` is exactly `u64::MAX` seconds.

<details>
<summary>Hint</summary>

Walk the characters, collecting digits into a `String`. On a unit, give it a rank (h = 1, m = 2, s = 3) and require it to be greater than the last rank. Parse the digits as `u64` (the only possible failure is overflow), then combine with `checked_mul` and `checked_add`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn parse_duration(s: &str) -> Result<Duration, DurationError> {
    if s.is_empty() {
        return Err(DurationError::Empty);
    }
    let mut total: u64 = 0;
    let mut digits = String::new();
    let mut last_rank = 0; // 0 = nothing yet, then h = 1, m = 2, s = 3
    for c in s.chars() {
        if c.is_ascii_digit() {
            digits.push(c);
            continue;
        }
        let (rank, unit_secs) = match c {
            'h' => (1, 3600),
            'm' => (2, 60),
            's' => (3, 1),
            other => return Err(DurationError::UnknownUnit(other)),
        };
        if digits.is_empty() {
            return Err(DurationError::MissingNumber);
        }
        if rank <= last_rank {
            return Err(DurationError::OutOfOrder);
        }
        last_rank = rank;
        let n: u64 = digits.parse().map_err(|_| DurationError::Overflow)?;
        digits.clear();
        total = n
            .checked_mul(unit_secs)
            .and_then(|secs| total.checked_add(secs))
            .ok_or(DurationError::Overflow)?;
    }
    if !digits.is_empty() {
        return Err(DurationError::MissingUnit);
    }
    Ok(Duration::from_secs(total))
}
```

Tested in [src/solutions.rs](src/solutions.rs). `rank <= last_rank` rejects both wrong order and repeats with one comparison. The error table in [tests/exercises.rs](tests/exercises.rs) has one row per rule, so when you break a rule, the failing row's message tells you which.

</details>

### 5. A fake clock for a session timeout [Harder]

A `Session` expires after `timeout` idle seconds. Testing that against the real clock would mean sleeping. Instead, implement both halves:

- `FakeClock`: `new(start)`, `advance(&self, secs)` and `Clock::now`. `advance` takes `&self` so a test can keep the clock while the session holds `&clock`; the field is a `Cell<u64>`.
- `Session<C: Clock>`: `new(clock, timeout)` records `clock.now()` as the last activity; `is_expired()` is true once `now - last_active >= timeout`; `remaining()` is the seconds left (0 once expired); `touch()` restarts the idle time and returns `true`, unless the session has already expired, in which case it changes nothing and returns `false`.

The `Clock` trait and `impl<C: Clock + ?Sized> Clock for &C` are given. A test reads like this:

```rust
#[test]
fn ex5_touch_extends() {
    let clock = FakeClock::new(0);
    let mut session = Session::new(&clock, 30);
    clock.advance(20);
    assert!(session.touch());
    clock.advance(20);
    assert!(
        !session.is_expired(),
        "touch at 20 should keep it alive until 50"
    );
    assert_eq!(session.remaining(), 10);
    clock.advance(10);
    assert!(session.is_expired());
}
```

▶ Tested by `cargo test -p basics-12-testing --test exercises ex5` ([tests/exercises.rs](tests/exercises.rs))

<details>
<summary>Hint</summary>

`Cell::get` and `Cell::set` read and write a `Copy` value through `&self`. In `Session`, compute the idle time once in a private helper with `saturating_sub`, so a clock that goes backwards can't underflow, then build `is_expired`, `remaining` and `touch` on it.

</details>

<details>
<summary>Show solution</summary>

```rust
pub struct FakeClock {
    now: Cell<u64>,
}

impl FakeClock {
    pub fn new(start: u64) -> FakeClock {
        FakeClock {
            now: Cell::new(start),
        }
    }

    pub fn advance(&self, secs: u64) {
        self.now.set(self.now.get() + secs);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> u64 {
        self.now.get()
    }
}

pub struct Session<C: Clock> {
    clock: C,
    timeout: u64,
    last_active: u64,
}

impl<C: Clock> Session<C> {
    pub fn new(clock: C, timeout: u64) -> Session<C> {
        let last_active = clock.now();
        Session {
            clock,
            timeout,
            last_active,
        }
    }

    fn idle(&self) -> u64 {
        self.clock.now().saturating_sub(self.last_active)
    }

    pub fn is_expired(&self) -> bool {
        self.idle() >= self.timeout
    }

    pub fn remaining(&self) -> u64 {
        self.timeout.saturating_sub(self.idle())
    }

    pub fn touch(&mut self) -> bool {
        if self.is_expired() {
            return false;
        }
        self.last_active = self.clock.now();
        true
    }
}
```

Tested in [src/solutions.rs](src/solutions.rs) (shown here without its doc comments). The session never reads the system time, so in production you'd pass a real clock (one that reads `SystemTime`, like `SystemClock` in section 9), and in tests the five scenarios run in microseconds. This is the same design as the `greeting` fake, with a fake that has state.

</details>

<a id="recap"></a>

## Cheat sheet

| You want | Write |
|---|---|
| a test | `#[test] fn name() { ... }`, in `#[cfg(test)] mod tests { use super::*; }` |
| check a condition | `assert!(cond, "msg {x}")` |
| check equality, see both values | `assert_eq!(a, b, "msg")`, `assert_ne!(a, b)` (needs `PartialEq + Debug`) |
| check a pattern | `assert!(matches!(value, Some(1..=9)))` |
| expect a panic | `#[should_panic(expected = "part of the message")]` |
| use `?` in a test | `fn name() -> Result<(), Box<dyn Error>>` |
| skip a slow test | `#[ignore = "why"]`; run with `-- --ignored` or `-- --include-ignored` |
| test the public API from outside | a file in `tests/`; shared helpers in `tests/common/mod.rs` |
| a test-only helper | inside `mod tests`, or behind `#[cfg(test)]` |
| document an item / the enclosing module | `///` / `//!` |
| link to an item in docs | `` [`Type::method`] ``, `` [text](path::Item) `` |
| an example that is tested | a fenced block in the doc comment (library crates only) |
| hide setup in an example | lines starting with `# ` |
| `?` in an example | end with `Ok::<(), E>(())` |
| example that must panic / only compile / must not compile | ` ```should_panic ` / ` ```no_run ` / ` ```compile_fail ` |
| compare floats | a tolerance: absolute near 1, relative for large values; `is_nan()` for NaN |
| replace the clock, network, randomness | a trait parameter, a fake in `mod tests` |

| Command | Does |
|---|---|
| `cargo test` | unit tests, integration tests, then doctests |
| `cargo test name` | only tests whose full name contains `name` (use `-- name` or `--doc name` to also filter doctests) |
| `cargo test -- --exact path::to::test` | exactly one test |
| `cargo test --lib` / `--test file` / `--doc` / `--tests` | one kind of target |
| `cargo test -- --nocapture` / `--show-output` | see `println!` output |
| `cargo test -- --test-threads=1` | run tests one at a time |
| `cargo test -- --list` | list names, run nothing |
| `cargo test --no-fail-fast` | keep going after a failing target |
| `cargo doc --open` / `--no-deps` / `--document-private-items` | build the docs |

## Further reading

- [The Book, chapter 11: Writing automated tests](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [The Book, section 14.2: documentation comments](https://doc.rust-lang.org/book/ch14-02-publishing-to-crates-io.html#making-useful-documentation-comments)
- [The rustdoc book: documentation tests](https://doc.rust-lang.org/rustdoc/write-documentation/documentation-tests.html) and [linking to items by name](https://doc.rust-lang.org/rustdoc/write-documentation/linking-to-items-by-name.html)
- [The Cargo book: `cargo test`](https://doc.rust-lang.org/cargo/commands/cargo-test.html) and [integration test targets](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#integration-tests)
- [The rustc book: tests and libtest options](https://doc.rust-lang.org/rustc/tests/index.html)
- [The Reference: testing attributes](https://doc.rust-lang.org/reference/attributes/testing.html)
- [`f64` in std](https://doc.rust-lang.org/std/primitive.f64.html), and [approx](https://docs.rs/approx) for float assertions

---

[Back to the Rust Basics overview](../README.md)

You've finished the Rust Basics deep dives. [Next: Advanced Rust](../../02-advanced/README.md)
