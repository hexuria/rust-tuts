*Rust Design Patterns · Deep dive 3 of 13*

# Typestate

Most APIs check "is this object in the right state?" at runtime and return an error or panic when it isn't. Typestate moves that check into the type system: each state is a different type, each transition consumes the old value and returns a new one, and calling an operation in the wrong state is a compile error. Rust is unusually good at this because move semantics make the old state unusable after a transition, and zero-sized marker types make the whole thing free at runtime. This page covers the mechanics, the sharp edges (derives, `Drop`, runtime-known state) and when an ordinary enum is the better tool. Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This lesson is the Cargo package `patterns-03-typestate` (run the commands from the repository root).

- Every runnable code block is an example in [examples/](examples/). The line under the block names it: `cargo run -p patterns-03-typestate --example <name>`. Examples with deterministic output record it in an `// expect-stdout:` header.
- Every block that must fail to compile (or warn) is in [snippets/](snippets/), with the error code it must produce in its first lines. For quizzes the link sits inside the answer, so it does not give the answer away.
- The exercises of section 9 are in [src/exercises.rs](src/exercises.rs): fill in the `todo!()`s and run `cargo test -p patterns-03-typestate`. Reference solutions are in [src/solutions.rs](src/solutions.rs) (`cargo test -p patterns-03-typestate --features solutions`).
- `cargo xtask check course/03-patterns/03-typestate` runs every example, compiles every snippet and runs the tests against the solutions.

