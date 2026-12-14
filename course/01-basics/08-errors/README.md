*Rust Basics · Deep dive 8 of 8*

# Option, Result and error handling

Rust puts absence and failure into the type system, so the compiler makes you deal with them. This deep dive covers the combinator APIs, the `?` operator, custom error types and when a panic is the right call. Every code block is backed by a file in this crate that is checked with rustc 1.97 on the 2024 edition; you can also try them in the [Rust Playground](https://play.rust-lang.org/).

**Sections:** [1 · No null, no exceptions](#why) · [2 · Option API](#option) · [3 · Result API](#result) · [4 · The ? operator](#question) · [5 · Custom errors & From](#custom) · [6 · main and Box<dyn Error>](#main) · [7 · Collecting Results](#collect) · [8 · panic! vs Result](#panic) · [Exercises](#exercises) · [Cheat sheet](#recap)

## How to use this lesson

- Every runnable code block is an example in [`examples/`](examples/). The line under each block gives the command, for example `cargo run -p basics-08-errors --example s02_option_combinators`. Examples that panic or exit with an error on purpose say so.
- Every block that is meant to fail to compile is a file in [`snippets/`](snippets/) whose header names the error it must produce. To see the full compiler message, run `rustc --edition 2024 snippets/<name>.rs`.
- Quiz answers link to the file that proves them, so open the answer first.
- The exercises are in [`src/exercises.rs`](src/exercises.rs). Run `cargo test -p basics-08-errors` until it passes. Reference solutions are in [`src/solutions.rs`](src/solutions.rs) (`cargo test -p basics-08-errors --features solutions`).
- `cargo xtask check course/01-basics/08-errors` checks every example, snippet and test of this lesson.

<a id="why"></a>

## Why Rust has no null and no exceptions

In most mainstream languages any reference can secretly be null, and any call can secretly throw. Neither fact shows up in the function signature, so the only defence is discipline. Rust makes both visible:

- **Absence** is `Option<T>`: `enum Option<T> { None, Some(T) }`. A plain `T` is always a valid `T`.
- **Recoverable failure** is `Result<T, E>`: `enum Result<T, E> { Ok(T), Err(E) }`. The error type is part of the signature.
- **Bugs** (broken invariants) are `panic!`: the thread unwinds (or the process aborts, depending on the `panic` profile setting). Panics are not meant for control flow.

Both are ordinary enums from the prelude, not compiler magic. Because they're distinct types, you can't use an `Option<i32>` where an `i32` is expected; you have to say what happens in the `None` case. And because `Result` is marked `#[must_use]`, silently ignoring one triggers a warning.

```rust
fn find_user(id: u32) -> Option<&'static str> {
    match id { 1 => Some("ada"), 2 => Some("grace"), _ => None }
}

fn main() {
    match find_user(9) {
        Some(name) => println!("hello {name}"),
        None => println!("no such user"),   // forced to handle it
    }
    let r: Result<i32, _> = "42".parse::<i32>();
    // "42".parse::<i32>();   // warning: unused `Result` that must be used
    println!("{r:?}");                      // Ok(42)
}
```

▶ Run: `cargo run -p basics-08-errors --example s01_option_instead_of_null`

▶ The commented-out line compiles with a warning: [snippets/s01_unused_result_warns.rs](snippets/s01_unused_result_warns.rs)

> **Zero cost:** `Option<&T>`, `Option<Box<T>>` and `Option<NonZeroU32>` are the same size as the inner type, because `None` is stored in the niche (the null pointer or zero). You get null's representation without null's unsafety.

**Quiz:** What happens here?

```rust
let maybe: Option<i32> = Some(5);
let x: i32 = maybe + 1;
```

- **A.** `x` is 6
- **B.** Compile error: you can't add an integer to an `Option<i32>`
- **C.** It compiles but panics if `maybe` were `None`

<details>
<summary>Answer</summary>

**B.** Compile error: you can't add an integer to an `Option<i32>`

Right. There's no implicit unwrapping. `Option<i32>` doesn't implement `Add<i32>`, so this is error E0369 ("cannot add `{integer}` to `Option<i32>`"). You'd write `maybe.map(|v| v + 1)` or decide on a default.

▶ Must fail with E0369: [snippets/quiz_s01_option_plus_int.rs](snippets/quiz_s01_option_plus_int.rs)

</details>

### Pitfalls

- Don't model "maybe failed" with `Option` when the caller would want to know *why*. Use `Result`; convert with `.ok()` only where the reason truly doesn't matter.
- Sentinel values (`-1`, empty string) are the null habit in disguise. Return `Option` instead.

<a id="option"></a>

## The Option<T> API

`match` and `if let` always work, but the combinators express common shapes in one line. The key question for each is: *does it take `self` by value*? Most do, which moves a non-`Copy` payload out.

```rust
let port: Option<&str> = Some("8080");

// map: transform the Some value, leave None alone
let len = port.map(|p| p.len());                         // Some(4)

// and_then: the closure itself returns an Option (flat-map)
let n: Option<u16> = port.and_then(|p| p.parse().ok());    // Some(8080)
let bad: Option<u16> = Some("http").and_then(|p| p.parse().ok()); // None

// unwrap_or: eager default; unwrap_or_else: lazy default
let a = None.unwrap_or(3000u16);                          // 3000
let b = None.unwrap_or_else(|| 40 + 2);                    // 42

// filter: keep Some only if the predicate holds (gets &T)
let even = Some(4).filter(|x| x % 2 == 0);                  // Some(4)
let odd  = Some(3).filter(|x| x % 2 == 0);                  // None

// ok_or / ok_or_else: Option -> Result, supplying the error
let e: Result<&str, String> = find_user(9).ok_or(format!("no user {}", 9));
// Err("no user 9")

// take: move the value out, leaving None behind (needs &mut self)
let mut slot = Some(5);
let got = slot.take();                                   // got = Some(5), slot = None
```

▶ Run: `cargo run -p basics-08-errors --example s02_option_combinators` (it defines `find_user` from Section 1 and prints every value)

### Borrowing instead of moving: as\_ref and as\_deref

`map` takes `self`, so calling it on an `Option<String>` moves the `String`. `as_ref()` turns `&Option<T>` into `Option<&T>`; `as_deref()` goes one step further via `Deref`, giving `Option<&str>` from `Option<String>` (or `Option<&[T]>` from `Option<Vec<T>>`).

```rust
let name: Option<String> = Some(String::from("Ferris"));
let len = name.as_ref().map(|s| s.len());   // Some(6), name still usable
let r: Option<&str> = name.as_deref();      // Some("Ferris")
println!("{len:?} {name:?} {r:?}");        // Some(6) Some("Ferris") Some("Ferris")

// Handy for matching on string contents:
match name.as_deref() {
    Some("Ferris") => println!("the crab"),
    Some(other) => println!("{other}"),
    None => {}
}
```

▶ Run: `cargo run -p basics-08-errors --example s02_as_ref_as_deref`

**Quiz:** Predict the output (the function prints when called):

```rust
fn expensive() -> u32 { println!("computing..."); 99 }

let a = Some(1).unwrap_or(expensive());
let b = Some(1).unwrap_or_else(expensive);
println!("{a} {b}");
```

- **A.** `1 1` only
- **B.** `computing...` once, then `1 1`
- **C.** `computing...` twice, then `1 1`

<details>
<summary>Answer</summary>

**B.** `computing...` once, then `1 1`

Right. Arguments are evaluated before the call, so `unwrap_or(expensive())` always runs `expensive`, even though the value is thrown away. `unwrap_or_else` takes a closure (here a function item) and calls it only on `None`. Clippy's `or_fun_call` lint flags the eager form, but it is not enabled by default; turn it on with `#![warn(clippy::or_fun_call)]`.

▶ Run: `cargo run -p basics-08-errors --example quiz_s02_eager_vs_lazy_default`

</details>

**Quiz:** Does this compile?

```rust
let name: Option<String> = Some("x".to_string());
let len = name.map(|s| s.len());
println!("{len:?} {name:?}");
```

- **A.** Yes: `map` only reads the string
- **B.** No: E0382, `name` was moved by `map`

<details>
<summary>Answer</summary>

**B.** No: E0382, `name` was moved by `map`

Right. `Option::map` takes `self` by value, and `Option<String>` isn't `Copy`. The compiler even suggests the fix ("consider calling `.as_ref()` to borrow the value's contents"): `name.as_ref().map(|s| s.len())`.

▶ Must fail with E0382: [snippets/quiz_s02_map_moves_option.rs](snippets/quiz_s02_map_moves_option.rs)

</details>

### Pitfalls

- `map` with a closure that returns an `Option` gives `Option<Option<T>>`. You wanted `and_then` (or `.flatten()` afterwards).
- `ok_or(format!(..))` allocates even on `Some`. Prefer `ok_or_else(|| ..)` for anything non-trivial.
- `filter`'s closure receives `&T`; with `Option<&str>` that's `&&str`. Auto-deref usually hides this, but comparisons may need `*`.

<a id="result"></a>

## The Result<T, E> API

`Result` mirrors `Option`, with one extra axis: you can transform the error too. Methods ending in `_err` operate on the `Err` side.

```rust
use std::num::ParseIntError;

// map: transform Ok, pass Err through untouched
let d = "21".parse::<i32>().map(|n| n * 2);                // Ok(42)

// map_err: transform Err, pass Ok through untouched
let m: Result<i32, String> = "x".parse::<i32>()
    .map_err(|e| format!("bad number: {e}"));
// Err("bad number: invalid digit found in string")

// and_then: chain another fallible step with the same error type
let sum: Result<i32, ParseIntError> = "7".parse::<i32>()
    .and_then(|a| "8".parse::<i32>().map(|b| a + b));     // Ok(15)

// ok(): Result -> Option, discarding the error
let o: Option<i32> = "nope".parse::<i32>().ok();          // None

// unwrap_or_default: T::default() on Err (T must impl Default)
let z: i32 = "nope".parse::<i32>().unwrap_or_default();     // 0

// Display vs Debug of the error:
println!("{}", "999".parse::<u8>().unwrap_err());  // number too large to fit in target type
println!("{:?}", "abc".parse::<i32>());            // Err(ParseIntError { kind: InvalidDigit })
```

▶ Run: `cargo run -p basics-08-errors --example s03_result_combinators`

| Want | Option | Result |
|---|---|---|
| Transform success | `map` | `map` |
| Chain fallible step | `and_then` | `and_then` |
| Transform failure | (n/a) | `map_err` |
| Fallback value | `unwrap_or`, `_or_else`, `_or_default` | same three |
| Fallback computation | `or_else(\|\| ..)` | `or_else(\|e\| ..)` |
| Convert | `ok_or`, `ok_or_else` | `ok()`, `err()` |
| Borrow inside | `as_ref`, `as_deref`, `as_mut` | same |

**Quiz:** What is `m`?

```rust
let m: Result<i32, usize> = Ok::<i32, String>(5).map_err(|e| e.len());
```

- **A.** `Ok(5)`
- **B.** `Err(0)`
- **C.** Compile error: the closure's type doesn't match `i32`

<details>
<summary>Answer</summary>

**A.** `Ok(5)`

Right. `map_err` only touches the `Err` side; the closure isn't called. The type changes from `Result<i32, String>` to `Result<i32, usize>`, but the value stays `Ok(5)`.

▶ Run: `cargo run -p basics-08-errors --example quiz_s03_map_err_on_ok`

</details>

### Pitfalls

- `and_then` requires the closure's error type to equal the outer one. If they differ, `map_err` one of them first, or use `?` with `From` (Section 5).
- `.ok()` throws the error away. Fine for "try parse, else skip"; harmful when the user needs to know what went wrong.
- Long combinator chains can be harder to read than a few lines with `?`. Use whichever reads more clearly.

<a id="question"></a>

## The ? operator, on Result and on Option

`expr?` means: if `expr` is the success variant, evaluate to its inner value; otherwise **return early** from the enclosing function with the failure. On `Result` it roughly desugars to:

```rust
match expr {
    Ok(v) => v,
    Err(e) => return Err(From::from(e)),   // note the From conversion
}
```

▶ Run: `cargo run -p basics-08-errors --example s04_question_mark_desugared` (the match placed inside a small function)

On `Option`, `None` returns `None`. The enclosing function's return type decides which is allowed: `?` on a `Result` needs a function returning `Result`, `?` on an `Option` needs one returning `Option`. (Formally this is the unstable `Try`/`FromResidual` machinery; closures and `async` blocks count as their own "function".)

```rust
use std::num::ParseIntError;

fn sum_two(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.trim().parse()?;   // Err returns immediately
    let y: i32 = b.trim().parse()?;
    Ok(x + y)
}

fn initials(full: &str) -> Option<String> {
    let mut parts = full.split_whitespace();
    let first = parts.next()?.chars().next()?;   // ? chains nicely
    let last = parts.next()?.chars().next()?;
    Some(format!("{first}{last}"))
}
// initials("Grace Hopper") == Some("GH"), initials("Cher") == None
```

▶ Run: `cargo run -p basics-08-errors --example s04_question_mark`

### Mixing the two: convert explicitly

`?` never silently converts between `Option` and `Result`. Use `ok_or`/`ok_or_else` to go Option → Result, and `.ok()` to go Result → Option:

```rust
fn first_even(v: &[i32]) -> Result<i32, String> {
    let x = v.iter().find(|n| *n % 2 == 0)
        .ok_or_else(|| "no even number".to_string())?;
    Ok(*x)
}

fn parse_opt(s: &str) -> Option<i32> {
    let n: i32 = s.parse().ok()?;     // drop the error, then ?
    Some(n)
}
```

▶ Run: `cargo run -p basics-08-errors --example s04_option_result_conversion`

**Quiz:** Without the `.ok_or_else(..)` line, i.e. `let x = v.iter().find(|n| *n % 2 == 0)?;` inside `first_even`, what happens?

- **A.** It compiles; `None` becomes `Err(String::new())`
- **B.** Compile error E0277: `?` on an `Option` in a function that returns `Result`
- **C.** It compiles but panics on `None`

<details>
<summary>Answer</summary>

**B.** Compile error E0277: `?` on an `Option` in a function that returns `Result`

Right. rustc says: "the `?` operator can only be used on `Result`s, not `Option`s, in a function that returns `Result`", and suggests "use `.ok_or(...)?` to provide an error compatible with `Result<i32, String>`".

▶ Must fail with E0277: [snippets/quiz_s04_option_question_in_result_fn.rs](snippets/quiz_s04_option_question_in_result_fn.rs)

</details>

**Quiz:** What does this print?

```rust
fn f() -> Option<i32> {
    let a = Some(1)?;
    let b: i32 = None?;
    println!("reached");
    Some(a + b)
}
println!("{:?}", f());
```

- **A.** `reached` then `Some(1)`
- **B.** Just `None`
- **C.** It panics at `None?`

<details>
<summary>Answer</summary>

**B.** Just `None`

Right. `None?` returns `None` from `f` immediately, so `"reached"` never prints.

▶ Run: `cargo run -p basics-08-errors --example quiz_s04_none_question_returns_early`

</details>

### Pitfalls

- `?` inside a closure returns from the *closure*, not the outer function. In `.map(|s| s.parse::<i32>()?)` the closure would need to return a `Result` itself.
- Using `?` in a plain `fn main()` fails with E0277, "cannot use the `?` operator in a function that returns `()`" ([snippets/s04_question_mark_in_unit_main.rs](snippets/s04_question_mark_in_unit_main.rs)). See Section 6.

<a id="custom"></a>

## Custom error enums, Display, Error and From

For a library or a module with several failure modes, define an enum. To be a well-behaved error it should implement `Debug` (derive it), `Display` (the user-facing message) and `std::error::Error` (which requires the other two). Override `source()` to expose the underlying cause.

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum AppError {
    Io(std::io::Error),
    Parse(ParseIntError),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "I/O error: {e}"),
            AppError::Parse(e) => write!(f, "parse error: {e}"),
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AppError::Io(e) => Some(e),
            AppError::Parse(e) => Some(e),
        }
    }
}

