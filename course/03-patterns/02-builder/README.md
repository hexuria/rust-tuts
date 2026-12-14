*Rust Design Patterns · Deep dive 2 of 10*

# Builder

Rust has no named arguments, no default arguments and no overloading, so any type with more than a handful of knobs needs some other way to be configured. The builder is the community's answer, and std uses it in several places. This page covers the two builder shapes (owned and borrowed) and the borrow-checker consequences of each, required versus optional fields, validation, setter ergonomics and their compile-time cost, the plain-struct alternative, the builders in std, fixture builders for tests, and the limits that the next page (typestate) removes. Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This lesson is a Cargo package, `patterns-02-builder`, in this directory:

- `examples/`: every code block that compiles is a runnable example, named after its section (`s02_owned_builder.rs`). Run one with `cargo run -p patterns-02-builder --example <name>`. Examples with deterministic output carry an `// expect-stdout:` block that the checker compares with the real output.
- `snippets/`: every block that is meant to fail to compile (or to warn) is a standalone file whose header names the error code rustc must report. Try one with `rustc --edition 2024 snippets/<name>.rs`.
- `src/exercises.rs`: the four exercises of section 9, with `todo!()` bodies. Run `cargo test -p patterns-02-builder`; reference solutions are in `src/solutions.rs` (`cargo test -p patterns-02-builder --features solutions`).
- `cargo xtask check course/03-patterns/02-builder` (from the repository root) checks all of the above.

Each code block is followed by a ▶ line naming the file behind it. For quizzes, that line sits inside the answer so it does not give the answer away.