**Sections:** [1 · The idea](#s1) · [2 · Types per state vs markers](#s2) · [3 · Per-state impl blocks](#s3) · [4 · Sealed state traits](#s4) · [5 · Typestate builders](#s5) · [6 · Runtime state](#s6) · [7 · Real world, must_use, Drop](#s7) · [8 · Costs and limits](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## The idea: the state is the type

Take an HTTP response writer. The protocol has an order: status line first, then any number of headers, then the body, then nothing more. The usual runtime design keeps a `phase` field and checks it in every method:

```rust
#[derive(PartialEq, Debug)]
enum Phase { Start, Headers, Body }

struct Response { phase: Phase, out: String }

impl Response {
    fn new() -> Self { Response { phase: Phase::Start, out: String::new() } }

    fn status(&mut self, code: u16) -> Result<(), String> {
        if self.phase != Phase::Start {
            return Err(format!("status in phase {:?}", self.phase));
        }
        self.out.push_str(&format!("HTTP/1.1 {code}\r\n"));
        self.phase = Phase::Headers;
        Ok(())
    }

    fn header(&mut self, k: &str, v: &str) -> Result<(), String> {
        if self.phase != Phase::Headers {
            return Err(format!("header in phase {:?}", self.phase));
        }
        self.out.push_str(&format!("{k}: {v}\r\n"));
        Ok(())
    }

    fn body(&mut self, b: &str) -> Result<(), String> {
        if self.phase != Phase::Headers {
            return Err(format!("body in phase {:?}", self.phase));
        }
        self.out.push_str("\r\n");
        self.out.push_str(b);
        self.phase = Phase::Body;
        Ok(())
    }
}

fn main() {
    let mut r = Response::new();
    r.status(200).unwrap();
    r.body("hi").unwrap();
    println!("{:?}", r.header("X-Late", "1")); // Err("header in phase Body")
}
```

▶ Run: `cargo run -p patterns-03-typestate --example s01_runtime_phase_checks`

Every method starts with a guard, every caller has to handle an error that only exists because the API allows the call at all, and the mistake shows up when the code runs (maybe only on a rare path). Typestate removes the guards by making each phase its own type and letting each type expose only the operations that are legal in that phase:

```rust
struct Start { out: String }
struct Headers { out: String }
struct Body { out: String }

impl Start {
    fn new() -> Self { Start { out: String::new() } }

    // Consumes the Start value, returns a Headers value.
    fn status(mut self, code: u16) -> Headers {
        self.out.push_str(&format!("HTTP/1.1 {code}\r\n"));
        Headers { out: self.out }
    }
}

impl Headers {
    fn header(mut self, k: &str, v: &str) -> Headers {
        self.out.push_str(&format!("{k}: {v}\r\n"));
        self
    }

    fn body(mut self, b: &str) -> Body {
        self.out.push_str("\r\n");
        self.out.push_str(b);
        Body { out: self.out }
    }
}

impl Body {
    fn finish(self) -> String { self.out }
}

fn main() {
    let raw = Start::new()
        .status(200)
        .header("Content-Type", "text/plain")
        .body("hi")
        .finish();
    println!("{raw:?}"); // "HTTP/1.1 200\r\nContent-Type: text/plain\r\n\r\nhi"
}
```

▶ Run: `cargo run -p patterns-03-typestate --example s01_typestate_response`

There is no phase field, no guard and no `Result`. A header after the body is not a runtime error any more, it simply is not a method of `Body`:

```rust
struct Headers { out: String }
struct Body { out: String }

impl Headers {
    fn header(mut self, k: &str, v: &str) -> Headers {
        self.out.push_str(&format!("{k}: {v}\r\n"));
        self
    }
    fn body(mut self, b: &str) -> Body {
        self.out.push_str(b);
        Body { out: self.out }
    }
}

fn main() {
    let h = Headers { out: String::new() };
    let b = h.body("hi").header("X-Late", "1");
    println!("{}", b.out);
}
```

▶ Must fail with E0599: [snippets/s01_header_after_body.rs](snippets/s01_header_after_body.rs)

```text
error[E0599]: no method named `header` found for struct `Body` in the current scope
```

### Why moves matter

The second half of the trick is that every transition takes `self` by value. After `h.body("hi")` the variable `h` has been moved and the borrow checker refuses any further use of it. In a language with only references (or with garbage-collected objects) you could keep a handle to the old `Headers` and keep calling methods on it after the body went out. In Rust the old state is gone.

Rust's ownership is *affine*: a value can be used at most once (moved at most once). That is exactly what a state transition needs. It is not *linear* (used exactly once), which is why typestate cannot force you to reach a final state. Section 7 comes back to that.

**Quiz:** A caller keeps the `Headers` value in a variable and tries to send two bodies. What happens?

```rust
struct Headers { out: String }
struct Body { out: String }

impl Headers {
    fn body(mut self, b: &str) -> Body {
        self.out.push_str(b);
        Body { out: self.out }
    }
}

fn main() {
    let h = Headers { out: String::new() };
    let first = h.body("one");
    let second = h.body("two");
    println!("{} {}", first.out, second.out);
}
```

- **A.** Prints `one two`
- **B.** Compile error E0382: use of moved value: `h`
- **C.** Compile error E0599: no method named `body` found
- **D.** It compiles, then panics at runtime

<details>
<summary>Answer</summary>

**B.** Compile error E0382: use of moved value: `h`

Right. `body` takes `self`, so the first call moves `h`. rustc even adds a note pointing at the receiver: "`Headers::body` takes ownership of the receiver `self`, which moves `h`". This is the move semantics doing the second half of typestate's job.

▶ Must fail with E0382: [snippets/quiz_s01_two_bodies.rs](snippets/quiz_s01_two_bodies.rs)

</details>

### The Copy hole

Moves only protect you if the state type is not `Copy`. A derive added for convenience quietly turns "single use" into "use as often as you like":

**Quiz:** A ticket should be redeemable once. Someone derived `Clone, Copy` on the unused state. What does this print?

```rust
#![allow(dead_code)]

#[derive(Clone, Copy, Debug)]
struct Unused { id: u32 }

#[derive(Debug)]
struct Used { id: u32 }

impl Unused {
    fn redeem(self) -> Used { Used { id: self.id } }
}

fn main() {
    let t = Unused { id: 7 };
    let a = t.redeem();
    let b = t.redeem();
    println!("{a:?} {b:?}");
}
```

- **A.** Compile error E0382 on the second `redeem`
- **B.** `Used { id: 7 } Used { id: 7 }`
- **C.** `Used { id: 7 }` and then a panic

<details>
<summary>Answer</summary>

**B.** `Used { id: 7 } Used { id: 7 }`

Right. With `Copy`, passing `t` by value copies it, so `t` is still usable and the ticket is redeemed twice. Never make a typestate type (or a state that is supposed to be consumed) `Copy`, and think twice about `Clone`: cloning a state is a deliberate way to fork it.

▶ Run: `cargo run -p patterns-03-typestate --example quiz_s01_copy_hole`

</details>

<a id="s2"></a>

## Separate types per state vs one generic type with markers

There are two ways to spell the states. The first is what section 1 did: a separate struct per state. The Rust Book's blog-post example (in the chapter on object-oriented design patterns) takes this route with `DraftPost`, `PendingReviewPost` and `Post`. It shines when states hold *different data*:

```rust
struct Draft { body: String }
struct Review { body: String, reviewer: String }
struct Published { body: String, url: String }

impl Draft {
    fn new(body: &str) -> Self { Draft { body: body.to_string() } }
    fn edit(mut self, more: &str) -> Self { self.body.push_str(more); self }
    fn submit(self, reviewer: &str) -> Review {
        Review { body: self.body, reviewer: reviewer.to_string() }
    }
}

impl Review {
    fn reject(self) -> Draft { Draft { body: self.body } }
    fn approve(self) -> Published {
        let slug = self.body.split_whitespace().next().unwrap_or("post").to_lowercase();
        println!("approved by {}", self.reviewer);
        Published { body: self.body, url: format!("/posts/{slug}") }
    }
}

impl Published {
    fn url(&self) -> &str { &self.url }
    fn body(&self) -> &str { &self.body }
}

fn main() {
    let p = Draft::new("Typestate")
        .edit(" in Rust")
        .submit("ana")
        .reject()
        .edit("!")
        .submit("ben")
        .approve(); // prints "approved by ben"
    println!("{} at {}", p.body(), p.url()); // Typestate in Rust! at /posts/typestate
}
```

▶ Run: `cargo run -p patterns-03-typestate --example s02_struct_per_state`

A `Draft` has no URL and no reviewer, and the types say so. The cost is duplication: anything common to all states (an id, an author, a `word_count()` method) has to be written once per struct or factored into a shared inner struct.

### One generic struct, zero-sized markers

When the states share all their data and differ only in which operations are allowed, use one struct with a type parameter for the state. The state types are empty structs (often called markers), and `PhantomData<S>` tells the compiler the struct "uses" `S` without storing one:

```rust
use std::marker::PhantomData;
use std::mem::size_of;

struct Closed;
struct Open;

struct Conn<S> {
    addr: String,
    _state: PhantomData<S>,
}

impl Conn<Closed> {
    fn new(addr: &str) -> Self {
        Conn { addr: addr.to_string(), _state: PhantomData }
    }
    fn open(self) -> Conn<Open> {
        println!("connecting to {}", self.addr);
        Conn { addr: self.addr, _state: PhantomData }
    }
}

impl Conn<Open> {
    fn send(&mut self, msg: &str) { println!("{} <- {msg}", self.addr); }
    fn close(self) -> Conn<Closed> {
        Conn { addr: self.addr, _state: PhantomData }
    }
}

fn main() {
    let c = Conn::new("db:5432");
    let mut c = c.open();       // connecting to db:5432
    c.send("SELECT 1");         // db:5432 <- SELECT 1
    let _c = c.close();

    println!("{}", size_of::<Closed>());            // 0
    println!("{}", size_of::<PhantomData<Open>>()); // 0
    println!("{}", size_of::<Conn<Open>>() == size_of::<String>()); // true
}
```

▶ Run: `cargo run -p patterns-03-typestate --example s02_generic_markers`

The markers cost nothing: `Conn<Open>` has exactly the layout of its `String`. A transition like `open` compiles down to moving the same bytes into a value of a different type, and after optimisation usually to nothing at all. The state lives entirely in the type checker.

> Shadowing (`let mut c = c.open();`) is the idiomatic way to write a chain of transitions over several statements. The name stays the same while the type changes, and the old value is moved out anyway, so nothing can refer to it by accident.

### Markers that carry data

The two approaches combine. Keep the shared data in the generic struct and let the state parameter be a real field whose type differs per state. States that need extra data get it, and markers stay zero-sized:

```rust
struct Disconnected;
struct Connected { session: u64 }

struct Client<S> {
    host: String,
    state: S,
}

impl Client<Disconnected> {
    fn new(host: &str) -> Self { Client { host: host.into(), state: Disconnected } }
    fn connect(self, session: u64) -> Client<Connected> {
        Client { host: self.host, state: Connected { session } }
    }
}

impl Client<Connected> {
    fn session(&self) -> u64 { self.state.session }
}

fn main() {
    let c = Client::new("example.org").connect(42);
    println!("{} session {}", c.host, c.session()); // example.org session 42
}
```

▶ Run: `cargo run -p patterns-03-typestate --example s02_markers_with_data`

Now `session()` needs no `Option` and no `unwrap`: in the `Connected` state the session is always present, and in the `Disconnected` state it does not exist.

**Quiz:** On a 64-bit target, what does this print?

```rust
#![allow(dead_code)]
use std::mem::size_of;

struct Disconnected;
struct Connected { session: u64 }

struct Client<S> { host: String, state: S }

fn main() {
    println!("{} {}", size_of::<Client<Disconnected>>(), size_of::<Client<Connected>>());
}
```

- **A.** `24 24`: state is compile-time only
- **B.** `24 32`
- **C.** `32 32`: every instantiation gets the size of the largest state

<details>
<summary>Answer</summary>

**B.** `24 32`

Right. Each instantiation is its own type with its own layout. `Client<Disconnected>` is just the `String` (24 bytes); `Client<Connected>` adds the `u64`. Unlike an enum, no instantiation pays for the largest state, and there is no discriminant.

▶ Run: `cargo run -p patterns-03-typestate --example quiz_s02_state_sizes`

</details>

**Quiz:** You drop the `PhantomData` field because "the markers are empty anyway". What happens?

```rust
struct Open;

struct Conn<S> {
    addr: String,
}

fn main() {}
```

- **A.** It compiles; `S` is just unused
- **B.** Compile error E0392: type parameter `S` is never used
- **C.** Only a warning about an unused type parameter

<details>
<summary>Answer</summary>

**B.** Compile error E0392: type parameter `S` is never used

Right. Rust rejects unused type parameters on structs (they would leave variance undefined). The help line suggests "using a marker such as `PhantomData`", which is exactly what typestate does.

▶ Must fail with E0392: [snippets/quiz_s02_missing_phantomdata.rs](snippets/quiz_s02_missing_phantomdata.rs)

</details>

<a id="s3"></a>

## Methods per state with impl blocks

With the generic form, each `impl` block is a state's API. Three shapes cover almost everything:

- `impl Conn<Open> { ... }`: methods for exactly one state.
- `impl<S> Conn<S> { ... }`: methods for every state (getters, logging, ids).
- `impl<S: CanSend> Conn<S> { ... }`: methods for a subset of states, selected by a marker trait.

```rust
use std::marker::PhantomData;

struct Idle;
struct Open;
struct Busy;

// States in which sending is allowed.
trait CanSend {}
impl CanSend for Open {}
impl CanSend for Busy {}

struct Conn<S> {
    addr: String,
    sent: u32,
    _s: PhantomData<S>,
}

impl<S> Conn<S> {
    // Available in every state.
    fn addr(&self) -> &str { &self.addr }

    // Private helper used by transitions: same data, new state type.
    fn into_state<T>(self) -> Conn<T> {
        Conn { addr: self.addr, sent: self.sent, _s: PhantomData }
    }
}

impl Conn<Idle> {
    fn new(addr: &str) -> Self { Conn { addr: addr.into(), sent: 0, _s: PhantomData } }
    fn open(self) -> Conn<Open> { self.into_state() }
}

impl Conn<Open> {
    fn begin(self) -> Conn<Busy> { self.into_state() }
}

impl Conn<Busy> {
    fn end(self) -> Conn<Open> { self.into_state() }
}

impl<S: CanSend> Conn<S> {
    fn send(&mut self, msg: &str) {
        self.sent += 1;
        println!("[{}] #{} {msg}", self.addr, self.sent);
    }
}

fn main() {
    let mut c = Conn::new("db").open();
    c.send("ping");                 // [db] #1 ping
    let mut c = c.begin();
    c.send("INSERT");               // [db] #2 INSERT
    let c = c.end();
    println!("{} sent {}", c.addr(), c.sent); // db sent 2
}
```

▶ Run: `cargo run -p patterns-03-typestate --example s03_impl_shapes`

The `into_state` helper is worth copying. Without it, every transition repeats the struct literal with all its fields. Keep it private so that only your module can change states. If it were public, any caller could write `conn.into_state::<Open>()` and skip the real transition.

> Struct update syntax does not work for this: `Conn { _s: PhantomData, ..self }` fails with E0308 (expected `Conn<Open>`, found `Conn<Closed>`), because `..base` must have the same type as the struct being built. Changing the type parameter through `..` is the unstable `type_changing_struct_update` feature. Until then, spell out the fields once in a helper.

### The error in the wrong state

Calling a method in the wrong state gives E0599, and rustc tells you which states do have it:

```rust
use std::marker::PhantomData;

struct Closed;
struct Open;

struct Conn<S> { addr: String, _s: PhantomData<S> }

impl Conn<Closed> {
    fn new(addr: &str) -> Self { Conn { addr: addr.to_string(), _s: PhantomData } }
}

impl Conn<Open> {
    fn send(&mut self, msg: &str) { println!("{} <- {msg}", self.addr); }
}

fn main() {
    let mut c = Conn::new("db:5432");
    c.send("hi");
}
```

▶ Must fail with E0599: [snippets/s03_wrong_state_call.rs](snippets/s03_wrong_state_call.rs)

```text
error[E0599]: no method named `send` found for struct `Conn<Closed>` in the current scope
  --> src/main.rs:18:7
   |
 6 | struct Conn<S> { addr: String, _s: PhantomData<S> }
   | -------------- method `send` not found for this struct
...
18 |     c.send("hi");
   |       ^^^^ method not found in `Conn<Closed>`
   |
   = note: the method was found for `Conn<Open>`
```

That last note is what makes typestate errors readable. When the method exists in several states, the note lists them all ("the method was found for" followed by a bullet per type). Methods selected by a trait bound, like `send` on `impl<S: CanSend>`, give a different E0599 ("the method `send` exists for struct `Conn<Idle>`, but its trait bounds were not satisfied") that names the missing bound. Name your marker traits so that this message reads well.

**Quiz:** Using the `Idle`/`Open`/`Busy` connection above, a helper is written generically over the state. Does it compile?

```rust
use std::marker::PhantomData;

struct Open;
struct Busy;
trait CanSend {}
impl CanSend for Open {}
impl CanSend for Busy {}

struct Conn<S> { sent: u32, _s: PhantomData<S> }

impl<S: CanSend> Conn<S> {
    fn send(&mut self, _msg: &str) { self.sent += 1; }
}

fn ping<S>(c: &mut Conn<S>) {
    c.send("ping");
}

fn main() {
    let mut c: Conn<Open> = Conn { sent: 0, _s: PhantomData };
    ping(&mut c);
    println!("{}", c.sent);
}
```

- **A.** Yes, prints `1`: `main` only calls it with `Open`
- **B.** No, E0599: `send` needs `S: CanSend`, and `ping` doesn't promise that
- **C.** No, E0382 because `c` is moved into `ping`

<details>
<summary>Answer</summary>

**B.** No, E0599: `send` needs `S: CanSend`, and `ping` doesn't promise that

Right. Generic functions are checked once, against their bounds, not per call site. Inside `ping`, `S` could be any type, so the `CanSend`-gated method is not available. Write `fn ping<S: CanSend>(c: &mut Conn<S>)` and it compiles and prints `1`.

▶ Must fail with E0599: [snippets/quiz_s03_generic_helper_bound.rs](snippets/quiz_s03_generic_helper_bound.rs)

</details>

### Transitions that can fail

Real transitions often fail: connecting can time out, a review can be rejected. Return a `Result` whose error side gives the old state back, so the caller can retry without rebuilding everything. std uses the same idea in `Rc::try_unwrap`, which returns `Err(rc)` when it cannot unwrap, and in `String::from_utf8`, whose error owns the original bytes (`FromUtf8Error::into_bytes`).

```rust
#![allow(dead_code)]
use std::marker::PhantomData;

struct Closed;
struct Open;
struct Conn<S> { addr: String, _s: PhantomData<S> }

#[derive(Debug)]
struct ConnectError(String);

impl Conn<Closed> {
    fn new(addr: &str) -> Self { Conn { addr: addr.into(), _s: PhantomData } }

    fn open(self) -> Result<Conn<Open>, (Conn<Closed>, ConnectError)> {
        if self.addr.ends_with(":0") {
            let e = ConnectError(format!("bad port in {}", self.addr));
            return Err((self, e));
        }
        Ok(Conn { addr: self.addr, _s: PhantomData })
    }

    fn set_addr(mut self, addr: &str) -> Self { self.addr = addr.into(); self }
}

fn main() {
    let c = Conn::new("db:0");
    let open = match c.open() {
        Ok(o) => o,
        Err((closed, e)) => {
            println!("retrying after {e:?}"); // retrying after ConnectError("bad port in db:0")
            match closed.set_addr("db:5432").open() {
                Ok(o) => o,
                Err((_, e)) => panic!("second try failed: {e:?}"),
            }
        }
    };
    println!("open: {}", open.addr); // open: db:5432
}
```

▶ Run: `cargo run -p patterns-03-typestate --example s03_fallible_transition`

<a id="s4"></a>

## Sealed state traits

With `struct Conn<S>` and no bound, `Conn<String>` and `Conn<MyState>` are valid types. That is mostly harmless (nobody can construct one without your constructors), but it makes generic code vague: a bound like `S: State` is what lets `impl<S: State>` methods read per-state information. Once `State` is a public trait, though, downstream crates can implement it for their own types and smuggle new states into your generic code. (They cannot add inherent `impl Conn<TheirType>` blocks; those must live in the defining crate.) To close the set, use a sealed trait: a public trait with a supertrait that lives in a private module.

```rust
mod conn {
    use std::fmt;
    use std::marker::PhantomData;

    mod sealed {
        pub trait Sealed {}
    }

    pub trait State: sealed::Sealed {
        const NAME: &'static str;
        const CAN_SEND: bool;
    }

    pub struct Closed;
    pub struct Open;

    impl sealed::Sealed for Closed {}
    impl sealed::Sealed for Open {}

    impl State for Closed {
        const NAME: &'static str = "closed";
        const CAN_SEND: bool = false;
    }
    impl State for Open {
        const NAME: &'static str = "open";
        const CAN_SEND: bool = true;
    }

    pub struct Conn<S: State> {
        addr: String,
        _s: PhantomData<S>,
    }

    impl Conn<Closed> {
        pub fn new(addr: &str) -> Self { Conn { addr: addr.into(), _s: PhantomData } }
        pub fn open(self) -> Conn<Open> { Conn { addr: self.addr, _s: PhantomData } }
    }

    impl<S: State> Conn<S> {
        pub fn state_name(&self) -> &'static str { S::NAME }
    }

    // Debug without requiring S: Debug (see the quiz below).
    impl<S: State> fmt::Debug for Conn<S> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "Conn<{}>({})", S::NAME, self.addr)
        }
    }
}

use conn::{Conn, State};

fn report<S: State>(c: &Conn<S>) -> String {
    format!("{} (can send: {})", c.state_name(), S::CAN_SEND)
}

fn main() {
    let c = Conn::new("db");
    println!("{c:?} {}", report(&c)); // Conn<closed>(db) closed (can send: false)
    let c = c.open();
    println!("{c:?} {}", report(&c)); // Conn<open>(db) open (can send: true)
}
```

▶ Run: `cargo run -p patterns-03-typestate --example s04_sealed_state_trait`

Associated constants (or associated functions) on the state trait give each state compile-time metadata: a display name, a protocol code, a flag. Generic code reads them through the type parameter (`S::NAME`), with no runtime tag. The `S: State` bound on the struct itself is optional; many crates put it only on the impls. Putting it on the struct documents the closed set but forces the bound to be repeated on every `impl`.

Outside the module, nobody can add a state:

```rust
mod conn {
    mod sealed { pub trait Sealed {} }
    pub trait State: sealed::Sealed { const NAME: &'static str; }
    pub struct Closed;
    impl sealed::Sealed for Closed {}
    impl State for Closed { const NAME: &'static str = "closed"; }
}

struct Hacked;
impl conn::State for Hacked { const NAME: &'static str = "hacked"; }

fn main() {}
```

▶ Must fail with E0277: [snippets/s04_outside_state_rejected.rs](snippets/s04_outside_state_rejected.rs)

```text
error[E0277]: the trait bound `Hacked: Sealed` is not satisfied
...
   = note: `State` is a "sealed trait", because to implement it you also need to implement `conn::sealed::Sealed`, which is not accessible; this is usually done to force you to use one of the provided types that already implement it
```

rustc recognises the pattern and says so in the note. Trying to implement `conn::sealed::Sealed` directly fails earlier, with E0603 (module `sealed` is private). The Rust API Guidelines describe this technique under "Sealed traits protect against downstream implementations" (C-SEALED).

**Quiz:** Instead of writing trait impls by hand, you derive `Clone`. The markers are plain unit structs without derives. What happens?

```rust
use std::marker::PhantomData;

struct Open;

#[derive(Clone)]
struct Conn<S> { id: u32, _s: PhantomData<S> }

fn main() {
    let c: Conn<Open> = Conn { id: 1, _s: PhantomData };
    let d = c.clone();
    println!("{}", d.id);
}
```

- **A.** Prints `1`: `PhantomData<S>` is always `Clone`
- **B.** E0599: the method `clone` exists for struct `Conn<Open>`, but its trait bounds were not satisfied
- **C.** E0277 at the `#[derive(Clone)]` line

<details>
<summary>Answer</summary>

**B.** E0599: the method `clone` exists for struct `Conn<Open>`, but its trait bounds were not satisfied

Right. `#[derive(Clone)]` generates `impl<S: Clone> Clone for Conn<S>`, bounding every type parameter even when the field is only `PhantomData<S>`. `Open` isn't `Clone`, so `Conn<Open>` isn't either. rustc's help says "consider manually implementing the trait to avoid undesired bounds". Same story for `Debug`, `PartialEq`, `Default` and `Hash`.

▶ Must fail with E0599: [snippets/quiz_s04_derive_clone_bounds.rs](snippets/quiz_s04_derive_clone_bounds.rs)

</details>

**Quiz:** What does this print?

```rust
trait State { const CODE: u8; fn label() -> String { format!("state-{}", Self::CODE) } }
struct A;
struct B;
impl State for A { const CODE: u8 = 1; }
impl State for B { const CODE: u8 = 2; fn label() -> String { "bee".into() } }

fn show<S: State>() -> String { format!("{}:{}", S::CODE, S::label()) }

fn main() {
    println!("{} {}", show::<A>(), show::<B>());
}
```

- **A.** `1:state-1 2:bee`
- **B.** `1:state-1 2:state-2`
- **C.** Compile error: `show` has no value argument to infer `S` from

<details>
<summary>Answer</summary>

**A.** `1:state-1 2:bee`

Right. Associated consts and functions are resolved per type at compile time. `B` overrides the default `label`; `A` uses it with its own `CODE`. The turbofish supplies `S` since there is no argument to infer it from.

▶ Run: `cargo run -p patterns-03-typestate --example quiz_s04_assoc_consts`

</details>

<a id="s5"></a>

## Typestate builders: required fields at compile time

A conventional builder, like the runtime-validated ones in the [builder deep dive](../02-builder/README.md), checks required fields when you call `build()` and returns a `Result` if, say, the URL is missing. A typestate builder makes forgetting the URL a compile error instead. Each required field gets a type parameter that starts as a "missing" marker and becomes a "present" type when the setter runs. `build()` exists only when every parameter is in its present form.

```rust
#![allow(dead_code)]

struct NoUrl;
struct Url(String);

struct ClientBuilder<U> {
    url: U,
    timeout_secs: u64,
    retries: u32,
}

#[derive(Debug)]
struct Client {
    url: String,
    timeout_secs: u64,
    retries: u32,
}

impl ClientBuilder<NoUrl> {
    fn new() -> Self {
        ClientBuilder { url: NoUrl, timeout_secs: 30, retries: 3 }
    }
    // Only callable once: it is not defined on ClientBuilder<Url>.
    fn url(self, url: &str) -> ClientBuilder<Url> {
        ClientBuilder { url: Url(url.to_string()), timeout_secs: self.timeout_secs, retries: self.retries }
    }
}

// Optional settings work in any state.
impl<U> ClientBuilder<U> {
    fn timeout_secs(mut self, s: u64) -> Self { self.timeout_secs = s; self }
    fn retries(mut self, n: u32) -> Self { self.retries = n; self }
}

impl ClientBuilder<Url> {
    fn build(self) -> Client {
        Client { url: self.url.0, timeout_secs: self.timeout_secs, retries: self.retries }
    }
}

fn main() {
    let c = ClientBuilder::new()
        .timeout_secs(5)       // optional, before the URL
        .url("https://example.org")
        .retries(0)            // optional, after the URL
        .build();              // no Result, no unwrap
    println!("{c:?}");
    // Client { url: "https://example.org", timeout_secs: 5, retries: 0 }
}
```

▶ Run: `cargo run -p patterns-03-typestate --example s05_typestate_builder`

Note that the "present" type holds the value (`Url(String)`), so `build` reads `self.url.0` with no `Option` and no `unwrap`. The marker-with-data trick from section 2 is what removes the last runtime check.

**Quiz:** What happens if the caller forgets `.url(...)`?

```rust
struct NoUrl;
struct Url(String);
struct ClientBuilder<U> { url: U, timeout_secs: u64 }
struct Client { url: String, timeout_secs: u64 }

impl ClientBuilder<NoUrl> {
    fn new() -> Self { ClientBuilder { url: NoUrl, timeout_secs: 30 } }
}
impl<U> ClientBuilder<U> {
    fn timeout_secs(mut self, s: u64) -> Self { self.timeout_secs = s; self }
}
impl ClientBuilder<Url> {
    fn build(self) -> Client { Client { url: self.url.0, timeout_secs: self.timeout_secs } }
}

fn main() {
    let c = ClientBuilder::new().timeout_secs(5).build();
    println!("{} {}", c.url, c.timeout_secs);
}
```

- **A.** It panics in `build`
- **B.** It builds a client with an empty URL
- **C.** E0599: no method named `build` found for struct `ClientBuilder<NoUrl>`, with a note that it exists for `ClientBuilder<Url>`

<details>
<summary>Answer</summary>

**C.** E0599: no method named `build` found for struct `ClientBuilder<NoUrl>`, with a note that it exists for `ClientBuilder<Url>`

Right. The type of `ClientBuilder::new().timeout_secs(5)` is still `ClientBuilder<NoUrl>`, which has no `build`. The note "the method was found for `ClientBuilder<Url>`" points at the missing step, which is why the parameter and marker names matter.

▶ Must fail with E0599: [snippets/quiz_s05_forgot_url.rs](snippets/quiz_s05_forgot_url.rs)

</details>

**Quiz:** A caller sets the URL twice, perhaps to override a default. What happens?

```rust
struct NoUrl;
struct Url(String);
struct ClientBuilder<U> { url: U }

impl ClientBuilder<NoUrl> {
    fn new() -> Self { ClientBuilder { url: NoUrl } }
    fn url(self, url: &str) -> ClientBuilder<Url> { ClientBuilder { url: Url(url.into()) } }
}
impl ClientBuilder<Url> {
    fn build(self) -> String { self.url.0 }
}

fn main() {
    let u = ClientBuilder::new().url("http://a").url("http://b").build();
    println!("{u}");
}
```

- **A.** Prints `http://b`: the last setter wins
- **B.** Prints `http://a`: the first setter wins
- **C.** E0599: no method named `url` found for struct `ClientBuilder<Url>`

<details>
<summary>Answer</summary>

**C.** E0599: no method named `url` found for struct `ClientBuilder<Url>`

Right. `url` is defined only on `ClientBuilder<NoUrl>`, so a second call does not exist. Whether that is a feature (no silent overrides) or a nuisance (layered defaults) is a design decision. If overriding should be allowed, also define `url` on `impl<U> ClientBuilder<U>` returning `ClientBuilder<Url>`, and drop the one on `NoUrl`.

▶ Must fail with E0599: [snippets/quiz_s05_url_twice.rs](snippets/quiz_s05_url_twice.rs)

</details>

### Several required fields

Give each required field its own parameter so they can be set in any order: `Builder<H, P>` with setters on `impl<P> Builder<Missing, P>` and `impl<H> Builder<H, Missing>`. Exercise 3 builds exactly that. A single linear chain of states (`NeedHost` then `NeedPort` then `Ready`) is simpler to write but forces an order on the caller.

### Runtime or typestate builder?

| Question | Runtime-validated builder | Typestate builder |
|---|---|---|
| Missing required field | `Err` from `build()` at runtime | Compile error at the call site |
| Fields chosen from config or user input | Natural: `if let Some(u) = cfg.url { b = b.url(u) }` | Awkward: each branch has a different type, so `b = b.url(..)` in an `if` does not type-check |
| Cross-field rules ("retries > 0 needs a timeout") | Easy, one check in `build` | Usually still a runtime check |
| Storing a half-built builder in a struct | Easy, one type | Must name the state type, or be generic |
| API surface and docs | One type, simple rustdoc | Several impl blocks, noisier rustdoc |

The crates `typed-builder` and `bon` generate compile-time-checked builders like this from a derive or attribute, so you rarely need to hand-write the type parameters for a large struct. For one or two required fields, writing it by hand (as above) is short and keeps error messages readable.

<a id="s6"></a>

## When the state is only known at runtime

Typestate needs the compiler to know the state at every point in the program. That breaks the moment the state depends on data: a reconnect loop, a protocol message that may or may not succeed, a collection of connections in mixed states. Different states are different types, so they cannot share a variable or a `Vec`:

```rust
use std::marker::PhantomData;

struct Draft;
struct Published;
struct Post<S> { body: String, _s: PhantomData<S> }

fn main() {
    let a: Post<Draft> = Post { body: "a".into(), _s: PhantomData };
    let b: Post<Published> = Post { body: "b".into(), _s: PhantomData };
    let posts = vec![a, b];
    println!("{}", posts.len());
}
```

▶ Must fail with E0308: [snippets/s06_mixed_states_vec.rs](snippets/s06_mixed_states_vec.rs)

```text
error[E0308]: mismatched types
  --> src/main.rs:10:25
   |
10 |     let posts = vec![a, b];
   |                         ^ expected `Post<Draft>`, found `Post<Published>`
   |
   = note: expected struct `Post<Draft>`
              found struct `Post<Published>`
```

The fix is to wrap the typed states in an enum at the boundary where static knowledge ends. Inside each arm you are back in typestate land with the full compile-time API; the enum only says "one of these".

```rust
use std::marker::PhantomData;

struct Closed;
struct Open;

struct Conn<S> { addr: String, _s: PhantomData<S> }

impl<S> Conn<S> {
    fn into_state<T>(self) -> Conn<T> { Conn { addr: self.addr, _s: PhantomData } }
}
impl Conn<Closed> {
    fn new(addr: &str) -> Self { Conn { addr: addr.into(), _s: PhantomData } }
    fn open(self) -> Conn<Open> { self.into_state() }
}
impl Conn<Open> {
    fn send(&self, msg: &str) -> String { format!("{} <- {msg}", self.addr) }
    fn close(self) -> Conn<Closed> { self.into_state() }
}

enum Cmd { Open, Close, Send(String) }

// The runtime boundary.
enum AnyConn {
    Closed(Conn<Closed>),
    Open(Conn<Open>),
}

impl AnyConn {
    fn name(&self) -> &'static str {
        match self { AnyConn::Closed(_) => "closed", AnyConn::Open(_) => "open" }
    }

    // A data-driven transition: consumes the enum, returns a new one.
    // On error the connection comes back unchanged.
    fn apply(self, cmd: &Cmd) -> Result<AnyConn, (AnyConn, String)> {
        match (self, cmd) {
            (AnyConn::Closed(c), Cmd::Open) => Ok(AnyConn::Open(c.open())),
            (AnyConn::Open(c), Cmd::Close) => Ok(AnyConn::Closed(c.close())),
            (AnyConn::Open(c), Cmd::Send(msg)) => {
                println!("{}", c.send(msg));
                Ok(AnyConn::Open(c))
            }
            (other, _) => {
                let err = format!("invalid command while {}", other.name());
                Err((other, err))
            }
        }
    }
}

fn main() {
    let mut pool = vec![
        AnyConn::Closed(Conn::new("a")),
        AnyConn::Open(Conn::new("b").open()),
    ];
    let cmds = [Cmd::Open, Cmd::Send("hello".into()), Cmd::Open, Cmd::Close];
    for cmd in &cmds {
        // Round-robin: take the first connection, put it back at the end.
        let conn = pool.remove(0);
        match conn.apply(cmd) {
            Ok(c) => pool.push(c),
            Err((c, e)) => {
                println!("error: {e}");
                pool.push(c);
            }
        }
    }
    let names: Vec<_> = pool.iter().map(AnyConn::name).collect();
    println!("{names:?}");
}
```

▶ Run: `cargo run -p patterns-03-typestate --example s06_enum_boundary`

```text
b <- hello
error: invalid command while open
["open", "closed"]
```

Trace it: `a` opens and moves to the back; `b` (already open) sends `hello`; `a` is asked to open again and the catch-all arm rejects it, handing the connection back unchanged; `b` closes. Notice the division of labour: the typed API still decides what each state can do (`c.send` only type-checks in the `Open` arm), while the enum is the single place where an invalid command can be represented at all.

**Quiz:** The enum boundary brings back something typestate gave you for free: exhaustiveness. This version of `apply` has no catch-all arm. What happens?

```rust
use std::marker::PhantomData;

struct Closed;
struct Open;
struct Conn<S> { _s: PhantomData<S> }

impl Conn<Closed> { fn open(self) -> Conn<Open> { Conn { _s: PhantomData } } }
impl Conn<Open> { fn close(self) -> Conn<Closed> { Conn { _s: PhantomData } } }

enum Cmd { Open, Close }
enum AnyConn { Closed(Conn<Closed>), Open(Conn<Open>) }

fn apply(c: AnyConn, cmd: Cmd) -> AnyConn {
    match (c, cmd) {
        (AnyConn::Closed(c), Cmd::Open) => AnyConn::Open(c.open()),
        (AnyConn::Open(c), Cmd::Close) => AnyConn::Closed(c.close()),
        (AnyConn::Open(c), Cmd::Open) => AnyConn::Open(c),
    }
}

fn main() {
    let c = apply(AnyConn::Closed(Conn { _s: PhantomData }), Cmd::Open);
    println!("{}", matches!(c, AnyConn::Open(_)));
}
```

- **A.** Prints `true`
- **B.** Compile error E0004: non-exhaustive patterns: `(AnyConn::Closed(\_), Cmd::Close)` not covered
- **C.** It compiles, and closing a closed connection panics at runtime

<details>
<summary>Answer</summary>

**B.** Compile error E0004: non-exhaustive patterns: `(AnyConn::Closed(\_), Cmd::Close)` not covered

Right. Matching on the `(state, command)` pair makes the compiler enumerate every combination, so a transition you forgot to decide about is a compile error. That is the runtime counterpart of typestate's guarantee: you must say what happens for each pair, even if the answer is "reject it".

▶ Must fail with E0004: [snippets/quiz_s06_missing_arm.rs](snippets/quiz_s06_missing_arm.rs)

</details>

### Where the boundary goes

The enum is the seam between static and dynamic. Keep it as thin as possible: parse or receive data, match on the enum once, and run the rest of the logic on concrete typed states. If almost every function ends up matching on `AnyConn`, the typestate layer is not paying for itself, and a plain enum state machine (the [State deep dive](../06-state/README.md)) is the better design.

A trait object is the other way to put mixed states in one collection: `Vec<Box<dyn Describe>>` works for operations every state shares. It does not work for transitions, because a transition consumes `self` and returns a *different* type, which a trait method cannot express without erasing the type again (`fn next(self: Box<Self>) -> Box<dyn State>`). That erased form is the classic State pattern, covered on its own page.

<a id="s7"></a>

## Real-world uses, must\_use and Drop

### Where you meet typestate

- **Embedded HALs.** Many hardware abstraction crates in the embedded Rust ecosystem encode a GPIO pin's mode in its type. A pin starts in a default mode, and methods such as `into_push_pull_output()` consume it and return a pin whose type records the output mode. Methods for driving the pin high or low are only offered on pins in an output mode, so driving a pin you configured as an input is a compile error. Since the mode markers are zero-sized, tracking the mode costs nothing at runtime.
- **Serialization protocols.** serde's `Serializer::serialize_struct` consumes the serializer and returns a different type (the associated `SerializeStruct`) whose methods are field-level ones such as `serialize_field`, plus `end(self)` to finish. While a struct is being written you cannot accidentally start a sequence on the same serializer, because you no longer have it.
- **Construction instead of states.** std mostly avoids typestate by not having the invalid states at all. A `std::net::TcpStream` is obtained from `connect`, from `accept` on a listener, or by converting an existing OS socket, so there is no "unconnected socket" type with a `send` method that could fail. That is the degenerate, best case of typestate: one state, enforced by the constructor.
- **Session types.** Research and some crates use typestate to encode entire communication protocols ("send a u32, then receive a String, then close"), so each endpoint can only perform the next step of the protocol. These are elegant but heavy on generics.
- **Builders.** `typed-builder` and `bon`, as above.

### The "must call finish" problem

Typestate prevents calling the wrong method. It cannot make you call the *last* one. Because Rust types are affine, dropping a value in any state is always allowed: a transaction in the `Active` state can simply go out of scope without `commit()` or `rollback()`. Two tools help.

**#[must\_use]** on transitions (or on the state types) turns "silently discarded the new state" into a warning:

```rust
use std::marker::PhantomData;

struct Draft;
struct Review;
struct Post<S> { body: String, _s: PhantomData<S> }

impl Post<Draft> {
    #[must_use = "submitting returns the post in its new state"]
    fn submit(self) -> Post<Review> { Post { body: self.body, _s: PhantomData } }
}

fn main() {
    let p: Post<Draft> = Post { body: "a".into(), _s: PhantomData };
    p.submit(); // the reviewed post is dropped on the spot
}
```

▶ Compiles with a warning: [snippets/s07_must_use_transition.rs](snippets/s07_must_use_transition.rs)

```text
warning: unused return value of `Post::<Draft>::submit` that must be used
  --> src/main.rs:14:5
   |
14 |     p.submit(); // the reviewed post is dropped on the spot
   |     ^^^^^^^^^^
   |
   = note: submitting returns the post in its new state
   = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
```

Putting `#[must_use = "..."]` on the struct itself covers every function that returns it, at the cost of also warning in places where discarding is fine. It only catches the value being thrown away in an expression statement. Binding it to a named variable satisfies the lint even if the variable is never used again (an unused `x` still gets the ordinary `unused_variables` warning, `_x` gets nothing), and `let _ = ...` is the explicit opt-out.

**Drop** is the runtime backstop: a destructor can roll back, log, or (in debug builds) panic when the value dies in a non-final state. This is where typestate collides with ownership, in two ways.

**Quiz:** You want only open connections to close their socket on drop, so you write a `Drop` impl for just that state. What happens?

```rust
use std::marker::PhantomData;

struct Open;
struct Closed;
struct Conn<S> { addr: String, _s: PhantomData<S> }

impl Drop for Conn<Open> {
    fn drop(&mut self) { println!("closing {}", self.addr); }
}

fn main() {
    let _c: Conn<Closed> = Conn { addr: "db".into(), _s: PhantomData };
}
```

- **A.** Compiles; prints nothing because `_c` is `Closed`
- **B.** E0366: `Drop` impls cannot be specialized
- **C.** E0599: no method named `drop` found for struct `Conn<Closed>`

<details>
<summary>Answer</summary>

**B.** E0366: `Drop` impls cannot be specialized

Right. A `Drop` impl must cover the type with the same generic parameters as its definition: `impl<S> Drop for Conn<S>`. Per-state cleanup has to dispatch inside that one impl (for example on an associated const of a `State` trait) or live in a field that only some states have.

▶ Must fail with E0366: [snippets/quiz_s07_specialized_drop.rs](snippets/quiz_s07_specialized_drop.rs)

</details>

The second collision: once `Conn<S>` implements `Drop`, transitions can no longer move fields out of `self`, because that would leave a half-empty value for the destructor to see:

```rust
use std::marker::PhantomData;

struct Open;
struct Closed;
struct Conn<S> { addr: String, _s: PhantomData<S> }

impl<S> Drop for Conn<S> {
    fn drop(&mut self) { println!("drop {}", self.addr); }
}

impl Conn<Closed> {
    fn open(self) -> Conn<Open> {
        Conn { addr: self.addr, _s: PhantomData }
    }
}

fn main() {}
```

▶ Must fail with E0509: [snippets/s07_drop_blocks_moves.rs](snippets/s07_drop_blocks_moves.rs)

```text
error[E0509]: cannot move out of type `Conn<Closed>`, which implements the `Drop` trait
```

The clean fix is to put the destructor on an inner resource that moves from state to state, and keep the typestate wrapper itself free of `Drop`. The inner value can also remember whether the protocol finished properly:

```rust
use std::marker::PhantomData;

struct Handle { name: String, finished: bool }

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.finished {
            println!("{}: dropped before commit, rolling back", self.name);
        }
    }
}

struct Active;
struct Prepared;

#[must_use = "a transaction must be committed, or it rolls back on drop"]
struct Txn<S> { h: Handle, _s: PhantomData<S> }

impl Txn<Active> {
    fn begin(name: &str) -> Self {
        Txn { h: Handle { name: name.into(), finished: false }, _s: PhantomData }
    }
    fn prepare(self) -> Txn<Prepared> {
        Txn { h: self.h, _s: PhantomData } // moving h is fine: Txn has no Drop
    }
}

impl Txn<Prepared> {
    fn commit(mut self) {
        self.h.finished = true;
        println!("{}: committed", self.h.name);
    }
}

fn main() {
    Txn::begin("t1").prepare().commit(); // t1: committed
    {
        let _t = Txn::begin("t2").prepare();
    } // t2: dropped before commit, rolling back
}
```

▶ Run: `cargo run -p patterns-03-typestate --example s07_txn_rollback_on_drop`

This combination is the practical answer to "must call finish": typestate rules out wrong orderings at compile time, `#[must_use]` catches the obvious discard, and `Drop` handles the rest at runtime. It is the same idea as the RAII guards on the [next page](../04-raii/README.md). Some crates go further with a "drop bomb" that panics in `Drop` unless defused; that turns a forgotten `commit` into a loud failure, but panicking in a destructor during unwinding aborts the process, so keep it to debug builds or tests.

**Quiz:** In the transaction example above, you add `let _ = Txn::begin("t3");` as a new first line of `main`. What does that line do?

- **A.** Prints nothing until the end of `main`, and rustc warns with unused\_must\_use
- **B.** Prints `t3: dropped before commit, rolling back` immediately, with no warning
- **C.** A compile error: `#[must_use]` values cannot be bound to `_`

<details>
<summary>Answer</summary>

**B.** Prints `t3: dropped before commit, rolling back` immediately, with no warning

Right. `let _ = expr` is the explicit "I know, discard it" form, so `unused_must_use` stays quiet. The value is dropped immediately (a `_` pattern does not bind), and the inner `Handle`'s destructor prints the rollback line.

</details>

<a id="s8"></a>

## Costs and limits

Typestate is free at runtime but not free in the source. Know the bill before you adopt it.

- **Type explosion.** Every state is a type, every transition a method returning a new type, and every function that accepts "a connection in any of these states" needs a generic parameter and bound. APIs with ten states and thirty transitions become a maze of impl blocks.
- **Combinatorial states.** Independent dimensions multiply. A request that can be authenticated or not, compressed or not and signed or not has 8 combinations. Encoding that as one parameter with 8 marker types is unmaintainable. Use one parameter per independent dimension (`Req<A, C, S>`) so each setter only touches its own parameter, as the multi-field builder does.
- **Error messages.** Mistakes surface as E0599 or E0308 mentioning `Conn<Busy>` or `Builder<Missing, Set<String>>`. With good marker names the "method was found for" note is helpful; with five parameters it is not. Users of your crate also see these types in rustdoc.
- **Monomorphization.** Each `impl<S>` method is compiled once per state it is used with. For big shared methods, move the body into a non-generic private function and keep the generic method as a thin wrapper.
- **Branching.** `if cond { c = c.open() }` does not type-check because the two branches leave `c` with different types. Anything conditional pushes you to the enum boundary from section 6.

**Quiz:** Does this compile?

```rust
use std::marker::PhantomData;

struct Closed;
struct Open;
struct Conn<S> { _s: PhantomData<S> }

impl Conn<Closed> {
    fn open(self) -> Conn<Open> { Conn { _s: PhantomData } }
}

fn main() {
    let eager = std::env::args().count() > 1;
    let mut c = Conn::<Closed> { _s: PhantomData };
    if eager {
        c = c.open();
    }
    let _ = c;
}
```

- **A.** Yes, `c` is mutable
- **B.** No, E0308 mismatched types: expected `Conn<Closed>`, found `Conn<Open>`
- **C.** No, E0382: `c` was moved by `open`

<details>
<summary>Answer</summary>

**B.** No, E0308 mismatched types: expected `Conn<Closed>`, found `Conn<Open>`

Right. `mut` lets you assign a new value of the *same* type. `c` has type `Conn<Closed>` and `c.open()` is `Conn<Open>`. A variable's type cannot depend on a runtime condition; wrap the states in an enum if it must.

▶ Must fail with E0308: [snippets/quiz_s08_conditional_transition.rs](snippets/quiz_s08_conditional_transition.rs)

</details>

### Const generic flags

For simple yes/no states, a `const bool` parameter replaces a pair of marker types. It reads well for flags and lets one generic impl compute with the value:

```rust
struct Request<const AUTHED: bool> {
    path: String,
    token: Option<String>,
}

impl Request<false> {
    fn new(path: &str) -> Self { Request { path: path.into(), token: None } }
    fn auth(self, token: &str) -> Request<true> {
        Request { path: self.path, token: Some(token.into()) }
    }
}

impl Request<true> {
    fn send_private(&self) -> String {
        format!("GET {} (token {})", self.path, self.token.as_deref().unwrap_or("?"))
    }
}

impl<const AUTHED: bool> Request<AUTHED> {
    fn send_public(&self) -> String {
        format!("GET {} (authed: {AUTHED})", self.path)
    }
}

fn main() {
    let r = Request::new("/status");
    println!("{}", r.send_public());   // GET /status (authed: false)
    let r = r.auth("s3cret");
    println!("{}", r.send_public());   // GET /status (authed: true)
    println!("{}", r.send_private());  // GET /status (token s3cret)
}
```

▶ Run: `cargo run -p patterns-03-typestate --example s08_const_bool_flag`

The limits: stable Rust only accepts integers, `bool` and `char` as const generic parameter types (an enum like `const S: ConnState` needs the unstable `adt_const_params` feature), and a const flag cannot carry data the way `Url(String)` did in the builder. Notice the `token: Option<String>` above: even in `Request<true>` the compiler does not know it is `Some`, so an `unwrap`-like fallback crept back in. A marker type `Authed(String)` would have avoided that.

**Quiz:** Which of these declarations compiles on stable Rust 1.97?

- **A.** `enum Mode { A, B } struct Pin<const M: Mode>;`
- **B.** `struct Pin<const NAME: &'static str>;`
- **C.** `struct Pin<const OUTPUT: bool, const N: u8>;`

<details>
<summary>Answer</summary>

**C.** `struct Pin<const OUTPUT: bool, const N: u8>;`

Right. Integer, `bool` and `char` const parameters are stable; for the other two rustc says "`Mode` is forbidden as the type of a const generic parameter" (likewise for `&'static str`) with the note "the only supported types are integers, `bool`, and `char`". Multiple const parameters are fine.

</details>

### When an enum state machine is better

Typestate fits when the sequence of states is known when you write the code: protocol handshakes, builders, hardware configuration, resource lifecycles inside one function. Prefer a plain enum (the [State deep dive](../06-state/README.md)) when:

- the next state depends on runtime data (network messages, user input, retries with backoff);
- objects in different states must live together in collections, be stored in a struct field, or be serialized;
- there are many states and transitions, especially a graph with cycles that is driven by an event loop;
- the cost of a mistake is low and a `Result` is good enough.

The two also combine: a typed core API for code that knows the state, and an enum wrapper (section 6) for the event loop. Many good designs have both.

**Quiz:** A chat client reacts to server messages: `Connecting`, `Authenticating`, `Ready`, `Reconnecting`, each entered when a particular frame arrives. Which design fits best for the client's main loop?

- **A.** Typestate: `Client<Connecting>`, `Client<Ready>`, ... with one transition method per frame
- **B.** An enum state machine (possibly holding typed states inside its variants)
- **C.** A `const bool` per state on one struct

<details>
<summary>Answer</summary>

**B.** An enum state machine (possibly holding typed states inside its variants)

Right. The next state depends on which frame arrives, so the loop holds "one of these" in a single variable. An enum expresses that directly. Typed states can still be used inside each arm for the parts of the protocol that are sequential (like a handshake).

</details>

<a id="s9"></a>

## Exercises

Work in [src/exercises.rs](src/exercises.rs): the types and method signatures are given (the tests need them to compile), the bodies are `todo!()`. Check your work with `cargo test -p patterns-03-typestate`. The reference solution is [src/solutions.rs](src/solutions.rs), tested with `cargo test -p patterns-03-typestate --features solutions`; its `compile_fail` doctests check the compile-time half of each exercise (for example that `Door<Locked>` has no `open`).

### 1. A door with three states [Level 1]

Model a door that is `Closed`, `Open` or `Locked` as `Door<S>` with zero-sized markers. Allowed transitions: `Closed` to `Open` (`open`), `Open` to `Closed` (`close`), `Closed` to `Locked` (`lock`), `Locked` to `Closed` (`unlock`). Every transition appends its name to a `log: Vec<&'static str>` carried along. Add a `log()` getter available in every state. Check that `Door<Locked>` has no `open` (try it, then delete the line).

<details>
<summary>Hint</summary>

Write a private `impl<S> Door<S> { fn go<T>(mut self, step: &'static str) -> Door<T> }` that pushes to the log and rebuilds the struct with a new `PhantomData`. Each transition is then one line.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod door {
    use std::marker::PhantomData;

    pub struct Closed;
    pub struct Open;
    pub struct Locked;

    pub struct Door<S> {
        log: Vec<&'static str>,
        _s: PhantomData<S>,
    }

    impl<S> Door<S> {
        // Private: only this module can change the state.
        fn go<T>(mut self, step: &'static str) -> Door<T> {
            self.log.push(step);
            Door {
                log: self.log,
                _s: PhantomData,
            }
        }

        /// The names of the transitions taken so far, in order.
        pub fn log(&self) -> &[&'static str] {
            &self.log
        }
    }

    impl Door<Closed> {
        /// A new closed door with an empty log.
        pub fn new() -> Self {
            Door {
                log: Vec::new(),
                _s: PhantomData,
            }
        }
        pub fn open(self) -> Door<Open> {
            self.go("open")
        }
        pub fn lock(self) -> Door<Locked> {
            self.go("lock")
        }
    }

    impl Default for Door<Closed> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Door<Open> {
        pub fn close(self) -> Door<Closed> {
            self.go("close")
        }
    }

    impl Door<Locked> {
        pub fn unlock(self) -> Door<Closed> {
            self.go("unlock")
        }
    }
}
```

▶ This is module `door` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-03-typestate --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

The generic helper does the bookkeeping once; the per-state impls only decide which transitions exist. The size test in `tests/exercises.rs` confirms the state costs nothing.

</details>

### 2. Sealed states with metadata [Level 2]

Put a `Job<S>` in a module `job` with states `Queued`, `Running` and `Done`. Seal a public `State` trait with a `const NAME: &'static str`. Implement `Debug` by hand so a job prints as `Job#7<running>`, without requiring the markers to implement `Debug`. Add a marker trait `Cancellable` implemented for `Queued` and `Running` only, and a `cancel(self) -> Job<Done>` available exactly in those states. Transitions: `start` (`Queued` to `Running`), `finish` (`Running` to `Done`).

<details>
<summary>Hint</summary>

`Cancellable` can itself have `State` as a supertrait, so `impl<S: Cancellable> Job<S>` can still use `S::NAME`. For Debug: `impl<S: State> fmt::Debug for Job<S>` using `write!(f, "Job#{}<{}>", self.id, S::NAME)`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod job {
    use std::fmt;
    use std::marker::PhantomData;

    mod sealed {
        pub trait Sealed {}
    }

    pub trait State: sealed::Sealed {
        const NAME: &'static str;
    }

    /// States in which a job may be cancelled.
    pub trait Cancellable: State {}

    pub struct Queued;
    pub struct Running;
    pub struct Done;

    impl sealed::Sealed for Queued {}
    impl sealed::Sealed for Running {}
    impl sealed::Sealed for Done {}
    impl State for Queued {
        const NAME: &'static str = "queued";
    }
    impl State for Running {
        const NAME: &'static str = "running";
    }
    impl State for Done {
        const NAME: &'static str = "done";
    }
    impl Cancellable for Queued {}
    impl Cancellable for Running {}

    pub struct Job<S: State> {
        id: u32,
        _s: PhantomData<S>,
    }

    impl<S: State> Job<S> {
        // Private: only this module can change the state.
        fn to<T: State>(self) -> Job<T> {
            Job {
                id: self.id,
                _s: PhantomData,
            }
        }
        /// The state's name, read from the type parameter.
        pub fn state(&self) -> &'static str {
            S::NAME
        }
    }

    impl Job<Queued> {
        pub fn new(id: u32) -> Self {
            Job {
                id,
                _s: PhantomData,
            }
        }
        pub fn start(self) -> Job<Running> {
            self.to()
        }
    }

    impl Job<Running> {
        pub fn finish(self) -> Job<Done> {
            self.to()
        }
    }

    impl<S: Cancellable> Job<S> {
        pub fn cancel(self) -> Job<Done> {
            self.to()
        }
    }

    // Hand-written so that the markers do not need to implement Debug.
    impl<S: State> fmt::Debug for Job<S> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "Job#{}<{}>", self.id, S::NAME)
        }
    }
}
```

▶ This is module `job` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-03-typestate --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

The sealed supertrait closes the set of states; `Cancellable` selects a subset; the hand-written `Debug` avoids the `S: Debug` bound a derive would add. The `to` helper is private to the module, so callers cannot jump states.

</details>

### 3. A builder with two required fields in any order [Level 3]

Write `ServerBuilder<H, P>` where `host` (a `String`) and `port` (a `u16`) are required and `workers` (default 4) is optional. The caller may set host and port in either order, each at most once, and `build()` must only exist when both are set. `build()` returns a `Server` without any `Option` or `unwrap`.

<details>
<summary>Hint</summary>

Use `struct Missing;` and `struct Set<T>(T);`. Put `host` on `impl<P> ServerBuilder<Missing, P>` and `port` on `impl<H> ServerBuilder<H, Missing>`; each setter changes only its own parameter and carries the other one through unchanged. `build` goes on `impl ServerBuilder<Set<String>, Set<u16>>`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod server {
    /// A required field that has not been set yet.
    pub struct Missing;
    /// A required field that has been set.
    pub struct Set<T>(pub T);

    pub struct ServerBuilder<H, P> {
        host: H,
        port: P,
        workers: usize,
    }

    #[derive(Debug, PartialEq)]
    pub struct Server {
        pub host: String,
        pub port: u16,
        pub workers: usize,
    }

    impl ServerBuilder<Missing, Missing> {
        /// No host, no port, 4 workers.
        pub fn new() -> Self {
            ServerBuilder {
                host: Missing,
                port: Missing,
                workers: 4,
            }
        }
    }

    impl Default for ServerBuilder<Missing, Missing> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<P> ServerBuilder<Missing, P> {
        pub fn host(self, h: &str) -> ServerBuilder<Set<String>, P> {
            ServerBuilder {
                host: Set(h.to_string()),
                port: self.port,
                workers: self.workers,
            }
        }
    }

    impl<H> ServerBuilder<H, Missing> {
        pub fn port(self, p: u16) -> ServerBuilder<H, Set<u16>> {
            ServerBuilder {
                host: self.host,
                port: Set(p),
                workers: self.workers,
            }
        }
    }

    impl<H, P> ServerBuilder<H, P> {
        pub fn workers(mut self, n: usize) -> Self {
            self.workers = n;
            self
        }
    }

    impl ServerBuilder<Set<String>, Set<u16>> {
        pub fn build(self) -> Server {
            Server {
                host: self.host.0,
                port: self.port.0,
                workers: self.workers,
            }
        }
    }
}
```

