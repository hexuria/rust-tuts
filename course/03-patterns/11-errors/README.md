*Rust Design Patterns · Deep dive 11 of 13*

# Error handling patterns

[Option, Result and error handling](../../01-basics/08-errors/README.md) in the basics taught the mechanics: the combinators, `?`, a custom enum with `Display`, `Error` and `From`, and `Box<dyn Error>` in `main`. This page is about the design decisions that come after the mechanics. Who reads your error, a program or a person? How many error types should a crate have, and what goes in a variant? How do you change an error type without breaking every caller? How do causes chain across layers, and how does that chain reach a terminal, a log file or an HTTP response? It also rebuilds, with std only, what the thiserror and anyhow crates do for you, so you know exactly what you get when you add them. Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This lesson is a Cargo package, `patterns-11-errors`, in this directory.

- Every runnable code block is a program in [`examples/`](examples/). Each block is followed by a line like `▶ Run: cargo run -p patterns-11-errors --example s04_chain_report`. A few examples exit with a non-zero status on purpose; their ▶ line says so.
- Every block that is meant to fail to compile is in [`snippets/`](snippets/), with the error it must produce in its header. Each such block is followed by a `▶ Must fail with ...` link. For quizzes the link is inside the answer.
- The exercises of section 11 are real code: write your answers in [`src/exercises.rs`](src/exercises.rs) and run `cargo test -p patterns-11-errors`. Reference solutions are in [`src/solutions.rs`](src/solutions.rs) (`cargo test -p patterns-11-errors --features solutions`).
- `cargo xtask check course/03-patterns/11-errors` builds everything, runs every example and checks its output and exit status, checks that every snippet fails as expected, and runs the tests against the solutions.