**Sections:** [1 · Why builders](#s1) · [2 · Owned vs borrowed](#s2) · [3 · Required, optional, validation](#s3) · [4 · Ergonomic setters](#s4) · [5 · Config structs + Default](#s5) · [6 · Builders in std](#s6) · [7 · Fixtures and reuse](#s7) · [8 · Limits and typestate preview](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## Why Rust needs builders

In Python you would write `Request(url, timeout=5, retries=3)`. In C++ or Java you would overload the constructor. Rust gives you neither: a function has exactly one signature, every argument is positional, and every argument must be passed. All inherent associated functions of a type share one namespace, so two functions called `new` are simply a conflict.

The first thing people try is a family of constructors, one per combination of options. This is the **telescoping constructor** anti-pattern:

```rust
#![allow(dead_code)]
use std::time::Duration;

struct Request {
    url: String,
    timeout: Option<Duration>,
    retries: u32,
    follow_redirects: bool,
}

impl Request {
    fn new(url: &str) -> Self {
        Self::with_all(url, None, 0, true)
    }
    fn with_timeout(url: &str, t: Duration) -> Self {
        Self::with_all(url, Some(t), 0, true)
    }
    fn with_timeout_and_retries(url: &str, t: Duration, retries: u32) -> Self {
        Self::with_all(url, Some(t), retries, true)
    }
    // with_retries, with_redirects, with_retries_and_redirects, ...
    // three optional knobs already means 2^3 = 8 combinations.
    fn with_all(url: &str, timeout: Option<Duration>, retries: u32, follow_redirects: bool) -> Self {
        Request { url: url.to_string(), timeout, retries, follow_redirects }
    }
}

fn main() {
    // What do None, 3 and false mean? You have to go and read with_all.
    let r = Request::with_all("https://example.com", None, 3, false);
    println!("{} {:?} {} {}", r.url, r.timeout, r.retries, r.follow_redirects);
}
```

▶ Run: `cargo run -p patterns-02-builder --example s01_telescoping_constructors`

```text
https://example.com None 3 false
```

Three problems show up at once. The number of constructors grows exponentially with the number of options. The call sites are unreadable (`None, 3, false`). And adding an option later means either another constructor or a breaking change to `with_all`. Positional arguments of the same type are also a correctness hazard, because the compiler cannot tell them apart:

**Quiz:** The caller wants an editor window 800 wide and 600 tall, not resizable, with decorations. What happens?

```rust
fn window(title: &str, width: u32, height: u32, resizable: bool, decorated: bool) -> String {
    format!("{title}: {width}x{height} resizable={resizable} decorated={decorated}")
}

fn main() {
    println!("{}", window("Editor", 600, 800, true, false));
}
```

- **A.** Compile error: the arguments are in the wrong order
- **B.** It prints `Editor: 600x800 resizable=true decorated=false`
- **C.** It prints `Editor: 800x600 resizable=false decorated=true`

<details>
<summary>Answer</summary>

**B.** It prints `Editor: 600x800 resizable=true decorated=false`

Right. Both pairs have the same type, so swapping them type-checks. A builder (`.size(800, 600).resizable(false)`) or a newtype per argument (previous page) makes the call site say what it means.

▶ Run: `cargo run -p patterns-02-builder --example s01_quiz_swapped_positional_args`

</details>

### What a builder is

A builder is a separate value that collects configuration through named methods and then produces the target with one terminal call. It gives you named arguments (the method names), default arguments (whatever you do not call keeps its default), and a place to validate before the real object exists. The Rust API Guidelines list it as [C-BUILDER](https://rust-lang.github.io/api-guidelines/type-safety.html#c-builder). The shape is always the same:

- a constructor for the builder, usually taking the required inputs: `RequestBuilder::new(url)`;
- one setter per optional knob, returning the builder so calls chain;
- a terminal method (`build`, `spawn`, `open`, `finish`) that produces the result, possibly as a `Result`.

The design decisions that matter are all about ownership: whether setters take `self` or `&mut self`, and whether the terminal method consumes the builder. That is the next section.

**Quiz:** Can you give a type two constructors that differ only in their parameter lists?

```rust
#![allow(dead_code)]
struct Window;

impl Window {
    fn new(_title: &str) -> Self { Window }
    fn new(_title: &str, _w: u32, _h: u32) -> Self { Window }
}

fn main() {}
```

- **A.** Yes, Rust picks the overload by argument count
- **B.** No, error E0592: duplicate definitions with name `new`
- **C.** It compiles, but only the last definition is callable

<details>
<summary>Answer</summary>

**B.** No, error E0592: duplicate definitions with name `new`

Right. Inherent associated items share one namespace per type. Overloading in Rust only exists through traits (a generic parameter bounded by a trait), which is what `impl Into<String>` setters exploit in section 4.

▶ Must fail with E0592: [snippets/s01_quiz_no_overloading.rs](snippets/s01_quiz_no_overloading.rs)

</details>

<a id="s2"></a>

## Owned vs borrowed builders

There are two ways to write a chaining setter, and they behave very differently once you leave the happy path of one long chain.

### Owned (by value): `fn x(mut self, ..) -> Self`

Each setter takes the builder by value, modifies it and hands it back. The chain moves one value through every call. The terminal method usually takes `self` too, so fields can be moved into the target without cloning.

```rust
use std::time::Duration;

#[derive(Debug)]
pub struct Request {
    url: String,
    headers: Vec<(String, String)>,
    timeout: Option<Duration>,
    retries: u32,
}

#[derive(Debug, Clone)]
pub struct RequestBuilder {
    url: String,
    headers: Vec<(String, String)>,
    timeout: Option<Duration>,
    retries: u32,
}

impl RequestBuilder {
    pub fn new(url: &str) -> Self {
        RequestBuilder { url: url.to_string(), headers: Vec::new(), timeout: None, retries: 0 }
    }
    pub fn header(mut self, k: &str, v: &str) -> Self {
        self.headers.push((k.to_string(), v.to_string()));
        self
    }
    pub fn timeout(mut self, t: Duration) -> Self {
        self.timeout = Some(t);
        self
    }
    pub fn retries(mut self, n: u32) -> Self {
        self.retries = n;
        self
    }
    pub fn build(self) -> Request {
        // fields move out: no clones
        Request { url: self.url, headers: self.headers, timeout: self.timeout, retries: self.retries }
    }
}

fn main() {
    let auth: Option<&str> = Some("Bearer abc");
    let verbose = false;

    let mut b = RequestBuilder::new("https://example.com/api")
        .header("Accept", "application/json")
        .retries(3);
    if let Some(token) = auth {
        b = b.header("Authorization", token); // reassign: the setter consumed b
    }
    if verbose {
        b = b.header("X-Debug", "1");
    }
    let req = b.timeout(Duration::from_secs(5)).build();
    println!("{} headers, retries={}, timeout={:?}", req.headers.len(), req.retries, req.timeout);

    // Loops: fold threads the builder through each iteration.
    let extra = [("X-A", "1"), ("X-B", "2")];
    let req2 = extra
        .iter()
        .fold(RequestBuilder::new("https://example.com"), |b, (k, v)| b.header(k, v))
        .build();
    println!("{:?}", req2.headers);
    println!("{}", req2.url);
}
```

▶ Run: `cargo run -p patterns-02-builder --example s02_owned_builder`

```text
2 headers, retries=3, timeout=Some(5s)
[("X-A", "1"), ("X-B", "2")]
https://example.com
```

One-shot chains read beautifully. Conditional configuration costs a `let mut b` and a reassignment `b = b.header(..)` per branch, which is a little noisy but completely explicit. Some codebases add a helper such as `fn apply_if(self, cond: bool, f: impl FnOnce(Self) -> Self) -> Self` to keep chains unbroken.

**Quiz:** Someone forgets that the setters take `self`. What happens?

```rust
#[derive(Debug, Default)]
struct Builder { retries: u32 }

impl Builder {
    fn retries(mut self, n: u32) -> Self { self.retries = n; self }
    fn build(self) -> u32 { self.retries }
}

fn main() {
    let b = Builder::default();
    b.retries(3);
    println!("{}", b.build());
}
```

- **A.** It prints 3
- **B.** It prints 0, the setter's result was thrown away
- **C.** Compile error E0382: use of moved value `b`

<details>
<summary>Answer</summary>

**C.** Compile error E0382: use of moved value `b`

Right. `b.retries(3)` moves `b` into the method and drops the returned builder. Using `b` afterwards is a use after move. rustc even adds a note that `Builder::retries` takes ownership of the receiver. The fix is `let b = b.retries(3);`.

▶ Must fail with E0382: [snippets/s02_quiz_forgot_reassign.rs](snippets/s02_quiz_forgot_reassign.rs)

</details>

### Borrowed: `fn x(&mut self, ..) -> &mut Self`

Each setter mutates in place and returns the same mutable borrow. Conditional configuration needs no reassignment, and the builder survives its terminal call when that call takes `&self` or `&mut self`, so you can build several values from one builder.

```rust
use std::time::Duration;

#[derive(Debug)]
pub struct Request {
    url: String,
    headers: Vec<(String, String)>,
    timeout: Option<Duration>,
}

pub struct RequestBuilder {
    url: String,
    headers: Vec<(String, String)>,
    timeout: Option<Duration>,
}

impl RequestBuilder {
    pub fn new(url: &str) -> Self {
        RequestBuilder { url: url.to_string(), headers: Vec::new(), timeout: None }
    }
    pub fn header(&mut self, k: &str, v: &str) -> &mut Self {
        self.headers.push((k.to_string(), v.to_string()));
        self
    }
    pub fn timeout(&mut self, t: Duration) -> &mut Self {
        self.timeout = Some(t);
        self
    }
    // Only &self is available, so every field is cloned.
    pub fn build(&self) -> Request {
        Request { url: self.url.clone(), headers: self.headers.clone(), timeout: self.timeout }
    }
}

fn main() {
    // One expression: fine, the temporary lives until the end of the statement.
    let quick = RequestBuilder::new("https://a.example").header("Accept", "*/*").build();
    println!("{:?}", quick.headers);

    // Conditional and loop configuration: no reassignment needed.
    let auth = Some("Bearer abc");
    let mut b = RequestBuilder::new("https://b.example");
    if let Some(t) = auth {
        b.header("Authorization", t);
    }
    for (k, v) in [("X-A", "1"), ("X-B", "2")] {
        b.header(k, v);
    }
    let first = b.build();
    let second = b.timeout(Duration::from_millis(250)).build(); // reuse the builder
    println!("{} {:?}", first.headers.len(), first.timeout);
    println!("{} {:?} {}", second.headers.len(), second.timeout, second.url);
}
```

▶ Run: `cargo run -p patterns-02-builder --example s02_borrowed_builder`

```text
[("Accept", "*/*")]
3 None
3 Some(250ms) https://b.example
```

The price shows up when you try to keep the result of a chain that starts with a temporary. `RequestBuilder::new(..)` creates a temporary, `.header(..)` returns a `&mut` into it, and the temporary is dropped at the semicolon:

```rust
struct RequestBuilder { headers: Vec<String>, retries: u32 }

impl RequestBuilder {
    fn new() -> Self { RequestBuilder { headers: Vec::new(), retries: 0 } }
    fn header(&mut self, h: &str) -> &mut Self { self.headers.push(h.to_string()); self }
    fn retries(&mut self, n: u32) -> &mut Self { self.retries = n; self }
}

fn main() {
    let b = RequestBuilder::new().header("Accept: */*");
    b.retries(3);
    println!("{} {}", b.headers.len(), b.retries);
}
```

▶ Must fail with E0716: [snippets/s02_borrowed_chain_temporary.rs](snippets/s02_borrowed_chain_temporary.rs)

```text
error[E0716]: temporary value dropped while borrowed
  --> src/main.rs:10:13
   |
10 |     let b = RequestBuilder::new().header("Accept: */*");
   |             ^^^^^^^^^^^^^^^^^^^^^                      - temporary value is freed at the end of this statement
   |             |
   |             creates a temporary value which is freed while still in use
11 |     b.retries(3);
   |     - borrow later used here
   |
help: consider using a `let` binding to create a longer lived value
```

The fix is exactly what the help says: bind the builder first (`let mut b = RequestBuilder::new(); b.header(..);`). With a borrowed builder, *the builder itself* must live in a variable whenever the chain spans more than one statement. With an owned builder, the chain result *is* the builder, so `let b = Builder::new().header(..);` just works.

**Quiz:** Same borrowed `RequestBuilder` as above (with `build(&self)`), but now the whole chain is one statement. What happens?

```rust
#![allow(dead_code)]
#[derive(Debug)]
struct Request { headers: Vec<String>, retries: u32 }
struct RequestBuilder { headers: Vec<String>, retries: u32 }

impl RequestBuilder {
    fn new() -> Self { RequestBuilder { headers: Vec::new(), retries: 0 } }
    fn header(&mut self, h: &str) -> &mut Self { self.headers.push(h.to_string()); self }
    fn retries(&mut self, n: u32) -> &mut Self { self.retries = n; self }
    fn build(&self) -> Request { Request { headers: self.headers.clone(), retries: self.retries } }
}

fn main() {
    let r = RequestBuilder::new().header("Accept: */*").retries(3).build();
    println!("{r:?}");
}
```

- **A.** Error E0716, same as before
- **B.** It prints `Request { headers: ["Accept: */*"], retries: 3 }`
- **C.** Error E0507: cannot move out of a mutable reference

<details>
<summary>Answer</summary>

**B.** It prints `Request { headers: ["Accept: */*"], retries: 3 }`

Right. The temporary lives until the end of the full statement, and `build(&self)` returns an owned `Request` that borrows nothing, so nothing outlives the temporary. This is why `Command::new("ls").arg("-l").output()` works in one line.

▶ Run: `cargo run -p patterns-02-builder --example s02_quiz_borrowed_one_statement`

</details>

### The `Copy` trap and `#[must_use]`

The borrow checker caught the forgotten reassignment in the first quiz only because the builder moved. Small option structs are often `#[derive(Clone, Copy)]`, and then the mistake is silent:

**Quiz:** What does this print?

```rust
#[derive(Debug, Clone, Copy, Default)]
struct Opts { verbose: bool, level: u8 }

impl Opts {
    fn verbose(mut self, v: bool) -> Self { self.verbose = v; self }
    fn level(mut self, l: u8) -> Self { self.level = l; self }
}

fn main() {
    let o = Opts::default().level(2);
    if o.level > 1 {
        o.verbose(true);
    }
    println!("{o:?}");
}
```

- **A.** `Opts { verbose: true, level: 2 }`
- **B.** `Opts { verbose: false, level: 2 }`
- **C.** Compile error E0382

<details>
<summary>Answer</summary>

**B.** `Opts { verbose: false, level: 2 }`

Right. `o.verbose(true)` copies `o`, sets the flag on the copy and drops it. No error, no warning. Either do not derive `Copy` on builders, or mark the setters `#[must_use]`.

▶ Run: `cargo run -p patterns-02-builder --example s02_quiz_copy_builder_silent`

</details>

Putting `#[must_use]` on owned setters turns the silent bug into a warning. Many crates put it on the builder type itself instead (`#[must_use]` on a struct makes rustc warn whenever a value of that type is discarded, whichever function produced it):

```rust
#[derive(Debug, Clone, Copy, Default)]
struct Opts { verbose: bool }

impl Opts {
    #[must_use]
    fn verbose(mut self, v: bool) -> Self { self.verbose = v; self }
}

fn main() {
    let o = Opts::default();
    o.verbose(true);
    println!("{o:?}");
}
```

▶ Compiles with a warning: [snippets/s02_must_use_setter.rs](snippets/s02_must_use_setter.rs)

```text
warning: unused return value of `Opts::verbose` that must be used
  --> src/main.rs:11:5
   |
11 |     o.verbose(true);
   |     ^^^^^^^^^^^^^^^
```

| Aspect | Owned `(mut self) -> Self` | Borrowed `(&mut self) -> &mut Self` |
|---|---|---|
| One-line chain | Yes | Yes, if the terminal returns an owned value |
| Bind chain result, continue later | Yes | No (E0716); bind the builder first |
| Conditional config | `b = b.x(..)` per branch | `b.x(..);` in place |
| Terminal method | `build(self)`: moves fields, zero clones | `build(&self)`: clones, but reusable |
| Forgotten result | E0382 (unless `Copy`) | Not possible |
| In std | `thread::Builder` | `Command`, `OpenOptions`, `DebugStruct` |

> The API Guidelines call the borrowed form a non-consuming builder and prefer it whenever the terminal method does not need ownership of the configuration (it only reads it to perform an action, like spawning a process). The consuming (owned) form is for when building needs to take the collected data. Both are idiomatic; pick one per builder and be consistent.

<a id="s3"></a>

## Required vs optional fields, and validation

A builder has to answer three questions: which inputs are mandatory, what the optional ones default to, and what happens when the combination is invalid.

- **Required inputs go into the builder's constructor.** `RequestBuilder::new(url)` cannot be called without a URL, so "forgot the URL" is a compile error. Keep this to one to three arguments of distinct types, or you are back to telescoping.
- **Optional inputs are `Option<T>` in the builder**, resolved to defaults in `build`. Keeping them as `Option` preserves the difference between "unset" and "explicitly set to the default value", which matters when defaults depend on other fields or come from the environment.
- **Cross-field rules live in `build() -> Result<T, BuildError>`.** Individual setters stay infallible so the chain stays clean, and every error is reported in one place.

```rust
use std::fmt;
use std::time::Duration;

#[derive(Debug)]
pub struct Request {
    url: String,
    timeout: Duration,
    retries: u32,
}

#[derive(Debug, PartialEq)]
pub enum BuildError {
    MissingScheme(String),
    RetriesWithoutTimeout,
    ZeroTimeout,
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::MissingScheme(u) => write!(f, "url {u:?} must start with http:// or https://"),
            BuildError::RetriesWithoutTimeout => write!(f, "retries need an explicit timeout"),
            BuildError::ZeroTimeout => write!(f, "timeout must be non-zero"),
        }
    }
}

impl std::error::Error for BuildError {}

#[derive(Debug, Default)]
pub struct RequestBuilder {
    url: String,
    timeout: Option<Duration>, // None = "not set", not "zero"
    retries: Option<u32>,
}

impl RequestBuilder {
    pub fn new(url: impl Into<String>) -> Self {
        RequestBuilder { url: url.into(), ..Default::default() }
    }
    pub fn timeout(mut self, t: Duration) -> Self {
        self.timeout = Some(t);
        self
    }
    pub fn retries(mut self, n: u32) -> Self {
        self.retries = Some(n);
        self
    }
    pub fn build(self) -> Result<Request, BuildError> {
        if !(self.url.starts_with("http://") || self.url.starts_with("https://")) {
            return Err(BuildError::MissingScheme(self.url));
        }
        if self.timeout == Some(Duration::ZERO) {
            return Err(BuildError::ZeroTimeout);
        }
        if self.retries.is_some_and(|n| n > 0) && self.timeout.is_none() {
            return Err(BuildError::RetriesWithoutTimeout);
        }
        Ok(Request {
            url: self.url,
            timeout: self.timeout.unwrap_or(Duration::from_secs(30)),
            retries: self.retries.unwrap_or(0),
        })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ok = RequestBuilder::new("https://example.com").retries(2).timeout(Duration::from_secs(1)).build()?;
    println!("{} {:?} {}", ok.url, ok.timeout, ok.retries);

    let defaults = RequestBuilder::new("http://localhost").build()?;
    println!("{:?} {}", defaults.timeout, defaults.retries);

    for bad in [
        RequestBuilder::new("example.com"),
        RequestBuilder::new("https://x").retries(3),
        RequestBuilder::new("https://x").timeout(Duration::ZERO),
    ] {
        match bad.build() {
            Ok(r) => println!("unexpected: {r:?}"),
            Err(e) => println!("error: {e}"),
        }
    }
    Ok(())
}
```

▶ Run: `cargo run -p patterns-02-builder --example s03_validating_build`

```text
https://example.com 1s 2
30s 0
error: url "example.com" must start with http:// or https://
error: retries need an explicit timeout
error: timeout must be non-zero
```

Design notes:

- Give `BuildError` real variants and implement `Display` and `std::error::Error`, so `?` converts it into `Box<dyn Error>`, `anyhow::Error` or your own error enum. A `String` error is easy to write and hard to match on.
- Return the offending data in the error (`MissingScheme(self.url)`) where it helps. `build(self)` owns the fields, so this costs nothing.
- Fallible setters (`fn port(self, p: u16) -> Result<Self, E>`) are possible and work with `?` inside a function, but every call site then needs `?` after each step. Prefer collecting and validating in `build` unless a setter's input is meaningless on its own (for example a string that must parse).
- If a combination is impossible rather than merely invalid, consider an enum instead of two fields. `retries` and `timeout` above could become `RetryPolicy::None | RetryPolicy::Fixed { n, timeout }`, and one error variant disappears.

**Quiz:** Using the `RequestBuilder` above, what does this print?

```rust
use std::time::Duration;

#[derive(Default)]
struct RequestBuilder { url: String, timeout: Option<Duration>, retries: Option<u32> }

impl RequestBuilder {
    fn new(url: &str) -> Self { RequestBuilder { url: url.into(), ..Default::default() } }
    fn timeout(mut self, t: Duration) -> Self { self.timeout = Some(t); self }
    fn retries(mut self, n: u32) -> Self { self.retries = Some(n); self }
    fn build(self) -> Result<(String, Duration, u32), &'static str> {
        if self.retries.is_some_and(|n| n > 0) && self.timeout.is_none() {
            return Err("retries need an explicit timeout");
        }
        Ok((self.url, self.timeout.unwrap_or(Duration::from_secs(30)), self.retries.unwrap_or(0)))
    }
}

fn main() {
    let a = RequestBuilder::new("https://a").retries(0).build();
    let b = RequestBuilder::new("https://b").retries(1).timeout(Duration::from_secs(2)).retries(0).build();
    println!("{a:?}");
    println!("{b:?}");
}
```

- **A.** `Ok(("https://a", 30s, 0))` then `Ok(("https://b", 2s, 0))`
- **B.** `Err("retries need an explicit timeout")` then `Ok(("https://b", 2s, 0))`
- **C.** `Ok(("https://a", 30s, 0))` then `Ok(("https://b", 2s, 1))`

<details>
<summary>Answer</summary>

**A.** `Ok(("https://a", 30s, 0))` then `Ok(("https://b", 2s, 0))`

Right. `retries(0)` is set but not greater than zero, so the rule does not fire and the default timeout applies. For `b`, the last setter call wins: retries ends up 0 and the explicit 2s timeout is kept. Builders are "last write wins" unless you design them otherwise.

▶ Run: `cargo run -p patterns-02-builder --example s03_quiz_last_write_wins`

</details>

**Quiz:** A `PgConnection` always needs a host and has an optional port (default 5432), user, and TLS mode. What is the best builder design?

- **A.** `PgBuilder::default()` with `host: Option<String>`, and `build()` returns `Err(MissingHost)` if unset
- **B.** `PgBuilder::new(host)`, optional setters, `build()` validates the rest
- **C.** `PgBuilder::default()` where host defaults to `""`, and the connection fails later

<details>
<summary>Answer</summary>

**B.** `PgBuilder::new(host)`, optional setters, `build()` validates the rest

Right. A single required input of an obvious type belongs in the builder's constructor, where forgetting it is a compile error. Runtime checks are for things the type system cannot express cheaply. (Several required inputs push you toward typestate, next page.)

</details>

<a id="s4"></a>

## Ergonomic setters

A setter that takes `&str` forces a copy even when the caller already has a `String` to give away. A setter that takes `String` forces `.to_string()` at every literal call site. Trait-bounded generics give you both, and they are the trait-based "overloading" Rust does have.

```rust
#![allow(dead_code)]
use std::path::PathBuf;

#[derive(Debug, Default)]
struct Job {
    name: String,
    args: Vec<String>,
    workdir: Option<PathBuf>,
    nice: Option<i8>,
}

struct JobBuilder {
    job: Job, // the builder can simply wrap the target when there is nothing to validate
}

impl JobBuilder {
    fn new(name: impl Into<String>) -> Self {
        JobBuilder { job: Job { name: name.into(), ..Default::default() } }
    }
    // Any iterable of anything string-like.
    fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.job.args.extend(args.into_iter().map(Into::into));
        self
    }
    // Into<PathBuf>: an owned PathBuf or String moves in without copying.
    fn workdir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.job.workdir = Some(dir.into());
        self
    }
    // Into<Option<T>>: accepts both 5 and None.
    fn nice(mut self, n: impl Into<Option<i8>>) -> Self {
        self.job.nice = n.into();
        self
    }
    fn build(self) -> Job {
        self.job
    }
}

fn main() {
    let owned = String::from("backup");
    let a = JobBuilder::new(owned).args(["-v", "--fast"]).workdir("/srv").build();
    let b = JobBuilder::new("cleanup")
        .args(vec![String::from("--all")])
        .workdir(PathBuf::from("/tmp"))
        .nice(5)
        .build();
    let c = JobBuilder::new('x').args(std::env::args().skip(100)).nice(None).build();
    println!("{a:?}");
    println!("{b:?}");
    println!("{c:?}");
}
```

▶ Run: `cargo run -p patterns-02-builder --example s04_into_setters`

```text
Job { name: "backup", args: ["-v", "--fast"], workdir: Some("/srv"), nice: None }
Job { name: "cleanup", args: ["--all"], workdir: Some("/tmp"), nice: Some(5) }
Job { name: "x", args: [], workdir: None, nice: None }
```

Which bound to choose:

- `impl Into<String>` when you *store* a string. `&str`, `String`, `&String`, `Box<str>`, `Cow<str>` and even `char` all convert.
- `impl Into<PathBuf>` when you store a path; `impl AsRef<Path>` when you only *read* it during the call (that is why `std::fs::read` takes `AsRef<Path>`). Storing via `AsRef<Path>` means `p.as_ref().to_path_buf()`, which copies even when the caller handed you an owned `PathBuf`.
- `IntoIterator<Item = impl Into<String>>` (or the two-parameter `where` form above) for collections: arrays, vectors, iterators and slices of references all work.
- `impl Into<Option<T>>` lets callers write `.nice(5)` and `.nice(None)`. It is convenient but makes the signature less obvious in docs; some teams prefer a separate `clear_nice()`.

**Quiz:** With `fn name(mut self, n: impl Into<String>) -> Self`, what happens on `.name(42)`?

```rust
#[derive(Debug, Default)]
struct B { name: String }

impl B {
    fn name(mut self, n: impl Into<String>) -> Self { self.name = n.into(); self }
}

fn main() {
    let b = B::default().name(42);
    println!("{b:?}");
}
```

- **A.** It prints `B { name: "42" }`, integers convert via `Display`
- **B.** Error E0277: the trait bound `String: From<{integer}>` is not satisfied
- **C.** Error E0308: mismatched types

<details>
<summary>Answer</summary>

**B.** Error E0277: the trait bound `String: From<{integer}>` is not satisfied

Right. `Into<String>` comes from the `From` impls on `String`, and there is none for integers (conversion to text is `ToString`, a different trait). rustc helpfully lists the `From` impls that do exist, including `From<char>`.

▶ Must fail with E0277: [snippets/s04_quiz_into_string_from_int.rs](snippets/s04_quiz_into_string_from_int.rs)

</details>

**Quiz:** The `args` setter from `JobBuilder` (generic over `I: IntoIterator<Item = S>, S: Into<String>`). What happens on `.args([])`?

```rust
#[derive(Debug, Default)]
struct B { args: Vec<String> }

impl B {
    fn args<I, S>(mut self, it: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.args.extend(it.into_iter().map(Into::into));
        self
    }
}

fn main() {
    let b = B::default().args([]);
    println!("{b:?}");
}
```

- **A.** It prints `B { args: [] }`
- **B.** Error E0283: type annotations needed
- **C.** Error E0277: `[_; 0]` is not an iterator

<details>
<summary>Answer</summary>

**B.** Error E0283: type annotations needed

Right. An empty array literal has an unknown element type, and many types implement `Into<String>`, so `S` cannot be inferred (rustc reports it as the type parameter `I`, since `I` is `[S; 0]`). Callers have to write `.args::<[&str; 0], &str>([])` or `.args(Vec::<String>::new())`. Generic setters trade a little inference robustness for convenience.

▶ Must fail with E0283: [snippets/s04_quiz_empty_array_inference.rs](snippets/s04_quiz_empty_array_inference.rs)

</details>

### The monomorphization cost

Every generic setter is instantiated once per distinct argument type. In a builder with ten `impl Into<String>` setters used with `&str`, `String` and `&String` across a codebase, that is up to thirty copies. Setters are tiny and usually inlined, so this rarely matters. It does matter when a generic function has a large body, which is why std uses the **thin generic shim**: convert at the boundary, then call a non-generic inner function that is compiled once. `std::fs::read` is written exactly this way.

```rust
use std::path::{Path, PathBuf};

#[derive(Debug, Default)]
pub struct Loader {
    roots: Vec<PathBuf>,
}

impl Loader {
    // Generic: instantiated per caller type, but only one line long.
    pub fn root(self, dir: impl Into<PathBuf>) -> Self {
        self.root_inner(dir.into())
    }

    // Non-generic: compiled once, however many types callers use.
    fn root_inner(mut self, dir: PathBuf) -> Self {
        // imagine normalisation, deduplication, logging...
        if !self.roots.iter().any(|r| r == &dir) {
            self.roots.push(dir);
        }
        self
    }
}

// The same trick for a function that only reads its path.
pub fn describe(p: impl AsRef<Path>) -> String {
    fn inner(p: &Path) -> String {
        format!("{} ({} components)", p.display(), p.components().count())
    }
    inner(p.as_ref())
}

fn main() {
    let l = Loader::default().root("/etc").root(String::from("/usr")).root(PathBuf::from("/etc"));
    println!("{:?}", l.roots);
    println!("{}", describe("/usr/local/bin"));
}
```

▶ Run: `cargo run -p patterns-02-builder --example s04_thin_generic_shim`

```text
["/etc", "/usr"]
/usr/local/bin (4 components)
```

<a id="s5"></a>

## The alternative: config structs with `Default`

Before writing a builder, ask whether a plain struct would do. If the configuration is just data (no invariants between fields, nothing to hide), public fields plus `Default` plus struct update syntax give you named and default arguments for free:

```rust
#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub workers: usize,
    pub tls: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        ServerConfig { host: "127.0.0.1".into(), port: 8080, workers: 4, tls: false }
    }
}

fn main() {
    let dev = ServerConfig::default();
    let prod = ServerConfig { host: "0.0.0.0".into(), workers: 16, tls: true, ..Default::default() };
    let staging = ServerConfig { port: 9090, ..prod.clone() };

    // Conditional configuration is ordinary field assignment.
    let mut local = ServerConfig::default();
    if std::env::var_os("SOME_UNSET_VARIABLE_FOR_THIS_DEMO").is_some() {
        local.workers = 1;
    }

    println!("{dev:?}");
    println!("{prod:?}");
    println!("{}:{} tls={}", staging.host, staging.port, staging.tls);
    println!("{}", local.workers);
}
```

▶ Run: `cargo run -p patterns-02-builder --example s05_config_struct_default`

```text
ServerConfig { host: "127.0.0.1", port: 8080, workers: 4, tls: false }
ServerConfig { host: "0.0.0.0", port: 8080, workers: 16, tls: true }
0.0.0.0:9090 tls=true
4
```

No extra type, no boilerplate setters, pattern matching and destructuring work, and the struct is a natural fit for `serde::Deserialize` from a config file. Two details of `..base` are worth knowing: the whole base expression is evaluated, and it is *moved from* field by field.

**Quiz:** What happens?

```rust
#[derive(Debug, Clone)]
struct Cfg { host: String, port: u16 }

fn main() {
    let prod = Cfg { host: "0.0.0.0".into(), port: 80 };
    let staging = Cfg { port: 9090, ..prod };
    println!("{} {}", prod.port, staging.port);
    println!("{}", prod.host);
}
```

- **A.** It prints `80 9090` then `0.0.0.0`
- **B.** Error on the first `println!`: `prod` was moved
- **C.** Error on the second `println!`: borrow of moved value `prod.host`

<details>
<summary>Answer</summary>

**C.** Error on the second `println!`: borrow of moved value `prod.host`

Right. Struct update moves only the fields it takes from the base. `host` (a `String`) is moved into `staging`, while `port` was given explicitly and `prod.port` is `Copy` anyway, so the first line is fine. Write `..prod.clone()` to keep `prod` whole.

▶ Must fail with E0382: [snippets/s05_quiz_struct_update_moves.rs](snippets/s05_quiz_struct_update_moves.rs)

</details>

**Quiz:** Every field is given explicitly. Is `Default::default()` still called?

```rust
struct C { a: u32, b: u32 }

impl Default for C {
    fn default() -> Self {
        println!("default() called");
        C { a: 1, b: 2 }
    }
}

#[allow(clippy::needless_update)]
fn main() {
    let c = C { a: 10, b: 20, ..Default::default() };
    println!("{} {}", c.a, c.b);
}
```

- **A.** It prints only `10 20`: the base is not needed
- **B.** It prints `default() called` then `10 20`
- **C.** Compile error: struct update with no remaining fields

<details>
<summary>Answer</summary>

**B.** It prints `default() called` then `10 20`

Right. The base is an ordinary expression and is always evaluated in full, then the unused fields are dropped. rustc accepts the redundant update (Clippy's `needless_update` lint flags it). If `default()` is expensive, opens files or allocates a lot, every struct literal that uses it pays for that.

▶ Run: `cargo run -p patterns-02-builder --example s05_quiz_base_always_evaluated`

</details>

### The `#[non_exhaustive]` interaction

The weakness of a public-field struct is evolution: adding a field breaks every downstream struct literal. The standard fix is `#[non_exhaustive]`, which tells other crates "more fields may come". The catch is that it forbids *all* struct expressions outside the defining crate, including ones that end in `..Default::default()`. A downstream crate writing `lib::Config { port: 80, ..Default::default() }` gets `error[E0639]: cannot create non-exhaustive struct using struct expression`. Inside the defining crate the attribute has no effect, which is why this cannot be shown in a single-file example.

Downstream users are left with "default, then mutate":

```rust
#[non_exhaustive]
#[derive(Debug, Default)]
pub struct Config {
    pub port: u16,
    pub verbose: bool,
}

// What a downstream crate has to write instead of a struct literal:
fn main() {
    let mut cfg = Config::default();
    cfg.port = 80;
    cfg.verbose = true;
    println!("{cfg:?}");
}
```

▶ Run: `cargo run -p patterns-02-builder --example s05_non_exhaustive_default_then_mutate`

```text
Config { port: 80, verbose: true }
```

That works but loses the one-expression style. Library authors who want both evolvability and chaining end up adding `with_port(self, ..) -> Self` methods to the non-exhaustive struct, at which point it is a builder in all but name. (Default values written directly on fields, `struct A { x: u32 = 3 }` with `A { .. }`, exist on nightly but are still unstable in 1.97: rustc reports E0658 "default values on fields are experimental".)

### Config struct or builder?

| Prefer a config struct when | Prefer a builder when |
|---|---|
| Fields are independent data with no invariants | Fields interact and need validation (`build() -> Result`) |
| It is loaded from a file (serde) or compared/pattern-matched | The representation is private or may change |
| It is internal to your crate, or you accept breaking changes | It is public and must grow without breaking callers |
| Callers set fields from data | Setters do real work: conversions, accumulation (`.arg()` appends), normalisation |

A common hybrid: a public `Options` struct with `Default` for the plain knobs, passed to a constructor (`Client::with_options(opts)`), with a builder reserved for the types that have invariants.

<a id="s6"></a>

## Builders in std

std contains both builder shapes, and the choice in each case follows the rule from section 2: borrowed when the terminal is a repeatable action, owned when the terminal consumes the configuration.

### `std::process::Command`: borrowed, reusable

Every configuration method takes `&mut self` and returns `&mut Command`. The terminals `spawn`, `output` and `status` also take `&mut self`, so one `Command` can launch the same process many times. `arg` appends (it is an accumulator, not a field setter), and the `get_*` methods let you inspect the configuration without running anything:

```rust
use std::process::Command;

fn main() {
    let mut cmd = Command::new("git");
    cmd.arg("log")
        .args(["--oneline", "-n", "5"])
        .env("GIT_PAGER", "cat")
        .current_dir("/tmp");
    let color = false;
    if !color {
        cmd.arg("--no-color"); // in place, no reassignment
    }

    println!("{:?}", cmd.get_program());
    println!("{:?}", cmd.get_args().collect::<Vec<_>>());
    println!("{:?}", cmd.get_envs().collect::<Vec<_>>());
    println!("{:?}", cmd.get_current_dir());
    // cmd.output() would run it; cmd.output() again would run it again.
}
```

▶ Run: `cargo run -p patterns-02-builder --example s06_command`

```text
"git"
["log", "--oneline", "-n", "5", "--no-color"]
[("GIT_PAGER", Some("cat"))]
Some("/tmp")
```

**Quiz:** How many arguments does `cmd` hold at the end?

```rust
use std::process::Command;

fn main() {
    let mut cmd = Command::new("cargo");
    cmd.arg("build");
    let release = true;
    if release {
        cmd.arg("--release");
    }
    cmd.args(["--features", "a,b"]);
    let quiet = false;
    if quiet {
        cmd.arg("-q");
    }
    println!("{}", cmd.get_args().count());
}
```

- **A.** 3
- **B.** 4
- **C.** 5

<details>
<summary>Answer</summary>

**B.** 4

Right: `build`, `--release`, `--features`, `a,b`. The program name is not an argument (`get_program` returns it separately), and `"a,b"` is a single argument because `Command` never splits strings the way a shell does.

▶ Run: `cargo run -p patterns-02-builder --example s06_quiz_command_arg_count`

</details>

### `std::thread::Builder`: owned, consumed by `spawn`

`name(self, String)` and `stack_size(self, usize)` take and return the builder by value, and `spawn(self, f)` consumes it: a builder describes one thread, and the name `String` moves into it. Unlike `thread::spawn`, which panics if the OS refuses to create a thread, `Builder::spawn` returns `io::Result<JoinHandle<T>>`. The builder is where the fallible API lives.

```rust
use std::thread;

fn main() {
    let handle = thread::Builder::new()
        .name("worker-1".into())
        .stack_size(64 * 1024)
        .spawn(|| thread::current().name().map(str::to_owned))
        .expect("failed to spawn thread");
    println!("{:?}", handle.join().unwrap());
}
```

▶ Run: `cargo run -p patterns-02-builder --example s06_thread_builder`

```text
Some("worker-1")
```

**Quiz:** What does this print?

```rust
use std::thread;

fn main() {
    let main_name = thread::current().name().map(str::to_owned);
    let plain = thread::spawn(|| thread::current().name().map(str::to_owned));
    let named = thread::Builder::new()
        .name("io".into())
        .spawn(|| thread::current().name().map(str::to_owned))
        .unwrap();
    println!("{main_name:?} {:?} {:?}", plain.join().unwrap(), named.join().unwrap());
}
```

- **A.** `Some("main") None Some("io")`
- **B.** `None None Some("io")`
- **C.** `Some("main") Some("thread-1") Some("io")`

<details>
<summary>Answer</summary>

**A.** `Some("main") None Some("io")`

Right. The runtime names the main thread `"main"`. A thread from `thread::spawn` has no name (panic messages show it as `<unnamed>`). Naming is only available through the builder, which is a good reason to use it for long-lived workers.

▶ Run: `cargo run -p patterns-02-builder --example s06_quiz_thread_names`

</details>

### `std::fs::OpenOptions`: borrowed, terminal takes `&self`

The flag setters take `&mut self`, and `open(&self, path)` only reads the flags, so one configured `OpenOptions` can open many files. Validation happens in the terminal: asking for no access mode at all is an `InvalidInput` error from `open`, not a panic.

```rust
use std::fs::OpenOptions;
use std::io::{Read, Write};

fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join(format!("builder-demo-{}.txt", std::process::id()));

    let mut f = OpenOptions::new().write(true).create(true).truncate(true).open(&path)?;
    writeln!(f, "first")?;

    let mut appender = OpenOptions::new();
    appender.append(true);
    writeln!(appender.open(&path)?, "second")?;
    writeln!(appender.open(&path)?, "third")?; // same options, reused

    let mut s = String::new();
    OpenOptions::new().read(true).open(&path)?.read_to_string(&mut s)?;
    print!("{s}");

    let err = OpenOptions::new().write(true).create_new(true).open(&path).unwrap_err();
    println!("{:?}", err.kind());
    let err = OpenOptions::new().open(&path).unwrap_err();
    println!("{:?}: {err}", err.kind());

    std::fs::remove_file(&path)
}
```

▶ Run: `cargo run -p patterns-02-builder --example s06_open_options`

```text
first
second
third
AlreadyExists
InvalidInput: must specify at least one of read, write, or append access
```

Two more borrowed builders you have used without noticing: `std::fmt::DebugStruct` (from `f.debug_struct("Name")`, with `.field(..)` and a terminal `.finish()`), and `std::fs::DirBuilder` (`DirBuilder::new().recursive(true).create(path)`, where `create` takes `&self`). `DebugStruct` is also an example of a builder you can configure conditionally inside a `Debug` impl:

```rust
use std::fmt;

struct Secret { user: String, token: Option<String> }

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut d = f.debug_struct("Secret");
        d.field("user", &self.user);
        if self.token.is_some() {
            d.field("token", &"<redacted>");
        }
        d.finish()
    }
}

fn main() {
    println!("{:?}", Secret { user: "ana".into(), token: Some("abc".into()) });
    println!("{:?}", Secret { user: "bo".into(), token: None });
}
```

▶ Run: `cargo run -p patterns-02-builder --example s06_debug_struct`

```text
Secret { user: "ana", token: "<redacted>" }
Secret { user: "bo" }
```

<a id="s7"></a>

## Builders for tests and fixtures; reusable builders

Test code is where builders pay off fastest. A test usually cares about one or two properties of a value and wants everything else to be "some valid default". A **fixture builder** (often called a test data builder) gives every field a sensible default, so each test states only what it is about. When a field is added to the real type, only the fixture changes, not fifty tests.

```rust
#![allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
enum Role { Member, Admin }

#[derive(Debug, Clone)]
struct User { id: u32, name: String, email: String, role: Role, active: bool }

fn can_delete_posts(u: &User) -> bool {
    u.active && u.role == Role::Admin
}

// In a real crate: #[cfg(test)] mod fixtures, or behind a "test-util" feature.
#[derive(Debug, Clone)]
struct UserFixture { name: String, role: Role, active: bool }

impl Default for UserFixture {
    fn default() -> Self {
        UserFixture { name: "alice".into(), role: Role::Member, active: true }
    }
}

impl UserFixture {
    fn named(mut self, n: &str) -> Self { self.name = n.into(); self }
    fn admin(mut self) -> Self { self.role = Role::Admin; self }
    fn inactive(mut self) -> Self { self.active = false; self }

    // build(&self): the fixture survives, so one base can produce many users.
    fn build(&self, id: u32) -> User {
        User {
            id,
            name: self.name.clone(),
            email: format!("{}@example.test", self.name), // derived field stays consistent
            role: self.role.clone(),
            active: self.active,
        }
    }
}

fn main() {
    let base = UserFixture::default();
    assert!(!can_delete_posts(&base.build(1)));
    assert!(can_delete_posts(&base.clone().admin().build(2)));
    assert!(!can_delete_posts(&base.clone().admin().inactive().build(3)));

    let admin = base.clone().admin();
    let team: Vec<User> = ["bob", "carol", "dave"]
        .into_iter()
        .zip(10..)
        .map(|(n, id)| admin.clone().named(n).build(id))
        .collect();
    for u in &team {
        println!("{} {} {:?}", u.id, u.email, u.role);
    }
    println!("{}", base.build(4).email); // base itself never changed
}
```

▶ Run: `cargo run -p patterns-02-builder --example s07_user_fixture`

```text
10 bob@example.test Admin
11 carol@example.test Admin
12 dave@example.test Admin
alice@example.test
```

Notes on fixtures:

- Name setters after the intent (`.admin()`, `.inactive()`) rather than mirroring fields. Fixtures are a small testing language.
- Derived fields (the email here) are computed in `build`, so tests cannot accidentally create inconsistent data unless they mean to.
- Keep fixtures out of the public API: `#[cfg(test)]` for unit tests in the same crate, or a `test-util` Cargo feature when integration tests or other crates need them.

### `build(&self)` vs `build(self)`

|  | `build(self)` | `build(&self)` |
|---|---|---|
| Cost | Moves fields, no clones | Clones every owned field on every call |
| Reuse | Caller writes `b.clone().build()` (needs `Clone`) | Builder survives; build in a loop |
| Works with borrowed setters | No (cannot move out of `&mut Self`) | Yes |
| Result may borrow from the builder | No, the builder is gone | Possible (`Target<'a>`), but rarely wise |

A good default for owned builders: `build(self)` plus `#[derive(Clone)]` on the builder. Callers who need reuse clone explicitly, and callers who do not pay nothing. Reach for `build(&self)` (or `&mut self`, like `Command::spawn`) when reuse is the main use case, as with fixtures and process launchers.

**Quiz:** A fixture with `build(self)`. What happens?

```rust
#[derive(Debug, Clone, Default)]
struct Fixture { admin: bool }

#[derive(Debug)]
struct User { id: u32, admin: bool }

impl Fixture {
    fn admin(mut self) -> Self { self.admin = true; self }
    fn build(self, id: u32) -> User { User { id, admin: self.admin } }
}

fn main() {
    let f = Fixture::default().admin();
    let a = f.build(1);
    let b = f.build(2);
    println!("{a:?} {b:?}");
}
```

- **A.** It prints two admin users with ids 1 and 2
- **B.** Error E0382: use of moved value `f`
- **C.** It compiles because `Fixture` derives `Clone`, which rustc inserts automatically

<details>
<summary>Answer</summary>

**B.** Error E0382: use of moved value `f`

Right. The first `build` consumes `f`. `Clone` is never implicit in Rust. Write `f.clone().build(1)`, or change the terminal to `build(&self, ..)` if reuse is the common case.

▶ Must fail with E0382: [snippets/s07_quiz_build_self_consumes.rs](snippets/s07_quiz_build_self_consumes.rs)

</details>

<a id="s8"></a>

## Limits, derive macros, and a typestate preview

### Required setters are only checked at runtime

Section 3 put required inputs in the constructor. That stops scaling once there are several of them, or when they have the same type (`new(host, user, password, database)` is telescoping again). The usual retreat is to make them setters too and check in `build`, which moves the error from compile time to run time:

```rust
#![allow(dead_code)]
#[derive(Debug)]
enum BuildError { MissingField(&'static str) }

#[derive(Debug)]
struct Db { host: String, user: String }

#[derive(Default)]
struct DbBuilder { host: Option<String>, user: Option<String> }

impl DbBuilder {
    fn host(mut self, h: &str) -> Self { self.host = Some(h.into()); self }
    fn user(mut self, u: &str) -> Self { self.user = Some(u.into()); self }
    fn build(self) -> Result<Db, BuildError> {
        Ok(Db {
            host: self.host.ok_or(BuildError::MissingField("host"))?,
            user: self.user.ok_or(BuildError::MissingField("user"))?,
        })
    }
}

fn main() {
    // Compiles fine. Fails only when this line runs.
    let db = DbBuilder::default().host("localhost").build().unwrap();
    println!("{db:?}");
}
```

▶ Run: `cargo run -p patterns-02-builder --example s08_required_setter_runtime_check` (panics on purpose)

```text
thread 'main' (12345) panicked at src/main.rs:24:61:
called `Result::unwrap()` on an `Err` value: MissingField("user")
```

(Since recent releases the panic message includes the OS thread id in parentheses; the number varies from run to run.)

If that line is on a rarely executed path, the bug ships. Tests help, but the type system could have known: whether `user` was called is visible in the source.

### Derive-macro builders

Hand-written builders are boilerplate: a mirror struct, one setter per field, a `build`. Three well-known crates generate them (described here, not compiled, since this page uses std only):

- [**derive\_builder**](https://docs.rs/derive_builder): `#[derive(Builder)]` on a struct generates `FooBuilder` with a setter per field and a `build()` returning `Result<Foo, FooBuilderError>`. Missing required fields are a *runtime* error, exactly like the example above. Setters are borrowed (`&mut self`) by default, and attributes select the owned pattern, `setter(into)` conversions, per-field defaults and custom validation.
- [**typed-builder**](https://docs.rs/typed-builder): `#[derive(TypedBuilder)]` generates `Foo::builder()` whose type changes as fields are set, so `.build()` only exists once every required field has been provided. Missing fields are a *compile* error, and `build()` returns `Foo` directly.
- [**bon**](https://docs.rs/bon): also compile-time checked, generated from a struct derive or from an attribute on a function or method, so ordinary functions get named, optional arguments (`greet().name("x").call()`). `Option` fields are optional automatically.

The compile-time checked ones encode "which fields are set" in generic parameters. That costs some compile time and can produce long type names in error messages, and it is precisely the technique of the next page.

### Preview: a typestate builder

Make the builder generic over a marker that records whether the URL has been set, and implement `build` only for the "set" state. Forgetting the URL becomes a missing-method error:

```rust
#![allow(dead_code)]
struct NoUrl;
struct HasUrl(String);

struct RequestBuilder<U> {
    url: U,
    retries: u32,
}

impl RequestBuilder<NoUrl> {
    fn new() -> Self {
        RequestBuilder { url: NoUrl, retries: 0 }
    }
    // Setting the URL changes the builder's type.
    fn url(self, u: impl Into<String>) -> RequestBuilder<HasUrl> {
        RequestBuilder { url: HasUrl(u.into()), retries: self.retries }
    }
}

// Optional setters work in every state.
impl<U> RequestBuilder<U> {
    fn retries(mut self, n: u32) -> Self {
        self.retries = n;
        self
    }
}

#[derive(Debug)]
struct Request { url: String, retries: u32 }

// build exists only once the URL is known: no Result needed.
impl RequestBuilder<HasUrl> {
    fn build(self) -> Request {
        Request { url: self.url.0, retries: self.retries }
    }
}

fn main() {
    let r = RequestBuilder::new().retries(3).url("https://example.com").build();
    println!("{r:?}");
}
```

▶ Run: `cargo run -p patterns-02-builder --example s08_typestate_builder_preview`

```text
Request { url: "https://example.com", retries: 3 }
```

**Quiz:** With the typestate builder above, what happens if the URL is forgotten?

```rust
struct NoUrl;
struct HasUrl(String);
struct RequestBuilder<U> { url: U, retries: u32 }

impl RequestBuilder<NoUrl> {
    fn new() -> Self { RequestBuilder { url: NoUrl, retries: 0 } }
}
impl<U> RequestBuilder<U> {
    fn retries(mut self, n: u32) -> Self { self.retries = n; self }
}
#[derive(Debug)]
struct Request { url: String, retries: u32 }
impl RequestBuilder<HasUrl> {
    fn build(self) -> Request { Request { url: self.url.0, retries: self.retries } }
}

fn main() {
    let r = RequestBuilder::new().retries(3).build();
    println!("{r:?}");
}
```

- **A.** It panics at runtime with "url not set"
- **B.** Error E0599: no method named `build` found for struct `RequestBuilder<NoUrl>`
- **C.** Error E0277: `NoUrl` does not implement a required trait

<details>
<summary>Answer</summary>

**B.** Error E0599: no method named `build` found for struct `RequestBuilder<NoUrl>`

Right. `build` is defined only in `impl RequestBuilder<HasUrl>`, so it does not exist on `RequestBuilder<NoUrl>`. rustc even adds "the method was found for `RequestBuilder<HasUrl>`". The runtime check from earlier in this section became a compile-time one.

▶ Must fail with E0599: [snippets/s08_quiz_typestate_missing_url.rs](snippets/s08_quiz_typestate_missing_url.rs)

</details>

The costs: one type parameter per required field (or a cleverer encoding), setters that must rebuild the struct to change its type, and harder-to-read error messages. The [Typestate](../03-typestate/README.md) deep dive goes through these encodings and their trade-offs in depth, including when the extra types are worth it.

### When not to use a builder

- Two or three required arguments of distinct types and no options: a plain `new(a, b)` is clearer.
- Plain data with no invariants: a struct with public fields and `Default` (section 5).
- A builder whose `build` cannot fail and does nothing but copy fields into an identical struct may just be a config struct with extra steps. That is fine if you need the evolvability of private fields, but know which one you are paying for.
- Do not reuse a builder type as the target type ("`Request` with setters that you then use directly"): you lose the point in time where validation happens.

<a id="s9"></a>

## Exercises

The four exercises are real code in this crate. Work in [src/exercises.rs](src/exercises.rs): each exercise is a module there (`pizza`, `query`, `retry`, `fixture`) with the types and signatures given and `todo!()` bodies. Check your work with `cargo test -p patterns-02-builder`. The reference solutions are in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-02-builder --features solutions` runs the same tests against them. The solutions shown below are those modules; the scenarios that used to be their `main` functions are now tests in [tests/exercises.rs](tests/exercises.rs).

### 1. Kill the telescoping constructors [Level 1]

A `Pizza` has a required `size` (an enum `Size { Small, Large }`), a list of toppings (default empty) and an `extra_cheese` flag (default false). Write an owned `PizzaBuilder` with `new(size)`, `topping(&str)` (appends), `extra_cheese()` and `build(self) -> Pizza`. The tests add one topping conditionally in an `if`.

<details>
<summary>Hint</summary>

Owned setters: `fn topping(mut self, t: &str) -> Self`. For the conditional, bind with `let mut b = ...` and reassign `b = b.topping(..)` inside the `if`.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 1 [Level 1]: kill the telescoping constructors.
pub mod pizza {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Size {
        Small,
        Large,
    }

    #[derive(Debug, PartialEq)]
    pub struct Pizza {
        pub size: Size,
        pub toppings: Vec<String>,
        pub extra_cheese: bool,
    }

    /// Owned builder: the required size goes into `new`, the rest has defaults
    /// (no toppings, no extra cheese).
    #[must_use]
    pub struct PizzaBuilder {
        size: Size,
        toppings: Vec<String>,
        extra_cheese: bool,
    }

    impl PizzaBuilder {
        pub fn new(size: Size) -> Self {
            PizzaBuilder {
                size,
                toppings: Vec::new(),
                extra_cheese: false,
            }
        }

        /// Appends a topping.
        pub fn topping(mut self, t: &str) -> Self {
            self.toppings.push(t.to_string());
            self
        }

        pub fn extra_cheese(mut self) -> Self {
            self.extra_cheese = true;
            self
        }

        pub fn build(self) -> Pizza {
            Pizza {
                size: self.size,
                toppings: self.toppings,
                extra_cheese: self.extra_cheese,
            }
        }
    }
}
```

▶ Checked by `cargo test -p patterns-02-builder --features solutions`: this is module `pizza` of [src/solutions.rs](src/solutions.rs), tested in [tests/exercises.rs](tests/exercises.rs).

The required size cannot be forgotten because it is a constructor argument, and every optional input has a name at the call site. `#[must_use]` on the builder type makes a discarded setter result a warning.

</details>

### 2. A reusable borrowed query builder [Level 2]

Write a borrowed `QueryBuilder` for a tiny SQL-like string. `QueryBuilder::new(table)`, `filter(&mut self, cond: impl Into<String>) -> &mut Self` (conditions are joined with `AND`), `limit(&mut self, n: usize) -> &mut Self`, and `build(&self) -> String`. The tests add filters in a loop from a list of optional search criteria, then build twice from the same builder: once without and once with a limit.

<details>
<summary>Hint</summary>

Store `filters: Vec<String>` and `limit: Option<usize>`. In `build`, push `" WHERE "` plus `filters.join(" AND ")` only when there are filters. Remember to bind the builder to a variable before the loop (E0716 otherwise).

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 2 [Level 2]: a reusable borrowed query builder.
pub mod query {
    /// Borrowed builder: setters take `&mut self`, and `build(&self)` leaves the
    /// builder intact so it can produce several variants.
    pub struct QueryBuilder {
        table: String,
        filters: Vec<String>,
        limit: Option<usize>,
    }

    impl QueryBuilder {
        pub fn new(table: impl Into<String>) -> Self {
            QueryBuilder {
                table: table.into(),
                filters: Vec::new(),
                limit: None,
            }
        }

        /// Adds a condition; conditions are joined with `AND`.
        pub fn filter(&mut self, cond: impl Into<String>) -> &mut Self {
            self.filters.push(cond.into());
            self
        }

        pub fn limit(&mut self, n: usize) -> &mut Self {
            self.limit = Some(n);
            self
        }

        /// `SELECT * FROM <table>[ WHERE a AND b ...][ LIMIT n]`.
        pub fn build(&self) -> String {
            let mut q = format!("SELECT * FROM {}", self.table);
            if !self.filters.is_empty() {
                q.push_str(" WHERE ");
                q.push_str(&self.filters.join(" AND "));
            }
            if let Some(n) = self.limit {
                q.push_str(&format!(" LIMIT {n}"));
            }
            q
        }
    }
}
```

▶ Checked by `cargo test -p patterns-02-builder --features solutions`: this is module `query` of [src/solutions.rs](src/solutions.rs), tested in [tests/exercises.rs](tests/exercises.rs).

The borrowed shape makes the loop natural (no reassignment), and `build(&self)` leaves the builder intact so it can produce a second variant. (A real query builder would use bound parameters rather than string formatting.)

</details>

### 3. A validating builder with ergonomic setters [Level 3]

Build a `RetryPolicy { name: String, max_attempts: u32, base_delay_ms: u64, max_delay_ms: u64, retry_on: Vec<u16> }`. The owned builder takes `new(name: impl Into<String>)`, has setters for the numbers and `retry_on(impl IntoIterator<Item = u16>)`, and `build(self) -> Result<RetryPolicy, PolicyError>`. Defaults: 3 attempts, 100 ms base, 10 000 ms max, retry on 503. Errors: `ZeroAttempts`, `DelayOrder { base, max }` when base > max, and `EmptyName` (also for an all-whitespace name), checked in the order name, attempts, delays. Implement `Display` and `std::error::Error` for the error.

<details>
<summary>Hint</summary>

Keep optional fields as `Option` in the builder and resolve them with `unwrap_or` in `build`, before checking `base > max`, so the comparison uses the effective values (an explicit base of 20 000 with the default max must fail).

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 3 [Level 3]: a validating builder with ergonomic setters.
pub mod retry {
    use std::fmt;

    #[derive(Debug, PartialEq)]
    pub struct RetryPolicy {
        pub name: String,
        pub max_attempts: u32,
        pub base_delay_ms: u64,
        pub max_delay_ms: u64,
        pub retry_on: Vec<u16>,
    }

    #[derive(Debug, PartialEq)]
    pub enum PolicyError {
        EmptyName,
        ZeroAttempts,
        DelayOrder { base: u64, max: u64 },
    }

    impl fmt::Display for PolicyError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                PolicyError::EmptyName => write!(f, "policy name must not be empty"),
                PolicyError::ZeroAttempts => write!(f, "max_attempts must be at least 1"),
                PolicyError::DelayOrder { base, max } => {
                    write!(f, "base delay {base}ms exceeds max delay {max}ms")
                }
            }
        }
    }

    impl std::error::Error for PolicyError {}

    /// Defaults: 3 attempts, 100 ms base delay, 10 000 ms max delay, retry on
    /// 503. `build` checks, in order: empty (or all-whitespace) name, zero
    /// attempts, base delay greater than max delay (on the effective values).
    #[derive(Debug, Clone, Default)]
    #[must_use]
    pub struct RetryPolicyBuilder {
        name: String,
        max_attempts: Option<u32>,
        base_delay_ms: Option<u64>,
        max_delay_ms: Option<u64>,
        retry_on: Option<Vec<u16>>,
    }

    impl RetryPolicyBuilder {
        pub fn new(name: impl Into<String>) -> Self {
            RetryPolicyBuilder {
                name: name.into(),
                ..Default::default()
            }
        }

        pub fn max_attempts(mut self, n: u32) -> Self {
            self.max_attempts = Some(n);
            self
        }

        pub fn base_delay_ms(mut self, ms: u64) -> Self {
            self.base_delay_ms = Some(ms);
            self
        }

        pub fn max_delay_ms(mut self, ms: u64) -> Self {
            self.max_delay_ms = Some(ms);
            self
        }

        /// Replaces the list of status codes to retry on.
        pub fn retry_on(mut self, codes: impl IntoIterator<Item = u16>) -> Self {
            self.retry_on = Some(codes.into_iter().collect());
            self
        }

        pub fn build(self) -> Result<RetryPolicy, PolicyError> {
            if self.name.trim().is_empty() {
                return Err(PolicyError::EmptyName);
            }
            let max_attempts = self.max_attempts.unwrap_or(3);
            let base = self.base_delay_ms.unwrap_or(100);
            let max = self.max_delay_ms.unwrap_or(10_000);
            if max_attempts == 0 {
                return Err(PolicyError::ZeroAttempts);
            }
            if base > max {
                return Err(PolicyError::DelayOrder { base, max });
            }
            Ok(RetryPolicy {
                name: self.name,
                max_attempts,
                base_delay_ms: base,
                max_delay_ms: max,
                retry_on: self.retry_on.unwrap_or_else(|| vec![503]),
            })
        }
    }
}
```

▶ Checked by `cargo test -p patterns-02-builder --features solutions`: this is module `retry` of [src/solutions.rs](src/solutions.rs), tested in [tests/exercises.rs](tests/exercises.rs).

Validation runs once on the effective values, so an explicit base delay is compared with the default max. Keeping fields as `Option` until `build` means defaults are applied in one place.

</details>

### 4. A fixture builder with a `&mut self` terminal [Level 4]

Copy `Command`'s design for test data. Write an `OrderFixture` whose setters are borrowed (`&mut self -> &mut Self`): `customer(impl Into<String>)`, `item(name: impl Into<String>, cents: u32)` (appends), `paid(bool)`. Its terminal `build(&mut self) -> Order` must give every order a fresh id (1, 2, 3, ...) from a counter inside the fixture, so a test can stamp out several distinct orders from one configured fixture. `Order` has `id`, `customer`, `items: Vec<(String, u32)>`, `paid` and a computed `total_cents`. Defaults: customer `"test-customer"`, one item `("widget", 500)` if none were added, unpaid. Also write `fn needs_invoice(o: &Order) -> bool` (unpaid and total at least 1000), and a hand-written `Default` for the fixture.

<details>
<summary>Hint</summary>

The counter is a `next_id: u32` field incremented in `build`, which is why the terminal needs `&mut self`. Apply the "one widget" default inside `build` when `items` is empty, without storing it back, so that adding items later still replaces the default.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 4 [Level 4]: a fixture builder with a `&mut self` terminal.
pub mod fixture {
    #[derive(Debug, Clone, PartialEq)]
    pub struct Order {
        pub id: u32,
        pub customer: String,
        pub items: Vec<(String, u32)>,
        pub paid: bool,
        pub total_cents: u32,
    }

    /// Unpaid and a total of at least 1000 cents.
    pub fn needs_invoice(o: &Order) -> bool {
        !o.paid && o.total_cents >= 1000
    }

    /// Borrowed test-data builder. Defaults: customer `"test-customer"`, one
    /// `("widget", 500)` item if none were added, unpaid. Each `build` hands
    /// out the next id (1, 2, 3, ...).
    pub struct OrderFixture {
        next_id: u32,
        customer: String,
        items: Vec<(String, u32)>,
        paid: bool,
    }

    impl OrderFixture {
        pub fn new() -> Self {
            OrderFixture {
                next_id: 1,
                customer: "test-customer".into(),
                items: Vec::new(),
                paid: false,
            }
        }

        pub fn customer(&mut self, c: impl Into<String>) -> &mut Self {
            self.customer = c.into();
            self
        }

        /// Appends an item.
        pub fn item(&mut self, name: impl Into<String>, cents: u32) -> &mut Self {
            self.items.push((name.into(), cents));
            self
        }

        pub fn paid(&mut self, p: bool) -> &mut Self {
            self.paid = p;
            self
        }

        /// Needs `&mut self` for the id counter; the configuration is left as is.
        pub fn build(&mut self) -> Order {
            let id = self.next_id;
            self.next_id += 1;
            let items = if self.items.is_empty() {
                vec![("widget".to_string(), 500)]
            } else {
                self.items.clone()
            };
            let total_cents = items.iter().map(|(_, c)| c).sum();
            Order {
                id,
                customer: self.customer.clone(),
                items,
                paid: self.paid,
                total_cents,
            }
        }
    }

    impl Default for OrderFixture {
        fn default() -> Self {
            OrderFixture::new()
        }
    }
}
```

▶ Checked by `cargo test -p patterns-02-builder --features solutions`: this is module `fixture` of [src/solutions.rs](src/solutions.rs), tested in [tests/exercises.rs](tests/exercises.rs).

The terminal mutates the fixture (the id counter) but leaves its configuration intact, exactly like `Command::spawn(&mut self)` can launch the same command repeatedly. Defaults that depend on the rest of the state, like "one widget if no items", belong in the terminal rather than in `new`.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **Why:** no named, default or overloaded arguments in Rust. Builders replace telescoping constructors and unreadable positional `bool`s.
- **Owned** `(mut self) -> Self`: chain results can be bound; conditionals need `b = b.x(..)`; `build(self)` moves fields. Do not derive `Copy`; use `#[must_use]`.
- **Borrowed** `(&mut self) -> &mut Self`: in-place conditionals and loops, reusable terminals; binding a chain that starts from a temporary gives E0716, so bind the builder first.
- **Required** inputs in `new(..)`; **optional** ones as `Option` resolved in `build`; **cross-field rules** in `build() -> Result<T, BuildError>` with a real error enum.
- **Setters:** `impl Into<String>` / `Into<PathBuf>` to store, `AsRef<Path>` to read, `IntoIterator` for collections; watch inference on empty literals (E0283); thin generic shim over a non-generic inner function for big bodies.
- **Config struct** (`pub` fields + `Default` + `..Default::default()`) when it is plain data; `#[non_exhaustive]` blocks struct expressions in other crates (E0639), even with `..`.
- **std:** `Command`, `OpenOptions`, `DirBuilder`, `DebugStruct` are borrowed; `thread::Builder` is owned and its `spawn` returns `io::Result`.
- **Fixtures:** builders with valid defaults and intent-named setters; `build(&self)` or `&mut self` for reuse, `build(self)` plus `Clone` otherwise.
- **Limit:** required setters are only checked at runtime. typed-builder and bon (and the typestate pattern) make `build` unavailable until they are set.

| Situation | Reach for | Why |
|---|---|---|
| 1 to 3 required args, no options | `fn new(a, b)` | A builder adds nothing |
| Plain data, many optional fields | Struct + `Default` + `..Default::default()` | Zero boilerplate, serde-friendly |
| Public type that will grow, has invariants | Builder with private fields, `build() -> Result` | Add setters without breaking callers; one validation point |
| Terminal is a repeatable action | Borrowed builder, terminal `&self`/`&mut self` | Like `Command`, `OpenOptions` |
| Terminal consumes the config into one resource | Owned builder, `build(self)` | Moves fields, like `thread::Builder::spawn` |
| Lots of conditional configuration | Borrowed builder, or owned + `let mut b` | Avoid repeated reassignment noise |
| Test data | Fixture builder with defaults | Tests state only what they are about |
| Several required fields, want compile-time checks | Typestate builder (next page), typed-builder, bon | `build` does not exist until they are set |

**Quiz:** You maintain a published crate. `HttpClientConfig` has nine optional knobs, you will add more in minor releases, and some combinations are invalid (a connect timeout larger than the total timeout). Which design fits best?

- **A.** A struct with `pub` fields and `Default`, users write `HttpClientConfig { .., ..Default::default() }`
- **B.** The same struct marked `#[non_exhaustive]`, users write `HttpClientConfig { .., ..Default::default() }`
- **C.** A builder with private fields, setters, and `build() -> Result<HttpClient, BuildError>`

<details>
<summary>Answer</summary>

**C.** A builder with private fields, setters, and `build() -> Result<HttpClient, BuildError>`

Right. Private fields let you add knobs as new setters without breaking anyone, and `build` is the single place where the timeout rule is enforced. The plain struct breaks callers on every new field, and the `#[non_exhaustive]` version does not even allow the struct literal users were promised (E0639 across crates).

</details>

---

Further reading: [Rust Design Patterns book: Builder](https://rust-unofficial.github.io/patterns/patterns/creational/builder.html) · [Rust API Guidelines: C-BUILDER](https://rust-lang.github.io/api-guidelines/type-safety.html#c-builder) · [std::process::Command](https://doc.rust-lang.org/std/process/struct.Command.html) · [std::thread::Builder](https://doc.rust-lang.org/std/thread/struct.Builder.html) · [std::fs::OpenOptions](https://doc.rust-lang.org/std/fs/struct.OpenOptions.html) · [Reference: non\_exhaustive](https://doc.rust-lang.org/reference/attributes/type_system.html) · [derive\_builder](https://docs.rs/derive_builder) · [typed-builder](https://docs.rs/typed-builder) · [bon](https://docs.rs/bon)

[Back to the Rust Design Patterns overview](../README.md)

[Next: Typestate](../03-typestate/README.md)