▶ This is module `server` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-03-typestate --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

One type parameter per required field gives order independence for free: the setters are generic over the *other* parameter. With n required fields this scales linearly in impl blocks rather than exponentially in states, which is what derive crates like `typed-builder` generate for you.

</details>

### 4. Typed core, enum shell, rollback on drop [Level 4]

Build an upload with states `Pending` and `Sending`. The typed API: `Upload::new(name, &log)` gives `Upload<Pending>`; `start` goes to `Sending`; `chunk(&mut self, bytes: usize)` is only on `Sending` and adds to a byte count; `commit(self)` consumes the upload and returns the total (the committed state needs no type of its own, because nothing can be done with a committed upload). If an upload is dropped before commit, it must record `"aborted <name> after <n> bytes"` in a shared event log (`Rc<RefCell<Vec<String>>>`), and a commit records `"committed <name> <n>"`. Then write an enum `AnyUpload` and a function `run(name: &str, cmds: &[&str], log: &Log) -> Result<usize, String>` that drives one upload from text commands (`"start"`, `"chunk N"`, `"commit"`) and rejects a command that is invalid in the current state with an error (the upload then gets dropped and aborts).

<details>
<summary>Hint</summary>

Avoid E0509 by putting `Drop` on an inner `Inner { name, bytes, done, log }` and none on `Upload<S>`, so transitions can move `inner`. `commit` sets `done = true` before the inner value drops. In `run`, keep an `AnyUpload` in a loop variable and replace it on each command with `match (state, cmd)`; for `"commit"` return early with the total.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod upload {
    use std::cell::RefCell;
    use std::marker::PhantomData;
    use std::rc::Rc;

    /// The shared event log.
    pub type Log = Rc<RefCell<Vec<String>>>;

    // Drop lives here, not on Upload<S>, so transitions can move `inner` (no E0509).
    struct Inner {
        name: String,
        bytes: usize,
        done: bool,
        log: Log,
    }

    impl Drop for Inner {
        fn drop(&mut self) {
            if !self.done {
                let msg = format!("aborted {} after {} bytes", self.name, self.bytes);
                self.log.borrow_mut().push(msg);
            }
        }
    }

    pub struct Pending;
    pub struct Sending;

    #[must_use = "an upload that is not committed is aborted on drop"]
    pub struct Upload<S> {
        inner: Inner,
        _s: PhantomData<S>,
    }

    impl Upload<Pending> {
        pub fn new(name: &str, log: &Log) -> Self {
            let inner = Inner {
                name: name.into(),
                bytes: 0,
                done: false,
                log: Rc::clone(log),
            };
            Upload {
                inner,
                _s: PhantomData,
            }
        }
        pub fn start(self) -> Upload<Sending> {
            Upload {
                inner: self.inner,
                _s: PhantomData,
            }
        }
    }

    impl Upload<Sending> {
        pub fn chunk(&mut self, bytes: usize) {
            self.inner.bytes += bytes;
        }
        /// Records `"committed <name> <n>"` and returns the total byte count.
        pub fn commit(mut self) -> usize {
            self.inner.done = true;
            let n = self.inner.bytes;
            let msg = format!("committed {} {n}", self.inner.name);
            self.inner.log.borrow_mut().push(msg);
            n
        }
    }

    /// The runtime boundary: one upload whose state is known only at runtime.
    pub enum AnyUpload {
        Pending(Upload<Pending>),
        Sending(Upload<Sending>),
    }

    /// Drives one upload from text commands: `"start"`, `"chunk N"`, `"commit"`.
    pub fn run(name: &str, cmds: &[&str], log: &Log) -> Result<usize, String> {
        let mut state = AnyUpload::Pending(Upload::new(name, log));
        for cmd in cmds {
            let mut words = cmd.split_whitespace();
            let (verb, arg, extra) = (words.next(), words.next(), words.next());
            state = match (state, verb, arg, extra) {
                (AnyUpload::Pending(u), Some("start"), None, None) => AnyUpload::Sending(u.start()),
                (AnyUpload::Sending(mut u), Some("chunk"), Some(n), None) => {
                    let n: usize = n.parse().map_err(|_| format!("bad size {n}"))?;
                    u.chunk(n);
                    AnyUpload::Sending(u)
                }
                (AnyUpload::Sending(u), Some("commit"), None, None) => return Ok(u.commit()),
                // Returning drops the upload, which records "aborted ...".
                _ => return Err(format!("invalid command {cmd:?}")),
            };
        }
        Err("input ended before commit".into())
    }
}
```

▶ This is module `upload` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-03-typestate --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

The typed core makes `chunk` before `start` impossible for code that knows its state. The enum shell is the only place that can see an invalid command, and it turns that into an `Err`. Dropping the state on any early return runs `Inner::drop`, so every path ends in either "committed" or "aborted": typestate for ordering, `Drop` for the final step it cannot enforce.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **Core move:** one type per state; transitions take `self` and return the next state's type. Wrong-state calls are E0599, reuse of an old state is E0382.
- **Never Copy:** a `Copy` state type can be "consumed" repeatedly. Be deliberate about `Clone` too.
- **Spelling:** separate structs when states hold different data; `Conn<S>` with zero-sized markers and `PhantomData<S>` when they share data; `state: S` fields for both.
- **impl shapes:** `impl Conn<Open>` for one state, `impl<S> Conn<S>` for all, `impl<S: CanSend>` for a subset. Keep the generic `into_state` helper private.
- **Derives:** `#[derive(Clone, Debug, ...)]` adds `S: Trait` bounds; implement by hand or derive on the markers.
- **Sealing:** `pub trait State: sealed::Sealed` with associated consts closes the set and adds per-state metadata.
- **Builders:** one type parameter per required field; `build()` only on the fully-set type. Fails at compile time, but conditional configuration gets awkward.
- **Runtime state:** wrap typed states in an enum at the boundary; you cannot mix states in a `Vec` or branch a variable's type.
- **Finishing:** types are affine, so drop is always allowed. Use `#[must_use]` plus `Drop` on an inner resource (never on the typestate wrapper: E0366 / E0509).
- **Choose an enum** when the next state depends on data, states must be stored or collected, or the graph is large.