// These two impls are what let ? convert the error types:
impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self { AppError::Io(e) }
}
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self { AppError::Parse(e) }
}

fn read_count(path: &str) -> Result<i64, AppError> {
    let text = std::fs::read_to_string(path)?;   // io::Error  -> AppError::Io
    let n = text.trim().parse::<i64>()?;         // ParseIntError -> AppError::Parse
    Ok(n)
}
```

With a file containing `41`: `Ok(41)`. A missing file prints (via `Display`) `I/O error: No such file or directory (os error 2)` on Linux; a file containing `forty` prints `parse error: invalid digit found in string`.

▶ Run: `cargo run -p basics-08-errors --example s05_custom_error_enum` (it writes the two files to a temporary directory and shows all three cases, plus the `source()` of the parse error)


### Variants with context, and errors you construct yourself

Not every variant wraps another error. When you need extra context (which key? which line?), `map_err` builds the variant by hand and `?` then has nothing to convert:

```rust
#[derive(Debug)]
enum ConfigError {
    Missing(String),
    BadNumber { key: String, source: ParseIntError },
    OutOfRange(u32),
}
// (Display and Error impls as above; source() returns Some(source) for BadNumber)

fn port(raw: Option<&str>) -> Result<u16, ConfigError> {
    let raw = raw.ok_or_else(|| ConfigError::Missing("port".into()))?;
    let n: u32 = raw.trim().parse().map_err(|e| ConfigError::BadNumber {
        key: "port".into(),
        source: e,
    })?;
    if n == 0 || n > 65535 {
        return Err(ConfigError::OutOfRange(n));
    }
    Ok(n as u16)
}
```

▶ Run: `cargo run -p basics-08-errors --example s05_error_with_context` (it includes the `Display` and `Error` impls and prints one line per error case)

> **Display convention:** error messages are lowercase, without trailing punctuation, and don't repeat the source's message if `source()` returns it. Reporters (like `anyhow`'s `{:#}`) walk the `source()` chain and join the pieces; duplicating text makes them stutter. (The `AppError` example above includes the inner message for readability in a minimal program; pick one style and stay consistent.)

**Quiz:** If you delete `impl From<ParseIntError> for AppError`, what happens to `read_count`?

- **A.** It still compiles: the compiler sees that `AppError::Parse` holds a `ParseIntError`
- **B.** Compile error: "`?` couldn't convert the error to `AppError`"
- **C.** It compiles, but the parse error is returned as `AppError::Io`

<details>
<summary>Answer</summary>

**B.** Compile error: "`?` couldn't convert the error to `AppError`"

Right. It's E0277: "the trait `From<ParseIntError>` is not implemented for `AppError`", with a note that "the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait". Variant shapes are never inspected.

▶ Must fail with E0277: [snippets/quiz_s05_missing_from_impl.rs](snippets/quiz_s05_missing_from_impl.rs)

</details>

### Pitfalls

- A `From` impl is global: every `?` on that error type converts the same way. If two call sites need different variants (or context), use `map_err` there instead.
- Don't implement `From<String>` for your enum just to make `?` compile; you lose the structure that made an enum worthwhile.
- `source()` must return `&(dyn Error + 'static)`, so wrapped errors must not borrow non-`'static` data.

<a id="main"></a>

## main returning Result<(), Box<dyn Error>>

`main` may return any type implementing `std::process::Termination`, including `Result<(), E>` where `E: Debug`. On `Err`, the runtime prints `Error: ` followed by the error's **Debug** form to stderr and exits with code 1.

`Box<dyn Error>` is the "any error" type: the standard library has a blanket `impl<E: Error> From<E> for Box<dyn Error>`, so `?` boxes every concrete error automatically. There are also `From<&str>` and `From<String>` impls, so string messages convert too.

```rust
use std::error::Error;

fn check(age: i32) -> Result<i32, Box<dyn Error>> {
    if age < 0 {
        return Err("age cannot be negative".into());  // &str -> Box<dyn Error>
    }
    Ok(age)
}

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "42".parse()?;                       // ParseIntError, boxed
    check(n)?;
    let text = std::fs::read_to_string("missing.txt")?; // io::Error, boxed
    println!("{n} {text}");
    Ok(())
}
```

▶ Run: `cargo run -p basics-08-errors --example s06_main_returns_result` (it fails on purpose with exit status 1; the checker only builds it)

Output on stderr when `missing.txt` doesn't exist (exit status 1):

```text
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

That's the `Debug` form, which is why it looks like a struct dump. For friendlier output, keep `main` tiny and print the `Display` form yourself:

```rust
fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> { /* real work with ? */ Ok(()) }
```

▶ Run: `cargo run -p basics-08-errors --example s06_friendly_main`

**Quiz:** `ConfigError` derives `Debug` and its `Display` prints `` missing key `port` ``. What does this program print?

```rust
fn main() -> Result<(), Box<dyn Error>> {
    Err(ConfigError::Missing("port".into()))?;
    Ok(())
}
```

- **A.** `` Error: missing key `port` ``
- **B.** `Error: Missing("port")`
- **C.** A panic message with a backtrace hint

<details>
<summary>Answer</summary>

**B.** `Error: Missing("port")`

Right. Returning `Err` from `main` uses `Debug`, not `Display`, and isn't a panic: it prints `Error: Missing("port")` to stderr and exits with status 1 (a panic exits with 101).

▶ Run: `cargo run -p basics-08-errors --example quiz_s06_main_err_uses_debug` (it fails on purpose with exit status 1; the checker only builds it)

</details>

### Pitfalls

- `Box<dyn Error>` is not `Send + Sync`. For threads or async tasks use `Box<dyn Error + Send + Sync + 'static>`.
- Callers can't `match` on a boxed error without `downcast_ref::<T>()`. Fine for applications; libraries should expose a concrete enum.

<a id="collect"></a>

## Collecting Vec<Result<..>> into Result<Vec<..>, ..>

`Result<V, E>` implements `FromIterator<Result<A, E>>` whenever `V: FromIterator<A>`. So an iterator of results can be collected into one result: `Ok` with all values, or the **first** `Err`. It short-circuits: items after the first error aren't pulled from the iterator. `Option` works the same way, and so do `sum` and `product`.

```rust
use std::num::ParseIntError;

fn parse_all(items: &[&str]) -> Result<Vec<i32>, ParseIntError> {
    items.iter().map(|s| s.parse::<i32>()).collect()
}
// parse_all(&["1", "2", "3"]) == Ok([1, 2, 3])
// parse_all(&["1", "x", "y"]) == Err(ParseIntError { kind: InvalidDigit })

let opts: Option<Vec<u32>> = ["1", "2"].iter().map(|s| s.parse().ok()).collect();
// Some([1, 2])

let total: Result<i32, ParseIntError> =
    ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).sum();   // Ok(6)

// Want to skip failures instead? filter_map + ok():
let good: Vec<i32> = ["1", "x", "3"].iter().filter_map(|s| s.parse().ok()).collect();
// [1, 3]

// Want both sides? partition, then unwrap each half (safe: we just checked):
let (oks, errs): (Vec<_>, Vec<_>) =
    ["1", "x", "3"].iter().map(|s| s.parse::<i32>()).partition(|r| r.is_ok());
let oks: Vec<i32> = oks.into_iter().map(Result::unwrap).collect();          // [1, 3]
let errs: Vec<ParseIntError> = errs.into_iter().map(Result::unwrap_err).collect(); // 1 error
```

▶ Run: `cargo run -p basics-08-errors --example s07_collect_results`

**Quiz:** `parse_logged` prints `parsing {s}` and then parses. What's printed?

```rust
let r: Result<Vec<i32>, _> = ["1", "x", "y"].iter().map(|s| parse_logged(s)).collect();
println!("{r:?}");
```

- **A.** `parsing 1`, `parsing x`, `parsing y`, then `Err(..)`
- **B.** `parsing 1`, `parsing x`, then `Err(ParseIntError { kind: InvalidDigit })`
- **C.** `parsing 1`, `parsing x`, then `Ok([1])`

<details>
<summary>Answer</summary>

**B.** `parsing 1`, `parsing x`, then `Err(ParseIntError { kind: InvalidDigit })`

Right. Iterators are lazy and collecting into `Result` stops at the first `Err`, so `"y"` is never parsed. The partial vector is discarded.

▶ Run: `cargo run -p basics-08-errors --example quiz_s07_collect_short_circuits`

</details>

### Pitfalls

- Type inference needs to know the target: annotate the binding or use turbofish, e.g. `.collect::<Result<Vec<_>, _>>()`.
- Collecting into `Vec<Result<T, E>>` (no short-circuit) is also valid and sometimes what you want, e.g. to report every bad line.
- Short-circuiting means side effects in the closure stop at the error. Don't rely on all items being visited.

<a id="panic"></a>

## panic! vs Result, unwrap/expect, and the ecosystem

The rule of thumb: **return `Result` when the caller could reasonably handle the failure** (bad input, missing file, network down). **Panic when continuing would be a bug**: an invariant your own code guarantees has been violated, and no caller could do anything sensible. Panics unwind the thread by default; the process exits with status 101 if `main`'s thread panics.

```rust
// Each of these panics; the message is what you'd see on stderr.
let v: Option<i32> = None;
v.unwrap();
// called `Option::unwrap()` on a `None` value

let r: Result<i32, String> = Err("boom".into());
r.unwrap();
// called `Result::unwrap()` on an `Err` value: "boom"

let p: u16 = "80a".parse().expect("PORT must be a number");
// PORT must be a number: ParseIntError { kind: InvalidDigit }

panic!("invariant broken: {} items, expected {}", 3, 4);
```

▶ Run each one (they panic on purpose, exit status 101): `cargo run -p basics-08-errors --example s08_panic_unwrap_none`, `--example s08_panic_unwrap_err`, `--example s08_panic_expect`, `--example s08_panic_macro`

The full stderr output for the `expect` case, from rustc 1.97, looks like this:

```text
thread 'main' (6463) panicked at course/01-basics/08-errors/examples/s08_panic_expect.rs:6:32:
PORT must be a number: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

The number after `'main'` is the thread id (it changes on every run), and the location is the file, line and column of the call that panicked.

### When unwrap and expect are acceptable

- **Tests, examples and prototypes**, where a panic is exactly the failure report you want.
- **Proven invariants**: `"127.0.0.1".parse::<IpAddr>().unwrap()` on a literal, or unwrapping after an `is_ok()` check (as in the `partition` example). Prefer `expect` with a message stating *why* it can't fail: `.expect("regex literal is valid")`.
- **Startup configuration** in a binary, where crashing early with a clear message is the intended behaviour.
- **Lock poisoning**: `mutex.lock().unwrap()` is idiomatic, since a poisoned lock means another thread already panicked.

Everywhere else, especially in library code, propagate with `?`. Related macros that also panic: `unreachable!`, `todo!`, `unimplemented!`, `assert!`, and indexing out of bounds.

### thiserror and anyhow

Two widely used crates remove the boilerplate from Sections 5 and 6. You don't need them to follow this page; just know the split:

- **thiserror** (for libraries): a derive macro that generates the `Display`, `Error`, `source()` and `From` impls from attributes like `` #[error("missing key `{0}`")] `` and `#[from]`. The result is an ordinary enum your callers can match on.
- **anyhow** (for applications): `anyhow::Result<T>` wraps any error, much like `Box<dyn Error + Send + Sync>`, plus `.context("reading config")` to attach messages and a `Debug` output that prints the whole cause chain, which makes `fn main() -> anyhow::Result<()>` pleasant.

A common pattern is thiserror in library crates and anyhow at the binary's edge.

**Quiz:** You're writing a library function `parse_header(bytes: &[u8])`. The bytes come from the network. A malformed header should:

- **A.** `panic!` with a descriptive message, since malformed data is a bug
- **B.** Return `Err(HeaderError::..)`
- **C.** Return a default header so the caller isn't bothered

<details>
<summary>Answer</summary>

**B.** Return `Err(HeaderError::..)`

Right. Untrusted input failing to parse is an expected, recoverable condition, and a library shouldn't decide to crash its caller's process. A typed error lets the caller log, retry or reject.

</details>

**Quiz:** Which use of `unwrap`/`expect` is the most defensible?

- **A.** `std::fs::read_to_string(user_path).unwrap()` in a library
- **B.** `NonZeroU32::new(1).expect("1 is non-zero")`
- **C.** `input.trim().parse::<u32>().unwrap()` on text typed by a user

<details>
<summary>Answer</summary>

**B.** `NonZeroU32::new(1).expect("1 is non-zero")`

Right. The argument is a constant that can never be zero, so the `None` branch is unreachable and the message documents why. The other two unwrap conditions that depend on the outside world.

</details>

### Pitfalls

- `expect` messages should describe the expectation, not the failure: `"config has a port"` reads well in "config has a port: ...".
- `catch_unwind` exists but isn't an exception mechanism; panics may abort instead of unwinding (`panic = "abort"`), so never rely on catching them.
- Returning `Result` from everything "just in case" is also wrong: if an error is impossible, the type shouldn't advertise it.

<a id="exercises"></a>

## Graded exercises

Each exercise is a `todo!()` stub in [`src/exercises.rs`](src/exercises.rs). Try it first, then open the hint, then the solution. Check your work with:

```sh
cargo test -p basics-08-errors
```

The reference solutions are in [`src/solutions.rs`](src/solutions.rs); `cargo test -p basics-08-errors --features solutions` runs the same tests against them.

### 1. Middle name with ? on Option [Warm-up]

Write `fn middle_name(full: &str) -> Option<&str>` that returns the middle word only when the name has exactly three words. `"John Ronald Tolkien"` → `Some("Ronald")`; `"Ada Lovelace"` and `"a b c d"` → `None`.

<details>
<summary>Hint</summary>

Call `split_whitespace()` once and pull words with `next()?`. After the third word, the iterator must be exhausted.

</details>

<details>
<summary>Show solution</summary>

```rust
fn middle_name(full: &str) -> Option<&str> {
    let mut words = full.split_whitespace();
    words.next()?;                    // first
    let middle = words.next()?;
    words.next()?;                    // last
    if words.next().is_some() { return None; }
    Some(middle)
}
```

Tested in [src/solutions.rs](src/solutions.rs).

</details>

### 2. key=value lines [Easy-medium]

Write `fn parse_kv(line: &str) -> Result<(String, i32), String>`. `" retries = 3 "` → `Ok(("retries", 3))`. A line without `=`, an empty key, or a non-numeric value returns a descriptive `Err`.

<details>
<summary>Hint</summary>

`str::split_once('=')` returns an `Option`; turn it into a `Result` with `ok_or_else`. Turn the `ParseIntError` into a `String` with `map_err`.

</details>

<details>
<summary>Show solution</summary>

```rust
fn parse_kv(line: &str) -> Result<(String, i32), String> {
    let (k, v) = line.split_once('=').ok_or_else(|| format!("no `=` in {line:?}"))?;
    let key = k.trim();
    if key.is_empty() { return Err("empty key".to_string()); }
    let value = v.trim().parse::<i32>()
        .map_err(|e| format!("bad value for {key}: {e}"))?;
    Ok((key.to_string(), value))
}
// parse_kv("retries")   == Err("no `=` in \"retries\"")
// parse_kv("retries=x") == Err("bad value for retries: invalid digit found in string")
```

Tested in [src/solutions.rs](src/solutions.rs). The tests check that each bad line gives an `Err`, and that a bad value's message names the key, not the exact wording.

</details>

### 3. A custom error for hex colours [Medium]

Parse `"#ff8000"` into `(255, 128, 0)`. Define `enum ColorError { MissingHash, WrongLength(usize), BadHex(ParseIntError) }` with `Display`, `Error` (with `source`) and `From<ParseIntError>`, so the body can use plain `?` on `u8::from_str_radix`. In the crate the enum is given, with `todo!()` bodies for the three impls.

<details>
<summary>Hint</summary>

`s.strip_prefix('#')` gives an `Option<&str>`. Check the length (and that it's ASCII, so byte slicing can't split a character) before slicing `&hex[0..2]`.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ColorError { MissingHash, WrongLength(usize), BadHex(ParseIntError) }

impl fmt::Display for ColorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ColorError::MissingHash => write!(f, "colour must start with `#`"),
            ColorError::WrongLength(n) => write!(f, "expected 6 hex digits, got {n}"),
            ColorError::BadHex(_) => write!(f, "invalid hex digit"),
        }
    }
}
impl Error for ColorError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self { ColorError::BadHex(e) => Some(e), _ => None }
    }
}
impl From<ParseIntError> for ColorError {
    fn from(e: ParseIntError) -> Self { ColorError::BadHex(e) }
}