**Sections:** [1 · Library vs application](#s1) · [2 · Designing error enums](#s2) · [3 · Opaque error types](#s3) · [4 · Source chains](#s4) · [5 · Layering](#s5) · [6 · thiserror by hand](#s6) · [7 · anyhow by hand](#s7) · [8 · Boundaries](#s8) · [9 · Backtraces and panics](#s9) · [10 · Collecting errors](#s10) · [11 · Exercises](#s11) · [12 · Cheat sheet](#s12)

<a id="s1"></a>

## Library errors vs application errors

The first question for any error type is who consumes it.

- **A library error is read by code.** The caller is another program that may want to retry, fall back, or report. It needs a concrete type it can `match` on, with the data needed to act (which key, which line, which wrapped cause). It should not decide how the error is shown or whether the process exits.
- **An application error is read by a person.** At the top of a binary, nobody matches on the error any more: it gets printed, logged or turned into an exit code. What matters there is a good message with every layer of context, and convenience for the programmer. A catch-all such as `Box<dyn Error>` (or anyhow) is fine.

Most real code has both: library-style errors inside modules and crates, and an application-style catch-all at the very top. The boundary between them is where you lose the ability to match, so put it as high as you can.

```rust
#[derive(Debug, PartialEq)]
pub enum ParseDurationError {
    Empty,
    BadNumber(String),
    UnknownUnit(char),
}

/// "90s", "2m" or "1h" as seconds.
pub fn parse_secs(s: &str) -> Result<u64, ParseDurationError> {
    let s = s.trim();
    let unit = s.chars().last().ok_or(ParseDurationError::Empty)?;
    let digits = &s[..s.len() - unit.len_utf8()];
    let n: u64 = digits
        .parse()
        .map_err(|_| ParseDurationError::BadNumber(digits.to_string()))?;
    match unit {
        's' => Ok(n),
        'm' => Ok(n * 60),
        'h' => Ok(n * 3600),
        other => Err(ParseDurationError::UnknownUnit(other)),
    }
}

fn timeout_from(arg: &str) -> Result<u64, Box<dyn Error>> {
    let secs = match parse_secs(arg) {
        // The library error is a value we can inspect, so the app can
        // recover from one specific case: a bare number means seconds.
        Err(ParseDurationError::UnknownUnit(_)) if arg.trim().parse::<u64>().is_ok() => {
            arg.trim().parse()?
        }
        other => other?,
    };
    if secs > 3600 {
        return Err(format!("timeout {secs}s is longer than an hour").into());
    }
    Ok(secs)
}
```

```text
 90s -> 90s
  2m -> 120s
  30 -> 30s
  5x -> error: unknown unit `x` (expected s, m or h)
abcs -> error: `abc` is not a number
  2h -> error: timeout 7200s is longer than an hour
     -> error: empty duration
```

▶ Run: `cargo run -p patterns-11-errors --example s01_library_vs_application` (the example adds the `Display` and `Error` impls and a `main` that tries seven inputs)

The library returns `ParseDurationError`, a plain enum. Because it is a value, the application can catch exactly one case (`UnknownUnit` on a bare number) and recover, then let everything else flow into `Box<dyn Error>` with `?`. The application also creates its own error from a `String` (`"...".into()`), which a library should never do: a string can be printed but not matched.

**Quiz:** You publish a crate with `pub fn load(path: &Path) -> Result<Config, Box<dyn Error>>`. A user wants to treat "file not found" as "use defaults" and fail on everything else. What do they have to do?

- **A.** `match` on the error's variants
- **B.** Call `downcast_ref::<std::io::Error>()` on the box and check `kind()`, and hope that your crate never wraps the `io::Error` in something else
- **C.** Nothing: `Box<dyn Error>` implements `PartialEq`, so they can compare it with `ErrorKind::NotFound`

<details>
<summary>Answer</summary>

**B.** Call `downcast_ref::<std::io::Error>()` on the box and check `kind()`, and hope that your crate never wraps the `io::Error` in something else

Right. A boxed trait object has no variants to match, so the only way in is a runtime type check (section 7). Worse, which concrete type sits in the box is now an undocumented part of your API: wrap the `io::Error` in a context type in version 1.1 and the user's `downcast_ref` silently starts returning `None`. Libraries should return a concrete type.

</details>

<a id="s2"></a>

## Designing error enums

### How many error types?

There are three common granularities, and real crates mix them.

| Granularity | Example | Good | Bad |
|---|---|---|---|
| One per crate | `std::io::Error`, `serde_json::Error` | One type to learn, one `From` impl for callers | Every function seems to fail in every way |
| One per module | `config::Error`, `db::Error` | Matches how code is layered | A module with unrelated operations has the same problem as one per crate |
| One per operation | `ParseIntError`, `TryFromIntError`, `OpenError`, `GetError` | The type lists exactly the failures of that call | More types to name, document and convert |

The rule of thumb: an error type should list the failures a caller of that function can actually see. If a caller has to write arms for variants that can never happen, the type is too coarse. Std leans towards one per operation for small, precise functions (`str::parse::<i32>` returns `ParseIntError`, `u8::try_from` returns `TryFromIntError`) and one per area for broad ones (all of `std::io` shares `io::Error`).

```rust
/// Everything that can go wrong in `Store::open`, and nothing else.
#[derive(Debug)]
#[non_exhaustive]
pub enum OpenError {
    NotFound { name: String },
    Locked { by_pid: u32 },
}

/// Everything that can go wrong in `Store::get`.
#[derive(Debug)]
#[non_exhaustive]
pub enum GetError {
    NoSuchKey { key: String },
    Corrupt { offset: u64 },
}

fn main() {
    for name in ["main", "busy", "logs"] {
        match Store::open(name) {
            Ok(_) => println!("opened {name}"),
            // The caller only handles the two ways `open` can fail.
            Err(OpenError::Locked { by_pid }) => println!("retry later, pid {by_pid} holds the lock"),
            Err(e) => println!("cannot open: {e}"),
        }
    }

    let s = Store::open("main").unwrap();
    for key in ["hits", "misses", "bad"] {
        match s.get(key) {
            Ok(v) => println!("{key} = {v}"),
            Err(GetError::NoSuchKey { .. }) => println!("{key} = 0 (default)"),
            Err(e) => println!("cannot read {key}: {e}"),
        }
    }
}
```

```text
opened main
retry later, pid 4242 holds the lock
cannot open: store `logs` does not exist
hits = 17
misses = 0 (default)
cannot read bad: corrupt record at byte 512
```

▶ Run: `cargo run -p patterns-11-errors --example s02_per_operation_errors` (the example adds the `Display` and `Error` impls, and a `Store` whose `open` and `get` fail for the inputs shown)

Each `match` handles exactly the failures of the call it wraps. A caller of `get` never has to think about locks.

### What goes in a variant

- **The data a caller needs to act, as typed fields.** `Locked { by_pid: u32 }` lets the caller wait for that process; `Corrupt { offset: u64 }` lets a repair tool seek there. A preformatted `String` such as `"store is locked by process 4242"` can only be printed.
- **The underlying error, when there is one,** as a field that `source()` returns (section 4). Do not copy its message into your own `Display`.
- **Not the whole input.** An error that carries a 10 MB request body makes every `Result` that might hold it expensive to move. Keep a position or a short excerpt.
- **Small.** A `Result<T, E>` is at least as big as `E`. If one variant is large, box it, or use the opaque struct of section 3.

### `#[non_exhaustive]`

Every variant of a public enum, and every field of a public struct variant, is part of your API. Adding a variant later breaks every downstream exhaustive `match`. Mark error enums `#[non_exhaustive]` from day one: other crates must then include a wildcard arm, so a new variant in a minor release breaks nobody. Inside the defining crate the attribute changes nothing. Std does this for `io::ErrorKind`:

```rust
use std::io::ErrorKind;

fn describe(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::NotFound => "missing",
        ErrorKind::PermissionDenied => "forbidden",
    }
}

fn main() {
    println!("{}", describe(ErrorKind::NotFound));
}
```

▶ Must fail with E0004: [snippets/s02_non_exhaustive_needs_wildcard.rs](snippets/s02_non_exhaustive_needs_wildcard.rs)

rustc says "non-exhaustive patterns: `_` not covered" and adds a note: "`ErrorKind` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively". Listing every current variant would not help. The [Visitor deep dive](../09-visitor/README.md#s8) covers the attribute's rules for variants and structs in more detail.

**Quiz:** A crate uses one error enum for everything. `parse_header` can only fail with the first two variants. What happens here?

```rust
#[derive(Debug)]
pub enum Error {
    TooShort, // parse_header fails like this
    BadMagic, // or like this
    DiskFull, // write_body fails like this
    Closed,
    Timeout,
}

pub fn parse_header(bytes: &[u8]) -> Result<u32, Error> {
    match bytes {
        [0x7f, version, _, _, ..] => Ok(u32::from(*version)),
        [_, _, _, _, ..] => Err(Error::BadMagic),
        _ => Err(Error::TooShort),
    }
}

fn main() {
    match parse_header(&[0x7f, 2, 0, 0]) {
        Ok(v) => println!("version {v}"),
        Err(Error::TooShort) => println!("too short"),
        Err(Error::BadMagic) => println!("not our format"),
    }
}
```

- **A.** It prints `version 2`
- **B.** E0004: non-exhaustive patterns, `Err(Error::DiskFull)`, `Err(Error::Closed)` and `Err(Error::Timeout)` not covered
- **C.** It prints `version 2`, with a warning that three variants are never matched

<details>
<summary>Answer</summary>

**B.** E0004: non-exhaustive patterns, `Err(Error::DiskFull)`, `Err(Error::Closed)` and `Err(Error::Timeout)` not covered

Right. The compiler only sees the type, not which variants the function body can produce, so the caller must handle failures that cannot happen, usually with a `_` arm that also hides any real new case. A `ParseHeaderError` with two variants would make this match exact.

▶ Must fail with E0004: [snippets/quiz_s02_crate_wide_enum.rs](snippets/quiz_s02_crate_wide_enum.rs)

</details>

<a id="s3"></a>

## Opaque error types

A public enum exposes its whole representation: every variant, every field, every wrapped error type. That is a lot to promise. If version 1.0 has `Parse(serde_json::Error)` and you switch JSON libraries, the variant's type changes and every caller that names it breaks.

The alternative is the shape of `std::io::Error`: a **public struct with private fields**, plus a small public, `#[non_exhaustive]` **kind enum** that callers match on through a `kind()` accessor. Everything else (the message, the key, the wrapped source) is reached through methods you choose to provide, or through `Display` and `source()`.

```rust
mod config {
    use std::error::Error as StdError;
    use std::fmt;

    /// What went wrong, in a form callers can match on.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[non_exhaustive]
    pub enum ErrorKind {
        MissingKey,
        BadValue,
    }

    /// The public error type: one pointer wide, every field private.
    #[derive(Debug)]
    pub struct Error {
        inner: Box<Inner>,
    }

    #[derive(Debug)]
    struct Inner {
        kind: ErrorKind,
        key: String,
        source: Option<Box<dyn StdError + Send + Sync>>,
    }

    impl Error {
        // Constructors are private: only this module creates errors.
        fn new(kind: ErrorKind, key: &str, source: Option<Box<dyn StdError + Send + Sync>>) -> Self {
            Error { inner: Box::new(Inner { kind, key: key.to_string(), source }) }
        }

        pub fn kind(&self) -> ErrorKind {
            self.inner.kind
        }

        pub fn key(&self) -> &str {
            &self.inner.key
        }
    }

    impl fmt::Display for Error {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self.inner.kind {
                ErrorKind::MissingKey => write!(f, "missing key `{}`", self.inner.key),
                ErrorKind::BadValue => write!(f, "bad value for `{}`", self.inner.key),
            }
        }
    }

    impl StdError for Error {
        fn source(&self) -> Option<&(dyn StdError + 'static)> {
            self.inner.source.as_deref().map(|e| e as &(dyn StdError + 'static))
        }
    }

    /// Finds `key = value` in `text` and parses the value.
    pub fn get_u16(text: &str, key: &str) -> Result<u16, Error> {
        let value = text
            .lines()
            .filter_map(|line| line.split_once('='))
            .find(|(k, _)| k.trim() == key)
            .map(|(_, v)| v.trim())
            .ok_or_else(|| Error::new(ErrorKind::MissingKey, key, None))?;
        value
            .parse()
            .map_err(|e| Error::new(ErrorKind::BadValue, key, Some(Box::new(e))))
    }
}
```

```text
port = 8080
bad value for `workers` (key workers): giving up
  caused by: invalid digit found in string
missing key `timeout` (key timeout): using the default
size_of::<config::Error>() = 8
size_of::<Result<(), config::Error>>() = 8
```

▶ Run: `cargo run -p patterns-11-errors --example s03_opaque_error` (its `main` matches on `kind()` and prints the sizes, which are for a 64-bit target)

What this buys you:

- **Semver room.** You can add fields, change the source type, store a backtrace, or split a kind into two internal cases without touching the public API. Only `ErrorKind`, the accessors and the trait impls are promised.
- **A small `Result`.** The struct holds one `Box`, so it is one pointer wide and `Result<(), config::Error>` is the same 8 bytes (the null pointer niche encodes `Ok`). A fat enum with a `String` and a nested error in it is easily 48 bytes on a 64-bit target, and every `Result` carrying it pays that, even on the success path.
- **Control over construction.** The constructor is private, so only your module can create these errors, and it can always fill in what the kind implies.

The cost is that callers cannot destructure the error; they can only use what you expose. That is the point, but it means you must think about which accessors a caller needs (here `kind()` and `key()`).

`std::io::Error` is the model. It can be a bare kind, an OS error code, or a kind plus any boxed error as a payload:

```rust
use std::io;

fn main() {
    // A bare kind: no message, no source, no allocation.
    let a = io::Error::from(io::ErrorKind::NotFound);
    // A kind plus any error (here a string) as the payload.
    let b = io::Error::new(io::ErrorKind::InvalidData, "header is 3 bytes, need 4");
    // Shorthand for ErrorKind::Other.
    let c = io::Error::other("disk on fire");

    for e in [&a, &b, &c] {
        println!("kind={:?} debug={e:?}", e.kind());
        println!("  to_string: {e}, has payload: {}", e.get_ref().is_some());
    }
    // The payload is an ordinary boxed error you can get back.
    let inner = b.into_inner().unwrap();
    println!("payload: {inner}");
}
```

```text
kind=NotFound debug=Kind(NotFound)
  to_string: entity not found, has payload: false
kind=InvalidData debug=Custom { kind: InvalidData, error: "header is 3 bytes, need 4" }
  to_string: header is 3 bytes, need 4, has payload: true
kind=Other debug=Custom { kind: Other, error: "disk on fire" }
  to_string: disk on fire, has payload: true
payload: header is 3 bytes, need 4
```

▶ Run: `cargo run -p patterns-11-errors --example s03_io_error_shape`

`io::Error::new` takes anything that converts into `Box<dyn Error + Send + Sync>`, which is why a `&str` works. `get_ref`, `get_mut` and `into_inner` give the payload back, and `kind()` is what callers match on. `Debug` shows the internal representation (`Kind(..)`, `Custom { .. }`); do not parse it.

**Quiz:** A caller of the opaque `config::Error` wants the key and reaches for the field directly. What happens?

```rust
mod config {
    #[derive(Debug)]
    pub struct Error {
        key: String,
    }

    impl Error {
        pub fn key(&self) -> &str {
            &self.key
        }
    }

    pub fn missing(key: &str) -> Error {
        Error { key: key.to_string() }
    }
}

fn main() {
    let e = config::missing("port");
    println!("{}", e.key);
}
```

- **A.** It prints `port`: `Error` is `pub`, so its fields are too
- **B.** E0616: field `key` of struct `config::Error` is private
- **C.** It prints `port`, because `main` is in the same file as `config`

<details>
<summary>Answer</summary>

**B.** E0616: field `key` of struct `config::Error` is private

Right. Field privacy is separate from type privacy: a `pub struct` with a non-`pub` field can be named and passed around anywhere, but only its module (and that module's children) can read the field. Privacy is per module, not per file, so C is wrong too. The caller has to use `e.key()`, which is exactly the control the opaque pattern wants.

▶ Must fail with E0616: [snippets/quiz_s03_private_inner.rs](snippets/quiz_s03_private_inner.rs)

</details>

<a id="s4"></a>

## Source chains and error reports

`Error::source()` links an error to the error that caused it. Following `source()` until it returns `None` gives the **chain**, outermost first. The convention that makes chains readable: **`Display` describes only this layer, and `source()` exposes the rest.** A reporter then walks the chain and prints each layer once.

The [Extension traits deep dive](../10-extension/README.md#s4) already wrote a one-line `report` loop. Here is the reusable version: a `chain` iterator built from `std::iter::successors`, and a `Report` wrapper that prints one line with `{}` and a multi-line "Caused by" list (similar to what anyhow prints for `{:?}`) with the alternate flag `{:#}`.

```rust
/// Every error in the chain, outermost first.
fn chain<'a>(e: &'a (dyn Error + 'static)) -> impl Iterator<Item = &'a (dyn Error + 'static)> {
    std::iter::successors(Some(e), |&e| e.source())
}

/// Formats a whole chain: one line with `{}`, several lines with `{:#}`.
struct Report<'a>(&'a (dyn Error + 'static));

impl fmt::Display for Report<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            write!(f, "{}", self.0)?;
            for (i, cause) in chain(self.0).skip(1).enumerate() {
                if i == 0 {
                    write!(f, "\n\nCaused by:")?;
                }
                write!(f, "\n    {i}: {cause}")?;
            }
            Ok(())
        } else {
            let parts: Vec<String> = chain(self.0).map(|e| e.to_string()).collect();
            f.write_str(&parts.join(": "))
        }
    }
}
```

```text
starting server
starting server: loading `app.toml`: entity not found
starting server

Caused by:
    0: loading `app.toml`
    1: entity not found
root cause: entity not found
```

▶ Run: `cargo run -p patterns-11-errors --example s04_chain_report` (the example also defines `StartError` and `LoadError`, whose `Display` impls print only `starting server` and ``loading `app.toml` ``, and whose `source()` returns the wrapped error; its `main` prints `{err}`, `Report(&err)` with `{}` and with `{:#}`, and the last element of `chain`)

Notes:

- **The `'static` in `&(dyn Error + 'static)`** is what `source()` returns, and it is required for downcasting (section 7). It means the error type owns its data; it says nothing about how long the reference lives.
- **`f.alternate()`** reads the `#` flag, so one type supports two layouts. anyhow uses the same flag: `{:#}` on an `anyhow::Error` prints the chain on one line.
- **The root cause** is the last element of the chain. Logging it separately is often useful: "entity not found" is the actionable part.
- `Error::description` and `Error::cause` are deprecated; implement `Display` and `source` instead.

A pitfall in the `chain` function: the closure of `successors` receives `&&dyn Error`. Calling `source()` through the double reference ties the result to the closure's argument, and rustc rejects it:

```rust
use std::error::Error;

fn chain<'a>(e: &'a (dyn Error + 'static)) -> impl Iterator<Item = &'a (dyn Error + 'static)> {
    std::iter::successors(Some(e), |e| e.source())
}

fn main() {
    let e = std::io::Error::other("boom");
    println!("{}", chain(&e).count());
}
```

▶ Must fail to compile: [snippets/s04_successors_closure_lifetime.rs](snippets/s04_successors_closure_lifetime.rs)

The error is "lifetime may not live long enough", pointing at `e.source()` with "has type `&'1 &dyn std::error::Error`". Destructuring the argument with `|&e| e.source()` copies the inner `&'a dyn Error` out, and the result then has lifetime `'a`.

**Quiz:** This `LoadError` includes its source's message in its own `Display`, and still returns the source from `source()`. What does the reporter print?

```rust
impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "loading `{}`: {}", self.path, self.source)
    }
}

fn report(e: &(dyn Error + 'static)) -> String {
    let parts: Vec<String> =
        std::iter::successors(Some(e), |&e| e.source()).map(|e| e.to_string()).collect();
    parts.join(": ")
}

fn main() {
    let err = LoadError { path: "app.toml".into(), source: io::ErrorKind::NotFound.into() };
    println!("{}", report(&err));
}
```

- **A.** `` loading `app.toml`: entity not found ``
- **B.** `` loading `app.toml`: entity not found: entity not found ``
- **C.** `` loading `app.toml` ``

<details>
<summary>Answer</summary>

**B.** `` loading `app.toml`: entity not found: entity not found ``

Right. The layer printed its cause, and then the reporter printed the cause again. Pick one: either `Display` includes the cause and `source()` returns `None`, or (the convention, and what every reporter expects) `Display` describes only its own layer.

▶ Run: `cargo run -p patterns-11-errors --example quiz_s04_stutter`

</details>

<a id="s5"></a>

## Layering errors across modules

In a layered program each module has its own error type, and the layer above wraps them. `From` impls let `?` do the wrapping, and `source()` keeps the lower error reachable, so nothing is lost:

```rust
// The application layer: one variant per lower layer, plus From for `?`.
#[derive(Debug)]
enum AppError {
    Config(config::ConfigError),
    Db(db::DbError),
}

impl From<config::ConfigError> for AppError {
    fn from(e: config::ConfigError) -> Self {
        AppError::Config(e)
    }
}

impl From<db::DbError> for AppError {
    fn from(e: db::DbError) -> Self {
        AppError::Db(e)
    }
}

fn start(raw_port: Option<&str>) -> Result<u16, AppError> {
    let port = config::port(raw_port)?; // ConfigError -> AppError::Config
    db::connect(port)?; // DbError -> AppError::Db
    Ok(port)
}
```

```text
connected on 5432
invalid configuration: `port` is not a valid port number: invalid digit found in string
invalid configuration: `port` is not set
database unavailable: connection refused on port 6543
```

▶ Run: `cargo run -p patterns-11-errors --example s05_layered_modules` (the example adds the `config` and `db` modules, each with its own error enum, the `Display` and `Error` impls of `AppError`, and the `report` function of section 4)

The `AppError` variants say which subsystem failed ("invalid configuration"), and the wrapped errors say what exactly went wrong. A caller can still match on `AppError::Db(_)` to decide, say, to retry.

### When `From` hides information

A `From` impl is global: every `?` on that error type converts the same way, whatever the call site was doing. That is fine when the source type means one thing in your layer. It loses information when the same source type can come from different steps. The classic case is `io::Error`, which does not even carry the path:

```rust
fn load_v1(config: &str) -> Result<String, LoadError> {
    let cfg = read(config)?;
    let data_path = cfg.trim_start_matches("data = ");
    let rows = read(data_path)?; // same conversion, different meaning
    Ok(rows)
}

#[derive(Debug)]
enum LoadError2 {
    ReadConfig { path: String, source: io::Error },
    ReadData { path: String, source: io::Error },
}

fn load_v2(config: &str) -> Result<String, LoadError2> {
    let cfg = read(config)
        .map_err(|source| LoadError2::ReadConfig { path: config.into(), source })?;
    let data_path = cfg.trim_start_matches("data = ");
    let rows = read(data_path)
        .map_err(|source| LoadError2::ReadData { path: data_path.into(), source })?;
    Ok(rows)
}
```

```text
v1 missing.toml: I/O error: entity not found
v2 missing.toml: reading config `missing.toml`: entity not found
v1 app.toml: I/O error: entity not found
v2 app.toml: reading data file `rows.csv`: entity not found
```

▶ Run: `cargo run -p patterns-11-errors --example s05_from_hides_context` (`read` is a stand-in file system in which only `app.toml` exists; version 1's `LoadError` has one variant, `Io(io::Error)`, with a `From<io::Error>` impl, and displays as `I/O error: {e}`)

Version 1 cannot say which file is missing. Version 2 has no `From<io::Error>` at all, so `?` alone does not compile and every call site must say what it was doing with `map_err`. That friction is the feature. Guidelines:

- Implement `From<LowerError>` when the lower error means one thing in your layer (a `ConfigError` coming out of `config::load` is always "invalid configuration").
- Do not implement `From` for general-purpose errors (`io::Error`, `ParseIntError`, `fmt::Error`) in a type used by several steps. Use `map_err` to build a variant with context, or a context extension trait ([Extension traits, section 4](../10-extension/README.md#s4)).
- Never implement `From<String>` just to make `?` compile; it turns your enum into a bag of strings.

**Quiz:** `ConfigError` has `From<io::Error>`, and `AppError` has `From<ConfigError>`. A function returning `AppError` uses `?` on an `io::Result`. What happens?

```rust
use std::io;

#[derive(Debug)]
struct ConfigError(io::Error);

#[derive(Debug)]
struct AppError(ConfigError);

impl From<io::Error> for ConfigError {
    fn from(e: io::Error) -> Self {
        ConfigError(e)
    }
}

impl From<ConfigError> for AppError {
    fn from(e: ConfigError) -> Self {
        AppError(e)
    }
}

fn load() -> Result<String, AppError> {
    let text = std::fs::read_to_string("app.toml")?;
    Ok(text)
}

fn main() {
    println!("{:?}", load().is_ok());
}
```

- **A.** It compiles: `?` converts `io::Error` to `ConfigError` to `AppError`
- **B.** E0277: `?` couldn't convert the error to `AppError`
- **C.** E0119: conflicting implementations of `From`

<details>
<summary>Answer</summary>

**B.** E0277: `?` couldn't convert the error to `AppError`

Right. `?` calls `From::from` exactly once; conversions do not chain. rustc says "the trait `From<std::io::Error>` is not implemented for `AppError`" and notes that `From<ConfigError>` is. Either convert in two steps (`.map_err(ConfigError::from)?`) or, better, let the `config` module do the I/O and return `ConfigError`, so each layer only converts from the layer directly below.

▶ Must fail with E0277: [snippets/quiz_s05_from_not_transitive.rs](snippets/quiz_s05_from_not_transitive.rs)

</details>

<a id="s6"></a>

## What thiserror generates, written by hand

[thiserror](https://docs.rs/thiserror) is a derive macro for library error types. It generates exactly the `Display`, `Error` and `From` impls you have been writing, and nothing else: the result is an ordinary type, not a dependency your callers see. Here is a typical thiserror enum (this block needs the crate, so it is not compiled here):

<!-- not checked: needs the thiserror crate; the hand-written expansion below is checked -->
```rust
#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    #[error("invalid url `{url}`")]
    InvalidUrl { url: String },
    #[error("timed out after {0} ms")]
    Timeout(u64),
    #[error("cannot read the response body")]
    Body(#[from] std::io::Error),
    #[error("request rejected")]
    Rejected { #[source] cause: StatusError },
    #[error(transparent)]
    BadLength(#[from] std::num::ParseIntError),
}
```

What each attribute means:

| Attribute | Generates |
|---|---|
| `#[error("...")]` on a variant | One arm of `Display`, with `{field}` or `{0}` formatting the variant's fields |
| `#[source]` on a field | One arm of `source()` returning that field. A field named `source` is treated as `#[source]` automatically |
| `#[from]` on a field | `impl From<FieldType> for FetchError`, and implies `#[source]`. The variant may hold nothing else (apart from a backtrace) |
| `#[error(transparent)]` | `Display` and `source()` both forward to the single field: the wrapper adds no layer of its own |

And here is the same enum written by hand, which is what the derive expands to in spirit:

```rust
#[derive(Debug)]
pub enum FetchError {
    // #[error("invalid url `{url}`")]
    InvalidUrl { url: String },
    // #[error("timed out after {0} ms")]
    Timeout(u64),
    // #[error("cannot read the response body")]
    Body(/* #[from] */ io::Error),
    // #[error("request rejected")]
    Rejected { /* #[source] */ cause: StatusError },
    // #[error(transparent)]
    BadLength(/* #[from] */ ParseIntError),
}

// #[error(...)] on each variant becomes one arm of Display.
impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FetchError::InvalidUrl { url } => write!(f, "invalid url `{url}`"),
            FetchError::Timeout(ms) => write!(f, "timed out after {ms} ms"),
            FetchError::Body(_) => f.write_str("cannot read the response body"),
            FetchError::Rejected { .. } => f.write_str("request rejected"),
            FetchError::BadLength(e) => fmt::Display::fmt(e, f), // transparent
        }
    }
}

// #[from] and #[source] become arms of source(); transparent forwards.
impl Error for FetchError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            FetchError::InvalidUrl { .. } | FetchError::Timeout(_) => None,
            FetchError::Body(e) => Some(e),
            FetchError::Rejected { cause } => Some(cause),
            FetchError::BadLength(e) => e.source(), // transparent: skip a layer
        }
    }
}

// Each #[from] becomes a From impl, so `?` converts.
impl From<io::Error> for FetchError {
    fn from(e: io::Error) -> Self {
        FetchError::Body(e)
    }
}
```

```text
invalid url `htp:/x`
timed out after 3000 ms
cannot read the response body: unexpected end of file
request rejected: server answered 503
invalid digit found in string
```

▶ Run: `cargo run -p patterns-11-errors --example s06_thiserror_by_hand` (the example adds the `From<ParseIntError>` impl for `BadLength`, the same shape as the one shown, and a `main` that prints the chain of one error of each variant)

Two details are easy to get wrong by hand, and thiserror gets them right:

- **`transparent` forwards `source()` to the inner error's `source()`,** not to the inner error itself. Returning `Some(e)` would print the inner message twice: once as this layer's `Display` and once as the cause.
- **Messages do not repeat the source.** `#[error("cannot read the response body: {0}")]` together with `#[from]` would stutter in any reporter, the quiz of section 4.

Use `transparent` for an "other" or "internal" variant that just passes an error through, and for the opaque-struct pattern: `#[error(transparent)] pub struct Error(#[from] ErrorRepr);` keeps a private enum behind a public struct.

**Quiz:** `AppError::Config` is written as `#[error(transparent)]` by hand. `ConfigError` displays as `` cannot load `app.toml` `` and its source is an `io::Error` with kind `PermissionDenied`. What does the `report` function of section 4 print for `AppError::Config(..)`?

```rust
#[derive(Debug)]
enum AppError {
    // #[error(transparent)]
    Config(ConfigError),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Config(e) => fmt::Display::fmt(e, f),
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AppError::Config(e) => e.source(),
        }
    }
}
```

- **A.** `` cannot load `app.toml`: permission denied ``
- **B.** `` cannot load `app.toml`: cannot load `app.toml`: permission denied ``
- **C.** `` cannot load `app.toml` ``

<details>
<summary>Answer</summary>

**A.** `` cannot load `app.toml`: permission denied ``

Right. The transparent wrapper borrows `ConfigError`'s `Display` and skips straight to `ConfigError`'s source, so the chain has two layers, not three. Option B is what you get if `source()` returns `Some(e)` instead of `e.source()`.

▶ Run: `cargo run -p patterns-11-errors --example quiz_s06_transparent_report`

</details>

<a id="s7"></a>

## Box<dyn Error + Send + Sync> and downcasting, or anyhow by hand

### The bounds, one by one

`Box<dyn Error>` from the basics is fine in a single-threaded `main`. Anything that crosses threads or async tasks needs more, and the conventional catch-all is `Box<dyn Error + Send + Sync + 'static>`:

- **`Send`** lets the error move to another thread: out of `thread::spawn`, through a channel, or across an `.await` in a multi-threaded runtime.
- **`Sync`** lets several threads hold `&` to the same error, for example inside an `Arc` or a shared cache of failures. Most error types are `Sync` anyway, so requiring it costs little.
- **`'static`** means the error owns its data (no borrowed `&str` from the input). It is required by `source()`'s return type and by downcasting, which is built on `Any`.

Std has `From<E> for Box<dyn Error + Send + Sync>` for every `E: Error + Send + Sync + 'static`, plus `From<&str>` and `From<String>`, so `?` and `.into()` work as with `Box<dyn Error>`.

```rust
use std::error::Error;
use std::io;
use std::num::ParseIntError;
use std::thread;

type BoxError = Box<dyn Error + Send + Sync + 'static>;

fn parse_job(input: &str) -> Result<u32, BoxError> {
    if input.is_empty() {
        return Err("empty job".into()); // &str -> BoxError
    }
    if input == "io" {
        return Err(io::Error::new(io::ErrorKind::TimedOut, "worker timed out").into());
    }
    Ok(input.parse::<u32>()?) // ParseIntError -> BoxError
}

fn main() {
    // Send is what lets the error travel back from another thread.
    let handles: Vec<_> = ["7", "x", "io", ""]
        .into_iter()
        .map(|input| thread::spawn(move || parse_job(input)))
        .collect();

    for h in handles {
        match h.join().unwrap() {
            Ok(n) => println!("ok {n}"),
            Err(e) => {
                // downcast_ref asks: is the concrete type behind the box a T?
                if let Some(pe) = e.downcast_ref::<ParseIntError>() {
                    println!("bad number ({pe})");
                } else if let Some(ioe) = e.downcast_ref::<io::Error>() {
                    println!("io error, kind {:?}", ioe.kind());
                } else {
                    println!("other: {e}");
                }
            }
        }
    }

    // Box::downcast takes ownership and gives back the concrete box.
    let e: BoxError = io::Error::other("disk full").into();
    match e.downcast::<io::Error>() {
        Ok(ioe) => println!("owned io::Error, kind {:?}", ioe.kind()),
        Err(other) => println!("still boxed: {other}"),
    }
}
```

```text
ok 7
bad number (invalid digit found in string)
io error, kind TimedOut
other: empty job
owned io::Error, kind Other
```

▶ Run: `cargo run -p patterns-11-errors --example s07_box_dyn_downcast`

`downcast_ref::<T>()` is a runtime type check on the concrete type behind the box. It returns `Some(&T)` only if that type is exactly `T`. `Box::downcast::<T>()` does the same by value, returning the box back in `Err` on a mismatch. Without `Send`, the same program does not compile:

```rust
use std::error::Error;
use std::thread;

fn job() -> Result<u32, Box<dyn Error>> {
    Ok("7".parse::<u32>()?)
}

fn main() {
    let h = thread::spawn(job);
    println!("{:?}", h.join().unwrap().is_ok());
}
```

▶ Must fail with E0277: [snippets/s07_box_dyn_error_not_send.rs](snippets/s07_box_dyn_error_not_send.rs)

rustc says "`(dyn std::error::Error + 'static)` cannot be sent between threads safely", with notes that walk from the `Box` to the `Result` the closure returns.

### anyhow, rebuilt

[anyhow](https://docs.rs/anyhow) is a catch-all error type for applications. Its main pieces are a struct holding any error, a blanket `From`, `.context()` on `Result` and `Option`, the `anyhow!` and `bail!` macros, a `Debug` that prints the whole chain (so `fn main() -> anyhow::Result<()>` prints a readable report), and `downcast_ref` that looks through context layers. All of it fits in std:

```rust
type BoxError = Box<dyn StdError + Send + Sync + 'static>;

/// A tiny anyhow::Error: any error, plus context layers.
pub struct AnyError(BoxError);

pub type Result<T, E = AnyError> = std::result::Result<T, E>;

impl AnyError {
    pub fn msg(m: impl fmt::Display) -> Self {
        AnyError(Box::new(Message(m.to_string())))
    }

    pub fn context(self, msg: impl fmt::Display) -> Self {
        AnyError(Box::new(ContextError { msg: msg.to_string(), source: self.0 }))
    }

    pub fn chain(&self) -> impl Iterator<Item = &(dyn StdError + 'static)> {
        let top: &(dyn StdError + 'static) = self.0.as_ref();
        std::iter::successors(Some(top), |&e| e.source())
    }

    /// Like anyhow's downcast_ref: looks through every layer.
    pub fn downcast_ref<T: StdError + 'static>(&self) -> Option<&T> {
        self.chain().find_map(|e| e.downcast_ref::<T>())
    }
}

// Any real error converts with `?`. This blanket impl only compiles
// because AnyError does NOT implement std::error::Error itself.
impl<E: StdError + Send + Sync + 'static> From<E> for AnyError {
    fn from(e: E) -> Self {
        AnyError(Box::new(e))
    }
}

// Debug prints the whole chain, so `fn main() -> Result<()>` reads well.
impl fmt::Debug for AnyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)?;
        for (i, cause) in self.chain().skip(1).enumerate() {
            if i == 0 {
                write!(f, "\n\nCaused by:")?;
            }
            write!(f, "\n    {i}: {cause}")?;
        }
        Ok(())
    }
}

macro_rules! anyhow {
    ($($arg:tt)*) => { AnyError::msg(format!($($arg)*)) };
}

macro_rules! bail {
    ($($arg:tt)*) => { return Err(anyhow!($($arg)*)) };
}

fn workers(path: &str) -> Result<u32> {
    let text = read(path).context(format!("reading {path}"))?;
    let raw = text.strip_prefix("workers = ").ok_or_else(|| anyhow!("no `workers` in {path}"))?;
    let n: u32 = raw.parse().context("parsing workers")?;
    if n == 0 {
        bail!("workers must be at least 1, got {n}");
    }
    Ok(n)
}
```

```text
starting the pool
starting the pool

Caused by:
    0: workers must be at least 1, got 0
---
starting the pool
starting the pool

Caused by:
    0: reading other.toml
    1: entity not found
(found an io::Error of kind NotFound)
---
```

▶ Run: `cargo run -p patterns-11-errors --example s07_anyhow_by_hand` (the example adds the `Message` and `ContextError` types, which display their text and, for `ContextError`, return the boxed cause from `source()`; a `Display` impl that forwards to the box; the `Context` trait described below; a stand-in `read` in which `app.toml` contains `workers = 0`; and a `main` that prints `{err}`, `{err:?}` and the result of `downcast_ref::<io::Error>()` for two files)

How it fits together:

- **`AnyError` does not implement `std::error::Error`.** That is what makes the blanket `impl<E: Error + ...> From<E> for AnyError` legal: if `AnyError` were an `Error`, the blanket impl would overlap core's `impl<T> From<T> for T` (E0119, shown in the [Extension traits quiz](../10-extension/README.md#s4)). anyhow makes the same trade-off.
- **`Context`** is the extension trait of [Extension traits, section 4](../10-extension/README.md#s4), implemented once for `Result<T, E>` with `E: Into<AnyError>`. That bound covers every real error (through the blanket `From`) and `AnyError` itself (through the reflexive `From`), so contexts nest.
- **The macros are thin:** `anyhow!` is `AnyError::msg(format!(...))`, and `bail!` is `return Err(anyhow!(...))`.
- **`downcast_ref` searches the chain,** so it finds the `io::Error` under "reading other.toml" and "starting the pool". Plain `downcast_ref` on a box only checks the outermost type, as the quiz shows.
- **`type Result<T, E = AnyError>`** with a default type parameter lets code write `Result<u32>` and still use `Result<T, OtherError>` when needed.

The real anyhow also captures a backtrace (section 9), stores the error in a thin pointer so `anyhow::Error` is one word, and supports `{:#}`. Use the crate in real applications; the point here is that nothing in it is magic.

**Quiz:** `Context` is a struct with a message and an `io::Error` field, whose `Display` prints the message and whose `source()` returns the `io::Error`. What does this print?

```rust
fn main() {
    let e: Box<dyn Error + Send + Sync> = Box::new(Context {
        msg: "reading app.toml",
        source: io::ErrorKind::NotFound.into(),
    });
    let kind = e.downcast_ref::<io::Error>().map(|io| io.kind());
    println!("{kind:?}");
}
```

- **A.** `Some(NotFound)`
- **B.** `None`
- **C.** It does not compile: `downcast_ref` needs `Box<dyn Error>` without `Send + Sync`

<details>
<summary>Answer</summary>

**B.** `None`

Right. The concrete type in the box is `Context`, not `io::Error`; `downcast_ref` never looks at `source()`. To find a cause anywhere in the chain, walk it: `chain(&*e).find_map(|c| c.downcast_ref::<io::Error>())`, which is what `AnyError::downcast_ref` does. This is also why adding a context layer in a library can break callers who downcast (the quiz of section 1). Option C is wrong: std defines `downcast_ref` on `dyn Error + 'static`, `dyn Error + Send + 'static` and `dyn Error + Send + Sync + 'static`.

▶ Run: `cargo run -p patterns-11-errors --example quiz_s07_downcast_top_only`

</details>

<a id="s8"></a>

## Errors at boundaries: exit codes, HTTP, messages

At a boundary the error leaves Rust: it becomes an exit status, an HTTP response, a log line or a message on a screen. This is where you finally decide how it is shown, and where you must decide what not to show.

### Exit codes with `ExitCode`

`main` can return any type that implements `std::process::Termination`. The basics showed `Result<(), E>`, which prints `Error: {e:?}` and exits with 1. For a CLI tool you usually want a better message and a meaningful code, and `std::process::ExitCode` gives you both:

```rust
#[derive(Debug)]
enum CliError {
    Usage(String),
    NoInput(String),
    BadData { line: usize },
}

impl CliError {
    /// Codes from BSD's sysexits.h, a common convention for CLI tools.
    fn exit_code(&self) -> ExitCode {
        match self {
            CliError::Usage(_) => ExitCode::from(64),     // EX_USAGE
            CliError::BadData { .. } => ExitCode::from(65), // EX_DATAERR
            CliError::NoInput(_) => ExitCode::from(66),   // EX_NOINPUT
        }
    }
}

fn main() -> ExitCode {
    // A real tool would use std::env::args(); fixed here so the run is repeatable.
    match run(&["missing.txt"]) {
        Ok(lines) => {
            println!("{lines} lines");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("wc-lite: {e}");
            e.exit_code()
        }
    }
}
```

▶ Run: `cargo run -p patterns-11-errors --example s08_exit_code` (it exits with status 66 on purpose; the example adds `Display` and a `run` function that fails with `BadData` for `photo.jpg` and with `NoInput` for any file other than `notes.txt`)

It writes this to stderr and exits with status 66:

```text
wc-lite: cannot open `missing.txt`
```

`ExitCode::from(u8)` builds any code from 0 to 255, and `ExitCode::SUCCESS` and `ExitCode::FAILURE` are the platform's generic success and failure codes (0 and 1 on Unix). The 64 to 78 range comes from BSD's `sysexits.h` and is a common convention, not a rule. Messages go to stderr, so stdout stays clean for the program's real output.

### Your own `Termination`

To keep `main` to one line, implement `Termination` for your own type. The runtime calls `report` after `main` returns and uses the `ExitCode` it gives back:

```rust
/// What main returns: the runtime calls `report` on it.
struct Outcome(Result<(), CliError>);

impl Termination for Outcome {
    fn report(self) -> ExitCode {
        match self.0 {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e}"); // Display, not Debug
                match e {
                    CliError::BadData { .. } => ExitCode::from(65),
                }
            }
        }
    }
}

fn main() -> Outcome {
    Outcome(run())
}
```

▶ Run: `cargo run -p patterns-11-errors --example s08_termination_trait` (it exits with status 65 on purpose; `run` parses `["10", "20", "thirty"]`)

stderr shows `error: line 3: invalid digit found in string`. A simpler variant of the same idea: implement `Debug` for your error type by printing the `Display` chain, so `fn main() -> Result<(), AppError>` prints a readable report. That is what `AnyError`'s `Debug` in section 7 does, and why anyhow's `Debug` looks the way it does.

### HTTP status codes and user-facing messages

A web handler is a boundary too. Each error maps to a status code, and the body must not leak internals: file paths, SQL, stack traces and the like belong in the log, keyed by a request id, not in the response.

```rust
impl ApiError {
    fn status(&self) -> u16 {
        match self {
            ApiError::NotFound { .. } => 404,
            ApiError::Invalid { .. } => 422,
            ApiError::Storage(_) => 500,
        }
    }

    /// What the client may see. Server faults reveal nothing internal.
    fn public_message(&self) -> String {
        match self {
            ApiError::Storage(_) => "internal error".to_string(),
            other => other.to_string(),
        }
    }
}

/// The boundary: turn a Result into (status, body), and log the details.
fn respond(request_id: u32, user_id: u32) -> (u16, String) {
    match get_user(user_id) {
        Ok(name) => (200, name),
        Err(e) => {
            let mut log = format!("req={request_id} status={} error={e}", e.status());
            let mut cur = e.source();
            while let Some(cause) = cur {
                log += &format!(": {cause}");
                cur = cause.source();
            }
            println!("LOG {log}");
            (e.status(), e.public_message())
        }
    }
}
```

```text
HTTP 200 ada
LOG req=101 status=422 error=invalid `id`: must be positive
HTTP 422 invalid `id`: must be positive
LOG req=102 status=404 error=user 9 not found
HTTP 404 user 9 not found
LOG req=103 status=500 error=storage failure: /var/db/users.db: disk I/O error
HTTP 500 internal error
```

▶ Run: `cargo run -p patterns-11-errors --example s08_http_boundary` (the example adds the enum `ApiError { NotFound { id }, Invalid { field, reason }, Storage(io::Error) }` with `Display` and `Error`, a `get_user` that knows user 1, rejects 0 and fails with a storage error for 7, and a `main` that sends four requests)

The pattern: one method maps errors to statuses (client errors 4xx, server faults 5xx), one method produces the public message, and the boundary logs the full chain. Client errors can safely echo their `Display`, because it describes the client's own input; server faults get a generic message. Web frameworks put the same idea behind a trait (axum's `IntoResponse`, actix-web's `ResponseError`).

**Quiz:** A program holds a guard whose `Drop` removes a lock file, then calls `std::process::exit(3)`. What does it print, and what is the exit status?

```rust
struct TempFile(&'static str);

impl Drop for TempFile {
    fn drop(&mut self) {
        println!("removing {}", self.0);
    }
}

fn main() {
    let _tmp = TempFile("/tmp/job.lock");
    println!("working");
    std::process::exit(3);
}
```

- **A.** `working`, then `removing /tmp/job.lock`; status 3
- **B.** `working` only; status 3
- **C.** `working`, then `removing /tmp/job.lock`; status 0

<details>
<summary>Answer</summary>

**B.** `working` only; status 3

Right. `process::exit` ends the process immediately: no destructors run on the current stack, so the lock file stays behind (and buffered writers are not flushed). Returning an `ExitCode` from `main` instead lets every value drop first. Call `exit` only where you know nothing needs cleaning up.

▶ Run: `cargo run -p patterns-11-errors --example quiz_s08_exit_skips_drop` (it exits with status 3 on purpose)

</details>

<a id="s9"></a>

## Backtraces and the panic policy

### `std::backtrace::Backtrace`

An error value says what went wrong, not where the code was when it happened. A backtrace adds the where. `Backtrace::capture()` records the current stack if backtraces are enabled, and you store it in the error when you create it:

```rust
#[derive(Debug)]
pub struct ParseError {
    line: usize,
    backtrace: Backtrace, // captured where the error is created
}

impl ParseError {
    fn new(line: usize) -> Self {
        // Cheap no-op unless RUST_LIB_BACKTRACE or RUST_BACKTRACE enables it.
        ParseError { line, backtrace: Backtrace::capture() }
    }

    pub fn backtrace(&self) -> &Backtrace {
        &self.backtrace
    }
}

fn main() {
    let e = parse("a = 1\noops\n").unwrap_err();
    println!("error: {e}");
    match e.backtrace().status() {
        BacktraceStatus::Captured => println!("backtrace:\n{}", e.backtrace()),
        BacktraceStatus::Disabled => println!("(set RUST_BACKTRACE=1 to capture a backtrace)"),
        _ => println!("(backtraces are not supported on this platform)"),
    }
    // force_capture ignores the environment variables.
    println!("forced capture: {:?}", Backtrace::force_capture().status());
}
```

▶ Run: `cargo run -p patterns-11-errors --example s09_backtrace_in_error` (the example adds `Display`, `Error` and a `parse` that fails on a line without `=`; its output depends on the environment, so the checker only checks that it exits with 0), and again with `RUST_BACKTRACE=1`

Without the variables set it prints:

```text
error: syntax error on line 2
(set RUST_BACKTRACE=1 to capture a backtrace)
forced capture: Captured
```

With `RUST_BACKTRACE=1` the second line is replaced by `backtrace:` and numbered frames starting at `ParseError::new`, then `parse`, then `main`. Frame names, line numbers and depth vary by platform, build profile and toolchain, so never put a backtrace in expected test output.

The rules, from the [`Backtrace` docs](https://doc.rust-lang.org/std/backtrace/struct.Backtrace.html):

- `capture()` captures only if `RUST_LIB_BACKTRACE` is set to anything but `0`. If that variable is not set, `RUST_BACKTRACE` is consulted the same way. If neither is set, `capture()` returns a disabled backtrace, which is cheap. The lookup happens once per process and is cached, so setting the variable from inside the program after the first capture has no effect.
- `RUST_LIB_BACKTRACE` exists so you can have backtraces in errors without them in panics, or the reverse: panics read `RUST_BACKTRACE` only.
- `force_capture()` ignores the variables; `disabled()` never captures. `status()` tells you which you got: `Captured`, `Disabled` or `Unsupported`.
- Capturing walks the stack and is slow; symbol names are resolved lazily, the first time the backtrace is displayed.

On stable Rust a backtrace is just a field you expose through a method, as above. anyhow captures one automatically when the variables enable it. (A generic way for `Error` to provide a backtrace, `Error::provide`, is still unstable.)

### Panic or `Result`?

The basics gave the rule: return `Result` when a caller could handle the failure, panic when continuing would be a bug ([panic! vs Result](../../01-basics/08-errors/README.md#panic)). For API design, that becomes a policy:

- **Errors are for the environment, panics are for contract violations.** Bad input, missing files and timeouts are errors. A caller breaking a documented precondition (an index out of range, `slice::split_at` with `mid > len`, an empty slice where one is required) is a panic. Document such preconditions in a `# Panics` section.
- **Offer both forms when the precondition is easy to break.** Std does: `v[i]` and `v.get(i)`, `a + b` (which panics on overflow in debug builds) and `a.checked_add(b)`, `RefCell::borrow` and `try_borrow`, `Vec::reserve` and `try_reserve`.
- **A panic stops at a thread boundary, not at a function.** `JoinHandle::join` returns `Err` with the panic payload, so a worker pool can survive a bad job. Do not use `catch_unwind` as an exception mechanism: with `panic = "abort"` in the profile, there is no unwinding to catch.
- **Never let a panic unwind across an FFI boundary** into C; see [Unsafe and FFI](../../02-advanced/09-unsafe-ffi/README.md).

```rust
use std::thread;

fn average(xs: &[u32]) -> u32 {
    // A caller passing an empty slice is a bug in the caller: panic.
    assert!(!xs.is_empty(), "average of an empty slice");
    xs.iter().sum::<u32>() / xs.len() as u32
}

fn main() {
    let inputs: Vec<Vec<u32>> = vec![vec![2, 4, 6], vec![]];
    let handles: Vec<_> = inputs
        .into_iter()
        .map(|xs| thread::spawn(move || average(&xs)))
        .collect();

    // A panic ends only its own thread; join() turns it into an Err value.
    for (i, h) in handles.into_iter().enumerate() {
        match h.join() {
            Ok(avg) => println!("job {i}: {avg}"),
            Err(payload) => {
                let msg = payload
                    .downcast_ref::<&str>()
                    .copied()
                    .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
                    .unwrap_or("<non-string panic payload>");
                println!("job {i} panicked: {msg}");
            }
        }
    }
}
```

```text
job 0: 4
job 1 panicked: average of an empty slice
```

▶ Run: `cargo run -p patterns-11-errors --example s09_panic_at_thread_boundary` (the panic message of job 1 also appears on stderr)

**Quiz:** A panic payload is a `Box<dyn Any + Send>`. This one comes from `panic!("bad item {n}")`. What does the program print?

```rust
use std::panic;

fn main() {
    panic::set_hook(Box::new(|_| {})); // keep stderr quiet
    let n = 3;
    let payload = panic::catch_unwind(|| panic!("bad item {n}")).unwrap_err();
    println!("{:?}", payload.downcast_ref::<&str>());
}
```

- **A.** `Some("bad item 3")`
- **B.** `None`
- **C.** `Some("bad item {n}")`

<details>
<summary>Answer</summary>

**B.** `None`

Right. `panic!` with a plain literal carries a `&'static str`, but a message with formatting arguments is formatted into a `String`, so the payload's type is `String` and `downcast_ref::<&str>()` fails. Code that extracts panic messages tries both types, as the thread-boundary example does.

▶ Run: `cargo run -p patterns-11-errors --example quiz_s09_panic_payload_type`

</details>

<a id="s10"></a>

## Errors as values: collecting every error

`?` stops at the first error, and so does collecting into `Result<Vec<_>, _>`. That is right when later steps depend on earlier ones. For validation it is wrong: a user who submits a form with three mistakes wants to hear about all three, not one per submission.

Because errors are values, the fix is ordinary code: run every check, push failures into a `Vec`, and return `Err` with the whole list if it is not empty. Wrap the list in a type that implements `Error`, so it still works with `?` and `Box<dyn Error>` further up.

```rust
/// Every problem with the form, in field order.
#[derive(Debug, PartialEq)]
pub struct ValidationErrors(pub Vec<FieldError>);

pub fn validate(form: &OrderForm) -> Result<Order, ValidationErrors> {
    let mut errors = Vec::new();
    let mut fail = |field, message: &str| {
        errors.push(FieldError { field, message: message.to_string() })
    };

    if form.sku.is_empty() || !form.sku.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) {
        fail("sku", "must be uppercase letters and digits");
    }
    // Each check produces an Option, so later code can still run.
    let quantity = match form.quantity.parse::<u32>() {
        Ok(q @ 1..=100) => Some(q),
        Ok(_) => {
            fail("quantity", "must be between 1 and 100");
            None
        }
        Err(_) => {
            fail("quantity", "must be a whole number");
            None
        }
    };
    if !["DE", "FR", "PH", "US"].contains(&form.country) {
        fail("country", "is not a country we ship to");
    }

    match (errors.is_empty(), quantity) {
        (true, Some(quantity)) => Ok(Order {
            sku: form.sku.to_string(),
            quantity,
            country: form.country.to_string(),
        }),
        _ => Err(ValidationErrors(errors)),
    }
}
```

```text
ok: 3 x AB12 to PH
rejected: 3 problems: sku: must be uppercase letters and digits; quantity: must be between 1 and 100; country: is not a country we ship to
rejected: 1 problem: quantity: must be a whole number
```

▶ Run: `cargo run -p patterns-11-errors --example s10_collect_all_errors` (the example adds the form and order types, `FieldError { field, message }`, a `Display` that prints `3 problems: a: ...; b: ...`, and a `main` that validates three forms)

Points to notice:

- **Checks that produce a value return `Option`** (here `quantity`), so a failure is recorded and later checks still run. The final `match` builds the `Order` only when every check passed and every value exists.
- **A local closure (`fail`)** keeps each check to one line. It borrows `errors` mutably until its last use, which comes before `errors.is_empty()`.
- **Field order is deterministic,** which makes the output testable and stable for users.

The same pattern for line-oriented input, compared with the short-circuiting `collect` from the basics:

```rust
/// Parses every line; reports every bad line, not just the first.
fn parse_all(text: &str) -> Result<Vec<i64>, Vec<LineError>> {
    let mut values = Vec::new();
    let mut errors = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        match raw.trim().parse::<i64>() {
            Ok(v) => values.push(v),
            Err(source) => errors.push(LineError { line: i + 1, source }),
        }
    }
    if errors.is_empty() { Ok(values) } else { Err(errors) }
}

fn main() {
    // Short-circuiting: collect() into Result stops at the first Err.
    let first: Result<Vec<i64>, ParseIntError> =
        "1\nx\n3\n\n".lines().map(|l| l.trim().parse::<i64>()).collect();
    println!("collect: {first:?}");

    // Accumulating: every error, each with its line number.
    match parse_all("1\nx\n3\n\n") {
        Ok(v) => println!("all good: {v:?}"),
        Err(errors) => {
            for e in &errors {
                println!("line {}: {}", e.line, e.source);
            }
        }
    }
    println!("{:?}", parse_all("10\n-20\n"));
}
```

```text
collect: Err(ParseIntError { kind: InvalidDigit })
line 2: invalid digit found in string
line 4: cannot parse integer from empty string
Ok([10, -20])
```

▶ Run: `cargo run -p patterns-11-errors --example s10_parse_all_lines` (`LineError` is a struct with a `line` number and the `ParseIntError` as `source`)

Compilers work this way: rustc reports every error it can find in one run, not just the first. Parsers and config loaders often stop at the first syntax error (later lines may be meaningless) but collect all semantic errors.

**Quiz:** A validator that is meant to collect errors uses `?` for its first check. What does it print?

```rust
fn check_name(name: &str) -> Result<(), String> {
    if name.is_empty() { Err("name: is empty".into()) } else { Ok(()) }
}

fn check_age(age: u32) -> Result<(), String> {
    if age < 13 { Err("age: must be at least 13".into()) } else { Ok(()) }
}

fn validate(name: &str, age: u32) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    check_name(name).map_err(|e| vec![e])?;
    if let Err(e) = check_age(age) {
        errors.push(e);
    }
    if errors.is_empty() { Ok(()) } else { Err(errors) }
}

fn main() {
    println!("{:?}", validate("", 9));
}
```

- **A.** `Err(["name: is empty", "age: must be at least 13"])`
- **B.** `Err(["name: is empty"])`
- **C.** `Err(["age: must be at least 13"])`

<details>
<summary>Answer</summary>

**B.** `Err(["name: is empty"])`

Right. `?` returns from `validate` as soon as `check_name` fails, so the age is never checked. In an accumulating validator every check must push into the list instead: `if let Err(e) = check_name(name) { errors.push(e); }`.

▶ Run: `cargo run -p patterns-11-errors --example quiz_s10_question_mark_stops`

</details>

<a id="s11"></a>

## Exercises

Each exercise is a module (`ex1` to `ex5`) in [`src/exercises.rs`](src/exercises.rs), with the types and signatures already written and `todo!()` where your code goes. Check your work with `cargo test -p patterns-11-errors` (the tests are in [`tests/exercises.rs`](tests/exercises.rs)). The reference solutions are the same modules in [`src/solutions.rs`](src/solutions.rs); `cargo test -p patterns-11-errors --features solutions` runs the tests against them.

### 1. Walk a source chain [Warm-up]

Write three functions over `&(dyn Error + 'static)`: `chain_messages` returns the `Display` text of the error and of every error in its source chain, outermost first; `root_cause` returns the innermost error (the error itself if it has no source); `report` builds a multi-line report:

```text
error: starting server
caused by: loading `app.toml`
caused by: entity not found
```

<details>
<summary>Hint</summary>

`std::iter::successors(Some(e), |&e| e.source())` yields the chain; remember the `&e` pattern from section 4. For `root_cause`, a `while let Some(next) = cur.source()` loop with `cur` declared as `&'a (dyn Error + 'static)` keeps the lifetimes simple.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: excerpt of src/solutions.rs, which cargo xtask check compiles and tests -->
```rust
/// The `Display` text of `e` and of every error in its `source()` chain, outermost first.
pub fn chain_messages(e: &(dyn Error + 'static)) -> Vec<String> {
    std::iter::successors(Some(e), |&e| e.source())
        .map(|e| e.to_string())
        .collect()
}

/// A multi-line report: `error: <outer>`, then one `caused by: <inner>` line per source.
pub fn report(e: &(dyn Error + 'static)) -> String {
    let mut out = String::new();
    for (i, msg) in chain_messages(e).iter().enumerate() {
        if i == 0 {
            out += "error: ";
        } else {
            out += "\ncaused by: ";
        }
        out += msg;
    }
    out
}
```

This is module `ex1` in [`src/solutions.rs`](src/solutions.rs) without `root_cause`, which is the `while let` loop of the hint.

Because the test's root error is a real `io::Error`, the returned `&dyn Error` can be downcast back to `io::Error`: the `'static` bound in the signature is what makes that possible.

</details>

### 2. An opaque ConfigError [Easy-medium]

`parse_settings` parses `key = value` lines into `Vec<(String, u32)>`, skipping blank lines and `#` comments and trimming keys and values. Its error type `ConfigError` is opaque: a struct holding one private `Box<Inner>`, with a public `#[non_exhaustive]` `ConfigErrorKind` (`Syntax`, `BadValue`, `Duplicate`). The types and the private constructor are given. Write the accessors `kind()`, `line()` (1-based) and `key()` (the key for `BadValue` and `Duplicate`, `None` for `Syntax`), `Display` (``line 3: expected `key = value` ``, ``line 2: bad value for `port` ``, ``line 4: duplicate key `port` ``), `source()` (the `ParseIntError` for `BadValue`) and the parser. A line with no `=`, or an empty key, is a `Syntax` error.

<details>
<summary>Hint</summary>

Use `split_once('=')` with `let ... else` for the syntax check, and keep the pairs found so far to detect duplicates. In `source`, `self.inner.source.as_ref().map(|e| e as &(dyn Error + 'static))` converts `Option<&ParseIntError>` into the trait object type.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: excerpt of src/solutions.rs, which cargo xtask check compiles and tests -->
```rust
impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.inner
            .source
            .as_ref()
            .map(|e| e as &(dyn Error + 'static))
    }
}

/// Parses `key = value` lines. Blank lines and lines starting with `#` are skipped.
/// Keys and values are trimmed. Returns the pairs in order.
pub fn parse_settings(text: &str) -> Result<Vec<(String, u32)>, ConfigError> {
    let mut out: Vec<(String, u32)> = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, value)) = trimmed.split_once('=') else {
            return Err(ConfigError::new(ConfigErrorKind::Syntax, line, None, None));
        };
        let (key, value) = (key.trim(), value.trim());
        if key.is_empty() {
            return Err(ConfigError::new(ConfigErrorKind::Syntax, line, None, None));
        }
        if out.iter().any(|(k, _)| k == key) {
            return Err(ConfigError::new(
                ConfigErrorKind::Duplicate,
                line,
                Some(key),
                None,
            ));
        }
        let n = value.parse::<u32>().map_err(|e| {
            ConfigError::new(ConfigErrorKind::BadValue, line, Some(key), Some(e))
        })?;
        out.push((key.to_string(), n));
    }
    Ok(out)
}
```

This is the core of module `ex2` in [`src/solutions.rs`](src/solutions.rs); the accessors are one line each (`self.inner.kind`, `self.inner.line`, `self.inner.key.as_deref()`), and `Display` is a `match` on the kind.

The error is one pointer wide (a test checks that), and every detail a caller needs is reachable through `kind()`, `line()`, `key()` and `source()`. Adding, say, a column number later is a minor release: one more private field and one more accessor.

</details>

### 3. A context wrapper that keeps the type [Medium]

`Box<dyn Error>` and anyhow add context but erase the error's type, so callers must downcast. Write the other trade-off: a generic `WithContext<E>` that holds a context message and the original `E`. Implement the accessors (`context()`, `inner()`, `into_inner()`), `Display` (the context only), `Error` with `source()` returning the inner error, and an extension trait `ResultExt` with `context(msg)` and a lazy `with_context(|| ...)` for every `Result<T, E>`. Contexts must nest: `open(p).context("a").context("b")` has type `Result<_, WithContext<WithContext<io::Error>>>`, and `inner().inner().kind()` still works without any downcast.

<details>
<summary>Hint</summary>

Both trait methods are one `map_err` each. `Display` needs no bound on `E`; `Error` needs `E: Error + 'static` so that `&self.source` coerces to `&(dyn Error + 'static)`.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: excerpt of src/solutions.rs, which cargo xtask check compiles and tests -->
```rust
impl<E> fmt::Display for WithContext<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.context)
    }
}

impl<E: Error + 'static> Error for WithContext<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

impl<T, E> ResultExt<T, E> for Result<T, E> {
    fn context(self, msg: impl Into<String>) -> Result<T, WithContext<E>> {
        self.map_err(|source| WithContext {
            context: msg.into(),
            source,
        })
    }

    fn with_context<F: FnOnce() -> String>(self, f: F) -> Result<T, WithContext<E>> {
        self.map_err(|source| WithContext {
            context: f(),
            source,
        })
    }
}
```

This is the core of module `ex3` in [`src/solutions.rs`](src/solutions.rs); the accessors return `&self.context`, `&self.source` and `self.source`.

The price of keeping the type is that it grows with every layer, and a function that adds context changes its signature. That suits library internals, where a caller matches on the inner error; anyhow's erased type suits application code, where nobody matches.

</details>

### 4. Collect every validation error [Harder]

Write `validate(&SignupForm) -> Result<User, ValidationErrors>` that runs every rule and returns all problems in field order, at most one per field (the first rule it breaks), plus `Display` for `ValidationErrors` (`1 problem: age: must be at least 13`, or `2 problems: ...; ...` with `; ` between entries). The rules and exact messages are in the doc comment of `validate` in [`src/exercises.rs`](src/exercises.rs): username 3 to 16 characters of ASCII letters, digits and `_`; age (trimmed) parses as `u8` and is at least 13; email has exactly one `@` with text on both sides; password has at least 8 characters including a digit.

<details>
<summary>Hint</summary>

Write one small `check_*` function per field returning `Result<_, &'static str>`; inside each, `?` is fine, because a field reports only its first problem. Then in `validate`, record each check's `Err` instead of returning it. `check_age` returns the parsed `u8`, which you keep for building the `User`.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: excerpt of src/solutions.rs, which cargo xtask check compiles and tests -->
```rust
fn check_age(s: &str) -> Result<u8, &'static str> {
    let age: u8 = s.trim().parse().map_err(|_| "must be a whole number")?;
    if age < 13 {
        return Err("must be at least 13");
    }
    Ok(age)
}

/// Runs every check and returns either the user or all the problems.
pub fn validate(form: &SignupForm) -> Result<User, ValidationErrors> {
    let mut errors = Vec::new();
    let mut note = |field: &'static str, r: Result<(), &'static str>| {
        if let Err(message) = r {
            errors.push(FieldError { field, message });
        }
    };
    note("username", check_username(form.username));
    let age = check_age(form.age);
    note("age", age.map(|_| ()));
    note("email", check_email(form.email));
    note("password", check_password(form.password));

    match age {
        Ok(age) if errors.is_empty() => Ok(User {
            username: form.username.to_string(),
            age,
            email: form.email.to_string(),
        }),
        _ => Err(ValidationErrors(errors)),
    }
}
```

This is the core of module `ex4` in [`src/solutions.rs`](src/solutions.rs); `check_username`, `check_email` and `check_password` follow the shape of `check_age`, and the `Display` impl is the same as in section 10.

Short-circuiting inside a field and accumulating across fields is the usual shape: a field's later rules are meaningless once an earlier one fails (no point checking an unparsable age against 13), but fields are independent of each other.

</details>

### 5. Exit codes and HTTP statuses [Hard]

Build the error handling of a small `sum` command. `CliError` has the variants `Usage(String)`, `NotFound(String)`, `Data { line, text }` and `Io(io::Error)`. Implement `Display` (`usage: sum <file>`, `no such file: data.txt`, ``line 3: `x` is not a number``, `I/O error`), `source()` (the `io::Error`), `exit_code()` (64, 66, 65, 74) and `http_status()` (400, 404, 422, 500). Then write `run(&["sum", path])`, which reads the file and adds up its lines (blank lines skipped, lines trimmed), mapping a missing file to `NotFound`, other I/O errors to `Io` and the first bad line to `Data`; any other arguments give `Usage("sum <file>")`. Finally implement `Termination` for `Outcome(Result<i64, CliError>)`: print the total to stdout and succeed, or print `error: {e}` to stderr and exit with `e.exit_code()`.

<details>
<summary>Hint</summary>

A slice pattern does the argument check: `let ["sum", path] = args else { ... };`. Map the I/O error with a `match` on `e.kind()` inside `map_err`, so `NotFound` keeps the path that `io::Error` does not carry. `ExitCode` implements `PartialEq`, which is how the tests compare what `report` returns.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: excerpt of src/solutions.rs, which cargo xtask check compiles and tests -->
```rust
/// `run(&["sum", path])` reads the file and adds up its lines (blank lines are skipped).
pub fn run(args: &[&str]) -> Result<i64, CliError> {
    let ["sum", path] = args else {
        return Err(CliError::Usage("sum <file>".to_string()));
    };
    let text = std::fs::read_to_string(path).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => CliError::NotFound(path.to_string()),
        _ => CliError::Io(e),
    })?;
    let mut total = 0i64;
    for (i, raw) in text.lines().enumerate() {
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }
        total += t.parse::<i64>().map_err(|_| CliError::Data {
            line: i + 1,
            text: t.to_string(),
        })?;
    }
    Ok(total)
}

impl Termination for Outcome {
    fn report(self) -> ExitCode {
        match self.0 {
            Ok(total) => {
                println!("{total}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::from(e.exit_code())
            }
        }
    }
}
```

This is the core of module `ex5` in [`src/solutions.rs`](src/solutions.rs); `Display`, `source()`, `exit_code()` and `http_status()` are one `match` each, like those of section 8.

The error type knows how to describe itself (`Display`), how serious it is for a shell (`exit_code`) and for a web client (`http_status`). The boundary (`Outcome::report`) is the only place that prints, so `run` stays testable: the tests call it directly and inspect the `Err` value.

</details>

<a id="s12"></a>

## Cheat sheet

- **Library vs application:** libraries return concrete types callers can match on; applications use a catch-all (`Box<dyn Error + Send + Sync>`, anyhow) and care about messages.
- **Granularity:** an error type should list only the failures its functions can produce. One per operation for precise APIs, one per module or crate for broad ones.
- **Variants:** typed data the caller can act on, the wrapped cause in a `source` field, nothing huge. Mark public error enums `#[non_exhaustive]`.
- **Opaque errors:** `pub struct Error { inner: Box<Inner> }` plus a `#[non_exhaustive] pub enum ErrorKind` and a `kind()` accessor, like `std::io::Error`. One pointer wide, free to change internally.
- **Chains:** `Display` is one layer, `source()` is the next. Walk with `successors(Some(e), |&e| e.source())`; print one line (`a: b: c`) or a "Caused by" list.
- **Layering:** `From` for lower-layer errors that mean one thing; `map_err` or a context trait for general errors like `io::Error`. `?` converts once, never transitively.
- **thiserror:** `#[error]` is `Display`, `#[source]` is `source()`, `#[from]` is `From` plus source, `transparent` forwards both `Display` and `source()` (to the inner error's source).
- **anyhow:** a box of any error that is not itself an `Error` (so a blanket `From` is legal), `.context()`, `anyhow!`, `bail!`, chain-printing `Debug`, chain-searching `downcast_ref`.
- **Downcasting:** `downcast_ref::<T>()` checks only the outermost concrete type; needs `'static`.
- **Boundaries:** `main -> ExitCode` or your own `Termination`; messages to stderr; map errors to exit codes and HTTP statuses in one method each; never leak internals in a public message; log the full chain. `process::exit` skips destructors.
- **Backtraces:** `Backtrace::capture()` in the error constructor; enabled by `RUST_LIB_BACKTRACE`, else `RUST_BACKTRACE` (read once, cached). Never in expected output.
- **Panics:** for contract violations, documented under `# Panics`; offer `try_`/`checked_`/`get` forms. Panics stop at `JoinHandle::join`; the payload is `&'static str` or `String`.
- **Collecting errors:** push every failure into a `Vec`, wrap it in a type implementing `Error`, never `?` across independent checks.

| Situation | Reach for | Why |
|---|---|---|
| Published library, small closed set of failures | Concrete enum, `#[non_exhaustive]` | Callers match; new variants are not breaking |
| Published library, failures will evolve | Opaque struct + `ErrorKind` + accessors | Representation stays private |
| Binary or top-level glue | `Box<dyn Error + Send + Sync>` or anyhow | Nobody matches; messages matter |
| Library internals that need context but keep types | Generic `WithContext<E>` (exercise 3) | No downcasting needed |
| Same lower error from different steps | `map_err` per call site, no `From` | `From` cannot know what the step was |
| Wrapper variant that adds nothing | `transparent` (forward `Display` and `source()`) | No duplicate layer in reports |
| CLI exit status | `ExitCode`, sysexits-style codes | Scripts can tell failures apart |
| HTTP handler | `status()` + `public_message()` + log the chain | Clients get a code, operators get details |
| Form or config validation | Accumulate into `Vec<Error>` | Report every problem at once |

**Quiz:** Your published crate exposes `pub enum Error { Io(std::io::Error), Parse(ParseError) }` (no attributes). For the next release you want to add a `Timeout` variant and wrap `Io` with the file path. Which change to the type, made now, would have let you do both in a minor release?

- **A.** Derive `Clone` and `PartialEq`
- **B.** Make it an opaque `pub struct Error` with a private repr and a `#[non_exhaustive] pub enum ErrorKind { Io, Parse }` behind a `kind()` accessor
- **C.** Implement `From<String> for Error` so new failures can be added as strings

<details>
<summary>Answer</summary>

**B.** Make it an opaque `pub struct Error` with a private repr and a `#[non_exhaustive] pub enum ErrorKind { Io, Parse }` behind a `kind()` accessor

Right. With the opaque struct, adding a `Timeout` kind is allowed by `#[non_exhaustive]`, and adding a path to the I/O case only touches private fields. `#[non_exhaustive]` on the original enum would cover the new variant but not the changed `Io` payload. Option C makes errors unmatchable, and option A is not even possible, since `io::Error` implements neither `Clone` nor `PartialEq`.

</details>

---

Further reading: [The Book: Recoverable errors with Result](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html) · [The Book: To panic! or not to panic!](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html) · [std::error::Error](https://doc.rust-lang.org/std/error/trait.Error.html) · [std::io::Error](https://doc.rust-lang.org/std/io/struct.Error.html) · [std::process::Termination](https://doc.rust-lang.org/std/process/trait.Termination.html) · [std::process::ExitCode](https://doc.rust-lang.org/std/process/struct.ExitCode.html) · [std::backtrace::Backtrace](https://doc.rust-lang.org/std/backtrace/struct.Backtrace.html) · [Reference: the non_exhaustive attribute](https://doc.rust-lang.org/reference/attributes/type_system.html#the-non_exhaustive-attribute) · [Rust API Guidelines: C-GOOD-ERR](https://rust-lang.github.io/api-guidelines/interoperability.html#error-types-are-meaningful-and-well-behaved-c-good-err) · [Cargo SemVer compatibility](https://doc.rust-lang.org/cargo/reference/semver.html) · [thiserror](https://docs.rs/thiserror) · [anyhow](https://docs.rs/anyhow)

[Back to the Rust Design Patterns overview](../README.md) · [Next: Arenas and index-based graphs](../12-arena/README.md)