| Situation | Reach for | Why |
|---|---|---|
| Fixed protocol order (handshake, headers then body) | Typestate with consuming transitions | Misordering becomes a compile error; no runtime guards |
| States share data, differ in allowed ops | `Conn<S>` + zero-sized markers + `PhantomData` | Zero size cost, one struct, per-state impls |
| States carry different data | Separate structs, or a `state: S` field | No `Option` fields that are "always Some in state X" |
| Operation allowed in several states | Marker trait + `impl<S: Trait>` | One method body, error names the missing bound |
| Closed set of states with metadata | Sealed trait with associated consts | No outside states; `S::NAME` without a runtime tag |
| Required builder fields | Typestate builder, or `typed-builder` / `bon` | Missing field is E0599 at the call site |
| State decided at runtime, mixed collections | Enum wrapping typed states | A variable or `Vec` can only hold one type |
| Final step must happen | `#[must_use]` + `Drop` on an inner handle | Typestate cannot force a last transition |
| Simple on/off flags | `const B: bool` parameter | Fewer types; but no data, only int/bool/char on stable |
| Many states driven by events | Enum state machine (State deep dive) | Runtime flexibility beats static checks here |

**Quiz:** Last one. What does this print?

```rust
use std::marker::PhantomData;

struct Locked;
struct Unlocked;

struct Vault<S> { opens: u32, _s: PhantomData<S> }

impl<S> Vault<S> {
    fn to<T>(self) -> Vault<T> { Vault { opens: self.opens, _s: PhantomData } }
}
impl Vault<Locked> {
    fn unlock(self) -> Vault<Unlocked> {
        let mut v: Vault<Unlocked> = self.to();
        v.opens += 1;
        v
    }
}
impl Vault<Unlocked> {
    fn lock(self) -> Vault<Locked> { self.to() }
}

fn main() {
    let v = Vault::<Locked> { opens: 0, _s: PhantomData };
    let v = v.unlock().lock().unlock().lock();
    println!("{} {}", v.opens, std::mem::size_of_val(&v));
}
```

