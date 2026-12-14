# Primer: Error handling patterns

*This primer gives you the picture behind error design in Rust (who reads an error, how it travels, and what it costs) and the std APIs the exercises use without explaining. The lesson follows.*

## The big picture

The basics lesson taught the mechanics: `Result`, `?`, a custom enum with `Display` and `From`, and `Box<dyn Error>` in `main`. Those mechanics answer "how do I return a failure?". This lesson asks the design questions that come next, and they all reduce to one: **who will read this error, and what will they do with it?**

- A function deep in a library is read by other code. That code needs something it can `match` on, with typed data it can act on.
- The top of a program is read by a person or a machine outside Rust: a terminal, a log, a shell script checking the exit status, an HTTP client reading a status code. Nobody matches there; what matters is a complete, honest message and a correct code.

Everything in between is plumbing: wrapping a low-level error in a higher-level one without losing the cause, deciding which types to expose so you can change them later, and choosing between stopping at the first error and collecting all of them. Rust gives you no exception system to hide this plumbing, so you design it in types.

## Mental model

Picture an error as a value travelling up the call stack, picking up layers as it goes. Each layer answers "what was I doing?" and points at the layer below it through `Error::source`.

```text
 main / boundary      prints the chain, picks an exit code or HTTP status
      ^
 app layer            "starting server"            Display: this layer only
      |  source()
 config layer         "loading `app.toml`"         Display: this layer only
      |  source()
 std                  io::Error NotFound           the root cause
```

The arrow up is `?` plus `From` (or `map_err`). The arrow down is `source()`. A reporter at the boundary walks down the arrows and prints each layer once. That is why the convention "`Display` shows one layer" matters: if a layer also printed its cause, the reporter would print it twice.

The second picture is about shape. A public error type is a contract. An enum shows callers everything: every variant, every field type. An opaque struct shows only what you choose:

```text
pub enum Error { Io(io::Error), Parse(ParseError) }      everything is API

pub struct Error { inner: Box<Inner> }                   only these are API:
pub enum ErrorKind { ... }  (#[non_exhaustive])          kind(), accessors,
                                                         Display, source()
```

## Why Rust does it this way

Java, C#, Python and JavaScript use exceptions: any call may throw, the error skips frames invisibly, and the type of what can be thrown is mostly undocumented (Java's checked exceptions are the exception, and much code wraps them in unchecked ones). Go returns errors as values, like Rust, but as a single `error` interface, so callers inspect them at run time with `errors.Is` and `errors.As`. C returns an integer and leaves the details in `errno`.

Rust keeps errors as ordinary values with ordinary types. The signature tells you a function can fail and with what. `?` makes propagation one character, so the cost of honesty is low, and because the error is a value you can collect, store, send across threads or map to a status code with normal code. The price is that you, not the runtime, design the error types, and a type you publish is a promise you must keep. The lesson's sections on `#[non_exhaustive]` and opaque types are about keeping that promise cheaply.

## Before the exercises

**Coercion to `&dyn Error` happens only at coercion sites.** Several `source()` methods return a field as `Option<&(dyn Error + 'static)>`. A `&ParseIntError` turns into a `&dyn Error` by an unsizing coercion, but the compiler applies coercions only where it already knows the target type: a `let` with a type, a function argument, a return value, a struct field. Inside a closure passed to `Option::map` nothing says which type you want, so you write the cast with `as`. Building the `Some` yourself also works, because `Some(e)` is a call with a known expected type:

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
struct BadValue {
    source: Option<ParseIntError>,
}

impl fmt::Display for BadValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("bad value")
    }
}

impl Error for BadValue {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        // Each `Some(e)` is a call with a known expected type, so `e` coerces.
        match &self.source {
            Some(e) => Some(e),
            None => None,
        }
    }
}