fn parse_rgb(s: &str) -> Result<(u8, u8, u8), ColorError> {
    let hex = s.strip_prefix('#').ok_or(ColorError::MissingHash)?;
    if hex.len() != 6 || !hex.is_ascii() {
        return Err(ColorError::WrongLength(hex.chars().count()));
    }
    let r = u8::from_str_radix(&hex[0..2], 16)?;
    let g = u8::from_str_radix(&hex[2..4], 16)?;
    let b = u8::from_str_radix(&hex[4..6], 16)?;
    Ok((r, g, b))
}
// parse_rgb("#ff8000") == Ok((255, 128, 0))
// parse_rgb("#fff")    -> "expected 6 hex digits, got 3"
// parse_rgb("#gg0000") -> "invalid hex digit", source: "invalid digit found in string"
```

Tested in [src/solutions.rs](src/solutions.rs), including `"#ééé"` (6 bytes but 3 chars), which the ASCII check rejects before slicing could panic. One quirk to know: `from_str_radix` accepts a leading `+`, so `"#+f8000"` parses as `(15, 128, 0)`. A stricter parser would check `hex.bytes().all(|b| b.is_ascii_hexdigit())` first.

</details>

### 4. Sum a file's lines with line numbers in errors [Harder]

Write `fn sum_lines(text: &str) -> Result<i64, Box<dyn Error>>`. Skip blank lines; fail on the first bad line with a message like `line 2: invalid digit found in string`. Use a single iterator chain that collects into a `Result`, then call it from a `main` that returns `Result`.

<details>
<summary>Hint</summary>

`enumerate()` before `filter` keeps the original line numbers. `map_err` inside the `map` to a `String`, collect into `Result<Vec<i64>, String>`, and `?` boxes the `String`.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::error::Error;

fn sum_lines(text: &str) -> Result<i64, Box<dyn Error>> {
    let nums = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| l.trim().parse::<i64>().map_err(|e| format!("line {}: {e}", i + 1)))
        .collect::<Result<Vec<i64>, String>>()?;
    Ok(nums.iter().sum())
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("{:?}", sum_lines("1\n2\n\n3\n"));          // Ok(6)
    println!("{}", sum_lines("1\ntwo\n3").unwrap_err()); // line 2: invalid digit found in string
    let total = sum_lines("10\n20")?;
    println!("{total}");                                // 30
    Ok(())
}
```