- **A.** `2 4`
- **B.** `2 8`
- **C.** `0 4`
- **D.** E0382: `v` is used after being moved by `unlock`

<details>
<summary>Answer</summary>

**A.** `2 4`

Right. Each `unlock` increments `opens`, and the data travels through every transition, so it ends at 2. The vault is exactly one `u32`: the marker and `PhantomData` add nothing. Shadowing with `let v = ...` binds the final value to a fresh `v`, so nothing is used after a move.

▶ Run: `cargo run -p patterns-03-typestate --example quiz_s10_vault`

</details>

---

Further reading: [Rust Design Patterns book](https://rust-unofficial.github.io/patterns/) · [API Guidelines: future proofing (sealed traits)](https://rust-lang.github.io/api-guidelines/future-proofing.html) · [std::marker::PhantomData](https://doc.rust-lang.org/std/marker/struct.PhantomData.html) · [Reference: the must\_use attribute](https://doc.rust-lang.org/reference/attributes/diagnostics.html#the-must_use-attribute) · [Rustonomicon: PhantomData](https://doc.rust-lang.org/nomicon/phantom-data.html) · [typed-builder](https://docs.rs/typed-builder) · [bon](https://docs.rs/bon) · [embedded-hal](https://docs.rs/embedded-hal)

[Back to the Rust Design Patterns overview](../README.md)

[Next: RAII and guards](../04-raii/README.md)