// The same thing with a combinator: inside the closure nothing says which
// type is wanted, so the cast to the trait object type is written out.
fn source_of(e: &BadValue) -> Option<&(dyn Error + 'static)> {
    e.source.as_ref().map(|s| s as &(dyn Error + 'static))
}

fn main() {
    let e = BadValue { source: "12a".parse::<u32>().err() };
    println!("{}", e.source().unwrap()); // invalid digit found in string
    println!("{}", source_of(&e).is_some()); // true
}
```

▶ Run: `cargo run -p patterns-11-errors --example p01_coercion_sites`

An `Option<&ParseIntError>` never coerces to `Option<&dyn Error>` as a whole:

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
struct BadValue {
    source: Option<ParseIntError>,
}

impl fmt::Display for BadValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("bad value")
    }
}

impl Error for BadValue {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        // `as_ref` gives `Option<&ParseIntError>`, and an `Option` does not coerce.
        self.source.as_ref()
    }
}

fn main() {
    let e = BadValue { source: None };
    println!("{}", e.source().is_none());
}
```

▶ Must fail with E0308: [snippets/p02_option_does_not_coerce.rs](snippets/p02_option_does_not_coerce.rs)

**`as_ref` and `as_deref` on `Option`.** `Option::as_ref` turns `&Option<T>` into `Option<&T>`, so you can look inside without moving the value out of `self`. `Option::as_deref` goes one step further and follows `Deref`: `Option<String>` gives `Option<&str>`, and `Option<Box<dyn Error + Send + Sync>>` gives `Option<&(dyn Error + Send + Sync)>`. Exercise 2's `key()` accessor is `self.inner.key.as_deref()`, and the test helper `Layer` uses `as_deref` before its cast.

**How big is an error?** Exercise 2 has a test that checks `ConfigError` is exactly one pointer wide. `std::mem::size_of::<T>()` gives the size of a type; `size_of_val(&value)` asks the same about a value you already have. Moving the fields into a `Box<Inner>` shrinks the error to one pointer, and since a `Box` is never null, `Result<(), ConfigError>` can use the null value to mean `Ok(())`, so it stays one pointer too:

```rust
use std::mem::{size_of, size_of_val};

#[allow(dead_code)]
struct Inner {
    line: usize,
    key: Option<String>,
    message: String,
}

#[allow(dead_code)]
struct Opaque {
    inner: Box<Inner>,
}

fn main() {
    println!("{}", size_of::<Inner>()); // 56 on a 64-bit target
    println!("{}", size_of::<Opaque>()); // 8: one pointer
    // A Box is never null, so Result uses the null value to mean Ok(()).
    println!("{}", size_of::<Result<(), Opaque>>()); // 8
    // size_of_val asks the same question about a value you already have.
    let e = Opaque { inner: Box::new(Inner { line: 1, key: None, message: String::new() }) };
    println!("{}", size_of_val(&e) == size_of::<usize>()); // true
}
```

▶ Run: `cargo run -p patterns-11-errors --example p03_opaque_size`

The exact numbers depend on the target; the "one pointer" result does not.

**Patterns and string helpers.** Exercises 2, 4 and 5 parse text and arguments. `let PATTERN = value else { ... };` binds the pattern's variables or runs the `else` block, which must leave the function (with `return`, `break`, `continue` or a panic). A **slice pattern** such as `["sum", path]` matches a slice of exactly two elements whose first element equals `"sum"`, binding the second. `str::split_once('=')` splits at the first `=` and returns `None` when there is none. And because Rust strings are UTF-8, `str::len` counts bytes; a rule such as "3 to 16 characters" needs `chars().count()`. `(3..=16).contains(&n)` reads better than two comparisons:

```rust
fn command(args: &[&str]) -> Result<String, String> {
    // A slice pattern: exactly two elements, the first equal to "sum".
    // `let ... else` binds `path` or runs the else block, which must diverge.
    let ["sum", path] = args else {
        return Err(format!("usage: sum <file>, got {} args", args.len()));
    };
    Ok(format!("summing {path}"))
}

fn setting(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.split_once('=')?; // splits at the first '='
    Some((key.trim(), value.trim()))
}

fn main() {
    println!("{:?}", command(&["sum", "a.txt"])); // Ok("summing a.txt")
    println!("{:?}", command(&["sum"])); // Err("usage: sum <file>, got 1 args")
    println!("{:?}", setting(" port = 80 ")); // Some(("port", "80"))
    println!("{:?}", setting("a = b = c")); // Some(("a", "b = c"))
    println!("{:?}", setting("no equals")); // None

    // len() counts bytes; chars().count() counts characters.
    let name = "zoë";
    println!("{} {}", name.len(), name.chars().count()); // 4 3
    println!("{}", (3..=16).contains(&name.chars().count())); // true
}
```

▶ Run: `cargo run -p patterns-11-errors --example p04_patterns_and_strings`

Two more details from exercise 2: `text.lines()` strips the line ending (both `\n` and `\r\n`), and `enumerate()` counts from 0, so a 1-based line number is `i + 1`. `Iterator::any` is a short way to ask "have I seen this key already?".

**Reading `io::Error`.** Exercise 5 must tell a missing file apart from other I/O failures. `io::Error::kind()` returns an `io::ErrorKind`, a `#[non_exhaustive]` enum, so you compare against the kinds you care about and send the rest to a catch-all. `io::Error::other(msg)` (stable since Rust 1.74) builds an error of kind `Other`, which the tests use for fake failures. Note that an `io::Error` from `read_to_string` does not include the path, which is why `CliError::NotFound` stores it:

```rust
use std::io::{self, ErrorKind};

fn main() {
    // A missing file is NotFound on every platform.
    let missing = std::fs::read_to_string("/no/such/dir/data.txt").unwrap_err();
    println!("{:?}", missing.kind()); // NotFound

    // Reading a directory fails too, but with a different kind.
    let dir = std::env::temp_dir();
    let e = std::fs::read_to_string(&dir).unwrap_err();
    println!("{}", e.kind() == ErrorKind::NotFound); // false

    // io::Error::other wraps any message or error with kind Other.
    let other = io::Error::other("disk on fire");
    println!("{:?} {other}", other.kind()); // Other disk on fire
}
```

▶ Run: `cargo run -p patterns-11-errors --example p05_io_error_kinds`

The test for the `Io` case reads a directory as if it were a file. That fails on every platform, but with a kind other than `NotFound`, which is all the test relies on. The tests also build unique file names from `std::env::temp_dir()` and `std::process::id()`, because tests in one binary run in parallel threads by default and must not share files.

**Conditional impls on a generic wrapper.** In exercise 3, `impl<E> fmt::Display for WithContext<E>` has no bound, because `Display` only prints the context string. `impl<E: Error + 'static> Error for WithContext<E>` does, because `source()` hands out `&self.source` as a `&(dyn Error + 'static)`. So a `WithContext<i32>` is a perfectly good value that simply is not an `Error`. The `#[derive(Debug)]` on the struct quietly adds an `E: Debug` bound to its `Debug` impl; that is fine because `Error` requires `Debug` and `E: Error` implies `E: Debug`.

**Argument types in `ResultExt`.** `msg: impl Into<String>` accepts a `&str`, a `String` or anything else convertible, and the method calls `msg.into()` once. `F: FnOnce() -> String` accepts a closure that may run at most once, and `map_err` runs it only on the error path. The test `ok_passes_through_and_with_context_is_lazy` proves it by passing `|| panic!(...)`: that closure type-checks as returning `String` because `panic!` has the type `!`, which coerces to any type.

**A closure that records errors.** The solution to exercise 4 keeps each check to one line with a local closure that pushes into `errors`. Such a closure mutably borrows `errors`, so it is `FnMut`, and you must declare it `let mut note = |...| { ... };` because calling an `FnMut` closure needs `&mut` access to it. The borrow lasts until the closure's last use, after which `errors` is yours again.

**`Termination` and `ExitCode` in tests.** `Termination::report` is a trait method, so the tests import `std::process::Termination` before calling `.report()`: the scope rule from the extension traits lesson. `ExitCode` implements `PartialEq`, which is what lets `assert_eq!(..., ExitCode::from(66))` compile.

## Words to know

- **Error chain**: the sequence of errors reached by following `source()` from the outermost error to the root cause.
- **Root cause**: the last error in the chain, usually the most actionable one.
- **Library error / application error**: an error read by code (concrete, matchable) versus one read by a person (a message with full context).
- **Opaque error**: a public struct with private fields and accessors, often with a `kind()` enum, like `std::io::Error`.
- **`#[non_exhaustive]`**: an attribute that forces other crates to include a wildcard arm, so you can add variants without a breaking change.
- **Coercion site**: a place where the compiler knows the target type and may apply an implicit conversion such as `&T` to `&dyn Trait`.
- **Downcasting**: checking at run time whether a `&dyn Error` is a specific concrete type, with `is` or `downcast_ref`. It needs `'static`.
- **Termination**: the trait for types `main` may return; its `report` method turns the value into an `ExitCode`.
- **Boundary**: the place where an error leaves Rust as text, an exit status or an HTTP response.

## Common misconceptions

- **"`?` converts through as many `From` impls as needed."** It calls `From::from` exactly once. A chain of `From` impls is not followed.
- **"`downcast_ref` finds a cause anywhere in the chain."** It checks only the concrete type of the error it is called on. To find a cause, walk `source()`.
- **"`'static` in `dyn Error + 'static` means the error lives forever."** It means the error type holds no borrowed data shorter than `'static`. The reference to it can be as short-lived as you like.
- **"An error's `Display` should include its cause, to be helpful."** Only if `source()` then returns `None`. With both, every reporter prints the cause twice.
- **"`Box<dyn Error>` is a fine return type for a library."** It erases the type, so callers can only downcast, and whatever sits in the box becomes an undocumented part of your API.
- **"Panics are Rust's exceptions."** Panics are for bugs and broken preconditions. They stop at a thread boundary, and with `panic = "abort"` they cannot be caught at all.

## Where to go next

- The Book, [Recoverable Errors with Result](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html).
- [`std::error::Error`](https://doc.rust-lang.org/std/error/trait.Error.html), including `source`, `is` and `downcast_ref`.
- [`std::io::ErrorKind`](https://doc.rust-lang.org/std/io/enum.ErrorKind.html), the model for a `kind()` enum.
- [`std::process::Termination`](https://doc.rust-lang.org/std/process/trait.Termination.html) and [`ExitCode`](https://doc.rust-lang.org/std/process/struct.ExitCode.html).
- The Reference on [type coercions](https://doc.rust-lang.org/reference/type-coercions.html): the full list of coercion sites.