`sum_lines` is tested in [src/solutions.rs](src/solutions.rs); the three values printed by this `main` are cases in [tests/exercises.rs](tests/exercises.rs).

</details>

<a id="recap"></a>

## Cheat sheet

| You have | You want | Use |
|---|---|---|
| `Option<T>` | transform the value | `.map(f)`; chain fallible: `.and_then(f)` |
| `Option<T>` | a default | `.unwrap_or(v)`, `.unwrap_or_else(\|\| ..)`, `.unwrap_or_default()` |
| `Option<T>` | keep only if | `.filter(\|x\| ..)` |
| `&Option<String>` | borrow inside | `.as_ref()` → `Option<&String>`, `.as_deref()` → `Option<&str>` |
| `&mut Option<T>` | move it out | `.take()` (leaves `None`) |
| `Option<T>` | `Result<T, E>` | `.ok_or(e)`, `.ok_or_else(\|\| e)` |
| `Result<T, E>` | `Option<T>` | `.ok()` |
| `Result<T, E>` | change the error | `.map_err(f)` |
| fallible call | propagate | `expr?` (converts via `From`; Option only in Option fns) |
| many error types | one app-level type | `Box<dyn Error>` (or anyhow) |
| library errors | matchable, typed | enum + `Display` + `Error` + `From` (or thiserror) |
| iterator of `Result` | all or first error | `.collect::<Result<Vec<_>, _>>()` |
| impossible failure | assert it | `.expect("why it can't fail")` |
| broken invariant | stop | `panic!`, `unreachable!`, `assert!` |

> Exit codes: `main` returning `Err` prints `Error: {:?}` and exits 1; a panic exits 101. Reference: [Option](https://doc.rust-lang.org/std/option/enum.Option.html), [Result](https://doc.rust-lang.org/std/result/enum.Result.html), [std::error::Error](https://doc.rust-lang.org/std/error/trait.Error.html), and [The Book, chapter 9](https://doc.rust-lang.org/book/ch09-00-error-handling.html).

---

[Back to the Rust Basics overview](../README.md)

You've finished the Rust Basics deep dives. [Start again: Variables](../01-variables/README.md)
