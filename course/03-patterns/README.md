*Tutorial · 13 lessons*

# Rust Design Patterns

The third part of the series, after [Rust Basics](../01-basics/README.md) and [Advanced Rust](../02-advanced/README.md). You already know traits, closures, smart pointers and the borrow checker; this part is about putting them together into designs that hold up. Each lesson here gives you one idea, a code sample, a predict-what-happens quiz and an exercise. Each also links to a deep dive with 10 to 16 quizzes, four or five graded exercises and a cheat sheet.

Every snippet was compiled with rustc 1.97 on the 2024 edition, using only the standard library. Paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024) to experiment.

## How to use this page

Every code block on this page is real code in the [`00-overview`](00-overview/) crate (package `patterns-00-overview`), checked by the course checker:

- Programs that run are in `00-overview/examples/`, named by lesson (`l01_...` to `l13_...`). Run one with the command under its block, for example `cargo run -p patterns-00-overview --example l01_1_newtype_meters_feet`.
- Quiz programs that must fail to compile are in `00-overview/snippets/`, each with the error code it must produce. Compile one yourself with `rustc --edition 2024 <file>` to see the full message. Quizzes whose program runs are examples (`l04_2_quiz_...`, `l08_2_quiz_...`). Each quiz links its program inside the answer, so the link does not give the answer away.
- The exercise solutions on this page are runnable examples too (`l01_3_solution_...`). The deep dives have graded exercises with tests.
- `cargo xtask check course/03-patterns/00-overview` runs every example and checks every snippet against its expected output or error.

**Sections:** [1 · Newtype](#l1) · [2 · Builder](#l2) · [3 · Typestate](#l3) · [4 · RAII and guards](#l4) · [5 · Strategy](#l5) · [6 · State machines](#l6) · [7 · Command and undo](#l7) · [8 · Observer](#l8) · [9 · Visitor](#l9) · [10 · Extension and sealed traits](#l10) · [11 · Error handling](#l11) · [12 · Arenas](#l12) · [13 · Actors](#l13)

## Part 1: types that carry meaning

<a id="l1"></a>

## Newtype

[Deep dive: Newtype →](01-newtype/README.md)

A newtype is a tuple struct with one field: `struct Meters(f64)`. It has the same layout as the field, so it costs nothing at run time, but the compiler treats it as a distinct type. You choose which traits it gets, so a `Meters` adds only to a `Meters`, and conversions happen only where you wrote a `From` impl.

The same trick lets you implement a foreign trait for a foreign type (wrap it, then implement the trait on the wrapper), and lets a constructor check an invariant once so every function taking the newtype can rely on it.

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Meters(f64);
#[derive(Debug, Clone, Copy)]
struct Feet(f64);

impl From<Feet> for Meters {
    fn from(f: Feet) -> Self { Meters(f.0 * 0.3048) }
}

impl Add for Meters {
    type Output = Meters;
    fn add(self, rhs: Meters) -> Meters { Meters(self.0 + rhs.0) }
}

fn main() {
    let runway = Meters(100.0);
    let taxiway: Meters = Feet(1000.0).into();
    println!("{:?}", runway + taxiway); // Meters(404.8)
}
```

▶ Run: `cargo run -p patterns-00-overview --example l01_1_newtype_meters_feet`

**Quiz:** Both types wrap an `f64`. What happens?

```rust
struct Meters(f64);
struct Feet(f64);
fn total(a: Meters, b: Meters) -> f64 { a.0 + b.0 }

fn main() {
    println!("{}", total(Meters(1.0), Feet(2.0)));
}
```

- **A.** It prints 3
- **B.** Compile error E0308: mismatched types, expected `Meters`, found `Feet`
- **C.** Compile error E0277: `Feet` cannot be converted into `Meters`

<details>
<summary>Answer</summary>

**B.** Compile error E0308: mismatched types, expected `Meters`, found `Feet`

Right. Two newtypes over the same field type are unrelated types, and Rust never converts between them implicitly. That is the whole point: a unit mix-up becomes a type error.

▶ Must fail with E0308: [00-overview/snippets/l01_2_quiz_newtypes_do_not_mix.rs](00-overview/snippets/l01_2_quiz_newtypes_do_not_mix.rs)

</details>

### Exercise

Write `NonEmpty(Vec<i32>)` whose only constructor, `NonEmpty::new(v)`, returns `Option<NonEmpty>` and refuses an empty vector. Give it `first(&self) -> i32` and `max(&self) -> i32` returning plain values, since the invariant guarantees an element.

<details>
<summary>Show solution</summary>

```rust
struct NonEmpty(Vec<i32>);

impl NonEmpty {
    fn new(v: Vec<i32>) -> Option<NonEmpty> {
        if v.is_empty() { None } else { Some(NonEmpty(v)) }
    }
    fn first(&self) -> i32 { self.0[0] }
    fn max(&self) -> i32 { *self.0.iter().max().expect("never empty") }
}

fn main() {
    assert!(NonEmpty::new(vec![]).is_none());
    let n = NonEmpty::new(vec![4, 9, 2]).unwrap();
    assert_eq!((n.first(), n.max()), (4, 9));
    println!("ok");
}
```

▶ Run: `cargo run -p patterns-00-overview --example l01_3_solution_non_empty`

In a real crate the field stays private to the module, so `new` is the only way in and the check happens once, at the boundary.

</details>

<a id="l2"></a>

## Builder

[Deep dive: Builder →](02-builder/README.md)

Rust has no named or default arguments, so a type with one required field and several optional ones needs another way in. A builder holds the partial configuration, has one method per option and finishes with `build()`. By-value `self` methods (below) make one-expression chains easy; `&mut self` methods, as in `std::process::Command`, make it easy to set options conditionally in a loop.

```rust
#[derive(Debug)]
struct Request { url: String, method: String, timeout_secs: u64 }
struct RequestBuilder { url: String, method: Option<String>, timeout_secs: Option<u64> }

impl Request {
    fn builder(url: impl Into<String>) -> RequestBuilder {
        RequestBuilder { url: url.into(), method: None, timeout_secs: None }
    }
}

impl RequestBuilder {
    fn method(mut self, m: &str) -> Self { self.method = Some(m.into()); self }
    fn timeout(mut self, secs: u64) -> Self { self.timeout_secs = Some(secs); self }
    fn build(self) -> Request {
        Request {
            url: self.url,
            method: self.method.unwrap_or_else(|| "GET".into()),
            timeout_secs: self.timeout_secs.unwrap_or(30),
        }
    }
}

fn main() {
    let a = Request::builder("https://example.com").build();
    let b = Request::builder("https://example.com/api").method("POST").timeout(5).build();
    println!("{} {} {}s", a.method, a.url, a.timeout_secs); // GET https://example.com 30s
    println!("{} {} {}s", b.method, b.url, b.timeout_secs); // POST https://example.com/api 5s
}
```

▶ Run: `cargo run -p patterns-00-overview --example l02_1_builder_request`

**Quiz:** `Command`'s builder methods take and return `&mut Command`. What happens here?

```rust
use std::process::Command;

fn main() {
    let cmd = Command::new("echo").arg("hi");
    println!("{}", cmd.get_args().count());
}
```

- **A.** It prints 1
- **B.** Compile error E0382: use of moved value
- **C.** Compile error E0716: temporary value dropped while borrowed

<details>
<summary>Answer</summary>

**C.** Compile error E0716: temporary value dropped while borrowed

Right. `Command::new` creates a temporary, `arg` returns a reference into it, and the temporary is freed at the end of the `let`. Bind the `Command` first: `let mut cmd = Command::new("echo"); cmd.arg("hi");`. By-value builders do not have this problem.

▶ Must fail with E0716: [00-overview/snippets/l02_2_quiz_command_temporary.rs](00-overview/snippets/l02_2_quiz_command_temporary.rs)

</details>

### Exercise

Write a by-value `PizzaBuilder` with a required `size` (set by a method, not the constructor) and optional toppings. `build()` returns `Result<Pizza, String>` and fails with `"size is required"` when no size was set.

<details>
<summary>Show solution</summary>

```rust
#[derive(Debug, PartialEq)]
struct Pizza { size: u32, toppings: Vec<String> }
#[derive(Default)]
struct PizzaBuilder { size: Option<u32>, toppings: Vec<String> }

impl PizzaBuilder {
    fn size(mut self, inches: u32) -> Self { self.size = Some(inches); self }
    fn topping(mut self, t: &str) -> Self { self.toppings.push(t.into()); self }
    fn build(self) -> Result<Pizza, String> {
        let size = self.size.ok_or("size is required")?;
        Ok(Pizza { size, toppings: self.toppings })
    }
}

fn main() {
    let p = PizzaBuilder::default().size(12).topping("basil").build().unwrap();
    assert_eq!(p, Pizza { size: 12, toppings: vec!["basil".into()] });
    let err = PizzaBuilder::default().topping("ham").build().unwrap_err();
    assert_eq!(err, "size is required");
    println!("ok");
}
```

▶ Run: `cargo run -p patterns-00-overview --example l02_3_solution_pizza_builder`

`?` converts the `&str` error into `String` through `From`. Lesson 3 shows how to move this runtime check to compile time.

</details>

<a id="l3"></a>

## Typestate

[Deep dive: Typestate →](03-typestate/README.md)

Typestate encodes an object's state in its type, usually with a generic parameter and zero-sized marker types. Methods exist only on the states where they make sense, and transitions consume `self` and return the value in its new state, so the old state cannot be used after the move. Calling a method in the wrong state is a compile error, not a runtime check.

```rust
use std::marker::PhantomData;

struct Draft;
struct Published;
struct Post<S> { body: String, _state: PhantomData<S> }

impl Post<Draft> {
    fn new() -> Self { Post { body: String::new(), _state: PhantomData } }
    fn write(mut self, text: &str) -> Self { self.body.push_str(text); self }
    fn publish(self) -> Post<Published> { Post { body: self.body, _state: PhantomData } }
}

impl Post<Published> { fn body(&self) -> &str { &self.body } }

fn main() {
    let post = Post::new().write("Hello, ").write("typestate").publish();
    println!("{}", post.body()); // Hello, typestate
    println!("{}", std::mem::size_of::<Post<Draft>>() == std::mem::size_of::<String>()); // true
}
```

▶ Run: `cargo run -p patterns-00-overview --example l03_1_typestate_post`

**Quiz:** What happens if you read the body of a draft?

```rust
use std::marker::PhantomData;

struct Draft;
struct Published;
struct Post<S>(String, PhantomData<S>);
impl Post<Published> { fn body(&self) -> &str { &self.0 } }

fn main() {
    let draft: Post<Draft> = Post(String::new(), PhantomData);
    println!("{}", draft.body());
}
```

- **A.** It prints an empty line
- **B.** Compile error E0599: no method named `body` found for struct `Post<Draft>`
- **C.** It panics at run time

<details>
<summary>Answer</summary>

**B.** Compile error E0599: no method named `body` found for struct `Post<Draft>`

Right. `body` is defined only in `impl Post<Published>`, so it does not exist on `Post<Draft>`, and rustc points out that it was found for `Post<Published>`. The invalid call never reaches run time.

▶ Must fail with E0599: [00-overview/snippets/l03_2_quiz_draft_has_no_body.rs](00-overview/snippets/l03_2_quiz_draft_has_no_body.rs)

</details>

### Exercise

Model a connection with states `Disconnected` and `Connected`. `Conn::new()` starts disconnected, `connect(self)` moves to connected, `send(&mut self, msg) -> usize` exists only when connected and returns the total bytes sent so far, and `close(self)` returns to disconnected, keeping the byte count.

<details>
<summary>Show solution</summary>

```rust
use std::marker::PhantomData;

struct Disconnected;
struct Connected;
struct Conn<S> { sent: usize, _s: PhantomData<S> }

impl Conn<Disconnected> {
    fn new() -> Self { Conn { sent: 0, _s: PhantomData } }
    fn connect(self) -> Conn<Connected> { Conn { sent: self.sent, _s: PhantomData } }
}

impl Conn<Connected> {
    fn send(&mut self, msg: &str) -> usize { self.sent += msg.len(); self.sent }
    fn close(self) -> Conn<Disconnected> { Conn { sent: self.sent, _s: PhantomData } }
}

fn main() {
    let mut c = Conn::new().connect();
    assert_eq!(c.send("ping"), 4);
    assert_eq!(c.send("hello"), 9);
    let mut c = c.close().connect();
    assert_eq!(c.send("!"), 10);
    println!("ok");
}
```

▶ Run: `cargo run -p patterns-00-overview --example l03_3_solution_connection`

`close` consumes the connected value, so calling `c.send` after `c.close()` would be a use-after-move error.

</details>

<a id="l4"></a>

## RAII and guards

[Deep dive: RAII and guards →](04-raii/README.md)

A value's `Drop` impl runs when it goes out of scope, on every path: normal return, early `?` or unwinding panic. Tie a resource to a value and cleanup becomes automatic. A guard is the case where the value stands for temporary access: `MutexGuard` unlocks on drop, `RefMut` releases the borrow flag, and your own guards can restore a setting or close a span. Locals drop in reverse order of declaration, inner scopes first, and that order is guaranteed.

```rust
struct Noisy(&'static str);

impl Drop for Noisy { fn drop(&mut self) { println!("drop {}", self.0); } }

fn main() {
    let _a = Noisy("a");
    let _b = Noisy("b");
    {
        let _c = Noisy("c");
        println!("inner scope ends");
    }
    println!("main ends");
}
```

▶ Run: `cargo run -p patterns-00-overview --example l04_1_raii_drop_order`

```text
inner scope ends
drop c
main ends
drop b
drop a
```

**Quiz:** What does this print? Note the two different `let` patterns.

```rust
struct Noisy(&'static str);

impl Drop for Noisy { fn drop(&mut self) { println!("drop {}", self.0); } }

fn main() {
    let _ = Noisy("a");
    let _b = Noisy("b");
    println!("end");
}
```

- **A.** `end`, `drop b`, `drop a`
- **B.** `drop a`, `end`, `drop b`
- **C.** `end`, `drop a`, `drop b`

<details>
<summary>Answer</summary>

**B.** `drop a`, `end`, `drop b`

Right. `_` is not a binding, so the temporary is dropped at the end of its statement, while `_b` lives to the end of `main`. That is why `let _ = mutex.lock();` unlocks immediately, a classic guard bug.

▶ Run: `cargo run -p patterns-00-overview --example l04_2_quiz_let_underscore_drops_now`

</details>

### Exercise

Write a guard `Active<'a>` over a `&'a Cell<u32>` that increments the counter in `Active::enter(&cell)` and decrements it on drop. Show the count going 1, 2, 1, 0 with a nested scope and an explicit `drop`.

<details>
<summary>Show solution</summary>

```rust
use std::cell::Cell;

struct Active<'a>(&'a Cell<u32>);

impl<'a> Active<'a> {
    fn enter(count: &'a Cell<u32>) -> Self { count.set(count.get() + 1); Active(count) }
}

impl Drop for Active<'_> {
    fn drop(&mut self) { self.0.set(self.0.get() - 1); }
}

fn main() {
    let count = Cell::new(0);
    let outer = Active::enter(&count);
    assert_eq!(count.get(), 1);
    {
        let _inner = Active::enter(&count);
        assert_eq!(count.get(), 2);
    }
    assert_eq!(count.get(), 1);
    drop(outer);
    assert_eq!(count.get(), 0);
    println!("ok");
}
```

▶ Run: `cargo run -p patterns-00-overview --example l04_3_solution_active_guard`

The guard borrows the counter, so the borrow checker also guarantees the counter outlives every guard.

</details>

## Part 2: classic patterns, the Rust way

<a id="l5"></a>

## Strategy: traits, closures and enums

[Deep dive: Strategy →](05-strategy/README.md)

The textbook Strategy is an interface plus one class per algorithm, injected into a context object. In Rust that interface is often just a closure type such as `impl Fn(u32) -> u32`, a trait when the strategy has several methods or its own state, or an enum when the set is closed and you want strategies as plain data you can compare, print and store. Generics give static dispatch and inlining, `Box<dyn Fn>` picks at run time and stores mixed strategies together, and an enum needs no allocation but is closed to new variants.

```rust
#[derive(Clone, Copy)]
enum Discount { None, Percent(u32), Fixed(u32) }

impl Discount {
    fn apply(self, cents: u32) -> u32 {
        match self {
            Discount::None => cents,
            Discount::Percent(p) => cents - cents * p / 100,
            Discount::Fixed(f) => cents.saturating_sub(f),
        }
    }
}

// Static dispatch: one copy of this function per strategy type.
fn total(prices: &[u32], rule: impl Fn(u32) -> u32) -> u32 {
    prices.iter().map(|&p| rule(p)).sum()
}

fn main() {
    let prices = [1000, 250];
    println!("{}", total(&prices, |p| Discount::Percent(10).apply(p))); // 1125
    println!("{}", total(&prices, |p| Discount::Fixed(300).apply(p))); // 700

    // Dynamic dispatch: strategies chosen at run time and stored together.
    let tax = 8;
    let rules: Vec<Box<dyn Fn(u32) -> u32>> =
        vec![Box::new(|p| Discount::None.apply(p)), Box::new(move |p| p + p * tax / 100)];
    for r in &rules {
        println!("{}", total(&prices, r)); // 1250, then 1350
    }
}
```

▶ Run: `cargo run -p patterns-00-overview --example l05_1_strategy_discount`

**Quiz:** What happens when you put two capturing closures in one `Vec` without boxing?

```rust
fn main() {
    let k = 3;
    let rules = vec![move |x: u32| x + k, move |x: u32| x * k];
    println!("{}", rules.len());
}
```

- **A.** It prints 2
- **B.** Compile error E0308: expected closure, found a different closure
- **C.** Compile error E0277: the size is not known at compile time

<details>
<summary>Answer</summary>

**B.** Compile error E0308: expected closure, found a different closure

Right. Every closure has its own anonymous type, even when two look identical, and a `Vec` holds one type. Box them as `Box<dyn Fn(u32) -> u32>`. Closures that capture nothing would coerce to the function pointer type `fn(u32) -> u32` and compile, which is why this one captures `k`.

▶ Must fail with E0308: [00-overview/snippets/l05_2_quiz_closures_in_one_vec.rs](00-overview/snippets/l05_2_quiz_closures_in_one_vec.rs)

</details>

### Exercise

Write an enum `SortBy { Alpha, Length, Key(fn(&str) -> usize) }` with a method `sort(self, v: &mut [String])`. The last variant carries a strategy as a function pointer. Ties must keep their input order.

<details>
<summary>Show solution</summary>

```rust
#[derive(Clone, Copy)]
enum SortBy { Alpha, Length, Key(fn(&str) -> usize) }

impl SortBy {
    fn sort(self, v: &mut [String]) {
        match self {
            SortBy::Alpha => v.sort(),
            SortBy::Length => v.sort_by_key(|s| s.len()),
            SortBy::Key(f) => v.sort_by_key(|s| f(s)),
        }
    }
}

fn main() {
    let words = || -> Vec<String> { ["pear", "fig", "banana", "kiwi"].map(String::from).to_vec() };
    let mut v = words();
    SortBy::Alpha.sort(&mut v);
    assert_eq!(v, ["banana", "fig", "kiwi", "pear"]);
    let mut v = words();
    SortBy::Length.sort(&mut v);
    assert_eq!(v, ["fig", "pear", "kiwi", "banana"]);
    let mut v = words();
    SortBy::Key(|s| s.matches('a').count()).sort(&mut v);
    assert_eq!(v, ["fig", "kiwi", "pear", "banana"]);
    println!("ok");
}
```

▶ Run: `cargo run -p patterns-00-overview --example l05_3_solution_sort_by`

`sort` and `sort_by_key` are stable, which is why `"pear"` stays ahead of `"kiwi"` on equal lengths. The closure in `Key` captures nothing, so it coerces to a `fn` pointer and the enum stays `Copy`.

</details>

<a id="l6"></a>

## State machines

[Deep dive: State machines →](06-state/README.md)

The OO State pattern gives each state its own class behind a shared interface, and the context swaps the current state object on each transition. Rust can do that with `Box<dyn State>`, but the usual replacement is an enum: each variant carries only the data valid in that state, and one `match` on `(state, event)` is the whole transition table. Add a state and every exhaustive `match` stops compiling until you handle it.

```rust
#[derive(Debug)]
enum Door { Open, Closed, Locked { code: u32 } }
enum Event { Push, Pull, Lock(u32), Unlock(u32) }

impl Door {
    fn next(self, e: Event) -> Door {
        match (self, e) {
            (Door::Closed, Event::Pull) => Door::Open,
            (Door::Open, Event::Push) => Door::Closed,
            (Door::Closed, Event::Lock(code)) => Door::Locked { code },
            (Door::Locked { code }, Event::Unlock(c)) if c == code => Door::Closed,
            (state, _) => state, // everything else is ignored
        }
    }
}

fn main() {
    let mut d = Door::Open;
    for e in [Event::Push, Event::Lock(42), Event::Unlock(7), Event::Unlock(42), Event::Pull] {
        d = d.next(e);
        println!("{d:?}"); // Closed, Locked { code: 42 }, Locked { code: 42 }, Closed, Open
    }
}
```

▶ Run: `cargo run -p patterns-00-overview --example l06_1_state_door`

**Quiz:** A helper was written before `Locked` existed. What happens now?

```rust
enum Door { Open, Closed, Locked { code: u32 } }

fn label(d: &Door) -> &'static str {
    match d {
        Door::Open => "open",
        Door::Closed => "closed",
    }
}

fn main() {
    println!("{}", label(&Door::Locked { code: 1 }));
}
```

- **A.** It panics because no arm matches
- **B.** It prints an empty string
- **C.** Compile error E0004: non-exhaustive patterns, `&Door::Locked { .. }` not covered

<details>
<summary>Answer</summary>

**C.** Compile error E0004: non-exhaustive patterns, `&Door::Locked { .. }` not covered

Right. Exhaustiveness checking turns "I added a state and forgot a case" into a compile error. That is why a catch-all `_` arm deserves suspicion in a state machine: it silences exactly this check.

▶ Must fail with E0004: [00-overview/snippets/l06_2_quiz_non_exhaustive_match.rs](00-overview/snippets/l06_2_quiz_non_exhaustive_match.rs)

</details>

### Exercise

Build a coin turnstile with states `Locked` and `Unlocked` and events `Coin` and `Push`. A coin always unlocks (and is counted), a push through an unlocked turnstile locks it and counts a passage, a push on a locked one does nothing. Write `run(events) -> (Turnstile, u32, u32)` returning the final state, passages and coins, with no `_` arm.

<details>
<summary>Show solution</summary>

```rust
#[derive(Debug, PartialEq, Clone, Copy)]
enum Turnstile { Locked, Unlocked }
#[derive(Clone, Copy)]
enum Event { Coin, Push }

fn run(events: &[Event]) -> (Turnstile, u32, u32) {
    let (mut state, mut passed, mut coins) = (Turnstile::Locked, 0, 0);
    for &e in events {
        state = match (state, e) {
            (Turnstile::Locked | Turnstile::Unlocked, Event::Coin) => { coins += 1; Turnstile::Unlocked }
            (Turnstile::Unlocked, Event::Push) => { passed += 1; Turnstile::Locked }
            (Turnstile::Locked, Event::Push) => Turnstile::Locked,
        };
    }
    (state, passed, coins)
}

fn main() {
    use Event::*;
    assert_eq!(run(&[Push, Coin, Push]), (Turnstile::Locked, 1, 1));
    assert_eq!(run(&[Coin, Coin, Push, Push]), (Turnstile::Locked, 1, 2));
    assert_eq!(run(&[Coin]), (Turnstile::Unlocked, 0, 1));
    println!("ok");
}
```

▶ Run: `cargo run -p patterns-00-overview --example l06_3_solution_turnstile`

Every (state, event) pair is listed, so adding a third state or event would make the compiler point at this `match`.

</details>

<a id="l7"></a>

## Command and undo

[Deep dive: Command and undo →](07-command/README.md)

The GoF Command wraps a request in an object with `execute()` and `undo()`, each object holding a reference to its receiver. In Rust, many objects holding `&mut` to one receiver fight the borrow checker, so commands are usually plain data (an enum) that a single owner applies to the receiver. A neat trick: make `apply` return the inverse command, so undo is a stack of commands of the same type (and redo is a second stack fed by undo).

```rust
#[derive(Debug)]
enum Edit { Insert { at: usize, text: String }, Delete { at: usize, len: usize } }

// Applies an edit and returns the edit that reverses it.
fn apply(doc: &mut String, e: Edit) -> Edit {
    match e {
        Edit::Insert { at, text } => {
            doc.insert_str(at, &text);
            Edit::Delete { at, len: text.len() }
        }
        Edit::Delete { at, len } => {
            let removed: String = doc.drain(at..at + len).collect();
            Edit::Insert { at, text: removed }
        }
    }
}

fn main() {
    let mut doc = String::new();
    let mut undo: Vec<Edit> = Vec::new();
    undo.push(apply(&mut doc, Edit::Insert { at: 0, text: "hello world".into() }));
    undo.push(apply(&mut doc, Edit::Delete { at: 5, len: 6 }));
    println!("{doc}"); // hello
    while let Some(inverse) = undo.pop() {
        apply(&mut doc, inverse);
        println!("{doc:?}"); // "hello world", then ""
    }
}
```

▶ Run: `cargo run -p patterns-00-overview --example l07_1_command_edit_undo`

**Quiz:** Commands as boxed closures instead. What happens?

```rust
fn main() {
    let mut count = 0;
    let mut queue: Vec<Box<dyn FnMut() + '_>> = Vec::new();
    queue.push(Box::new(|| count += 1));
    queue.push(Box::new(|| count += 10));
    for c in queue.iter_mut() {
        c();
    }
}
```

- **A.** It compiles and `count` ends at 11
- **B.** Compile error E0499: cannot borrow `count` as mutable more than once at a time
- **C.** Compile error E0373: closure may outlive the current function

<details>
<summary>Answer</summary>

**B.** Compile error E0499: cannot borrow `count` as mutable more than once at a time

Right. Each closure holds a unique borrow of `count` for as long as it sits in the queue, and two unique borrows cannot coexist. Pass the receiver in as an argument (`Box<dyn Fn(&mut i32)>`) or use enum commands, which hold no borrows at all.

▶ Must fail with E0499: [00-overview/snippets/l07_2_quiz_closure_queue.rs](00-overview/snippets/l07_2_quiz_closure_queue.rs)

</details>

### Exercise

Write a calculator with commands `Op::Add(i64)` and `Op::Set(i64)`. `exec` applies an op and records its inverse; `undo` returns `false` when there is nothing to undo. The inverse of `Set` must restore the old value, so compute it at execution time.

<details>
<summary>Show solution</summary>

```rust
#[derive(Clone, Copy)]
enum Op { Add(i64), Set(i64) }
#[derive(Default)]
struct Calc { value: i64, history: Vec<Op> }

impl Calc {
    fn apply(&mut self, op: Op) -> Op {
        match op {
            Op::Add(n) => { self.value += n; Op::Add(-n) }
            Op::Set(n) => Op::Set(std::mem::replace(&mut self.value, n)),
        }
    }
    fn exec(&mut self, op: Op) { let inv = self.apply(op); self.history.push(inv); }
    fn undo(&mut self) -> bool {
        let Some(op) = self.history.pop() else { return false };
        self.apply(op);
        true
    }
}

fn main() {
    let mut c = Calc::default();
    c.exec(Op::Add(5));
    c.exec(Op::Set(100));
    c.exec(Op::Add(-1));
    assert_eq!(c.value, 99);
    assert!(c.undo() && c.value == 100);
    assert!(c.undo() && c.undo() && c.value == 0);
    assert!(!c.undo());
    println!("ok");
}
```

▶ Run: `cargo run -p patterns-00-overview --example l07_3_solution_calc_undo`

`std::mem::replace` stores the new value and hands back the old one, which is exactly the inverse `Set`.

</details>

<a id="l8"></a>

## Observer: callbacks, Weak and channels

[Deep dive: Observer →](08-observer/README.md)

The textbook Observer has a subject holding references to observers, which often hold a reference back. That web of shared, mutable references is exactly what ownership forbids, so in Rust the pattern splits into three idioms: a list of boxed callbacks, `Weak` references so neither side keeps the other alive, and channels when observers live on other threads. A subscription handle that unsubscribes in `Drop` brings back RAII from lesson 4.

```rust
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

#[derive(Default)]
struct Bus { listeners: RefCell<Vec<(u64, Box<dyn Fn(&str)>)>>, next_id: Cell<u64> }
struct Subscription { bus: Weak<Bus>, id: u64 }

impl Drop for Subscription {
    fn drop(&mut self) {
        if let Some(bus) = self.bus.upgrade() {
            bus.listeners.borrow_mut().retain(|(id, _)| *id != self.id);
        }
    }
}

fn subscribe(bus: &Rc<Bus>, f: impl Fn(&str) + 'static) -> Subscription {
    let id = bus.next_id.replace(bus.next_id.get() + 1);
    bus.listeners.borrow_mut().push((id, Box::new(f)));
    Subscription { bus: Rc::downgrade(bus), id }
}

fn emit(bus: &Bus, msg: &str) { for (_, f) in bus.listeners.borrow().iter() { f(msg) } }

fn main() {
    let bus = Rc::new(Bus::default());
    let a = subscribe(&bus, |m| println!("a got {m}"));
    {
        let _b = subscribe(&bus, |m| println!("b got {m}"));
        emit(&bus, "one"); // a got one, b got one
    }
    emit(&bus, "two"); // a got two
    drop(a);
    emit(&bus, "three"); // nothing: no listeners left
    println!("{}", bus.listeners.borrow().len()); // 0
}
```

▶ Run: `cargo run -p patterns-00-overview --example l08_1_observer_bus`

**Quiz:** A listener registers another listener while the list is being iterated. What happens?

```rust
use std::cell::RefCell;

fn main() {
    let listeners: RefCell<Vec<Box<dyn Fn()>>> = RefCell::new(Vec::new());
    listeners.borrow_mut().push(Box::new(|| println!("hi")));
    for f in listeners.borrow().iter() {
        f();
        listeners.borrow_mut().push(Box::new(|| println!("late")));
    }
}
```

- **A.** It prints `hi` then `late`
- **B.** It prints `hi`, then panics with `RefCell already borrowed`
- **C.** Compile error E0502: cannot borrow as mutable because it is also borrowed as immutable

<details>
<summary>Answer</summary>

**B.** It prints `hi`, then panics with `RefCell already borrowed`

Right. `RefCell` moves the borrow check to run time, so the clash between the loop's shared borrow and `borrow_mut` compiles and then panics. Re-entrancy (a listener that subscribes, unsubscribes or emits) is the main hazard of callback lists: queue the change until after the loop, or iterate over a snapshot.

▶ Run: `cargo run -p patterns-00-overview --example l08_2_quiz_refcell_reentrancy`

</details>

### Exercise

Use a channel as the notification mechanism: spawn three producer threads, each sending its id squared (ids 0, 1, 2) through a cloned `Sender`, and collect everything in `main` with `rx.iter()`. Make sure the loop ends: it stops only when every `Sender` is gone.

<details>
<summary>Show solution</summary>

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    for id in 0..3u32 {
        let tx = tx.clone();
        thread::spawn(move || tx.send(id * id).unwrap());
    }
    drop(tx); // without this, rx.iter() never ends
    let mut got: Vec<u32> = rx.iter().collect();
    got.sort();
    assert_eq!(got, [0, 1, 4]);
    println!("ok");
}
```

▶ Run: `cargo run -p patterns-00-overview --example l08_3_solution_channel`

Threads finish in any order, so the test sorts first. Forgetting `drop(tx)` is the channel version of a leaked observer: the program hangs instead of finishing.

</details>

<a id="l9"></a>

## Visitor and enum dispatch

[Deep dive: Visitor →](09-visitor/README.md)

In OO languages, Visitor uses double dispatch (`accept` calls back into `visit_x`) to add operations over a fixed class hierarchy without editing the classes. In Rust a closed set of node types is an enum, and a new operation is just a function with a `match`, so most of that machinery disappears. A visitor trait still earns its place on large trees: a default method walks the structure and each visitor overrides only the nodes it cares about. That is the shape of syn's `Visit` trait; serde's `Visitor` borrows the name for a related job, driving deserialization by type.

```rust
enum Expr { Num(i64), Neg(Box<Expr>), Add(Box<Expr>, Box<Expr>) }
use Expr::*;

// A new operation is a new function.
fn eval(e: &Expr) -> i64 {
    match e {
        Num(n) => *n,
        Neg(x) => -eval(x),
        Add(a, b) => eval(a) + eval(b),
    }
}

// A visitor: visit() walks the tree, implementors override the hooks they need.
trait Visitor {
    fn visit_num(&mut self, _n: i64) {}
    fn visit(&mut self, e: &Expr) {
        match e {
            Num(n) => self.visit_num(*n),
            Neg(x) => self.visit(x),
            Add(a, b) => { self.visit(a); self.visit(b); }
        }
    }
}

struct MaxNum(i64);
impl Visitor for MaxNum { fn visit_num(&mut self, n: i64) { self.0 = self.0.max(n) } }

fn main() {
    let e = Add(Box::new(Num(2)), Box::new(Neg(Box::new(Num(5)))));
    println!("{}", eval(&e)); // -3
    let mut v = MaxNum(i64::MIN);
    v.visit(&e);
    println!("{}", v.0); // 5
}
```

▶ Run: `cargo run -p patterns-00-overview --example l09_1_visitor_expr`

**Quiz:** Why do the variants use `Box<Expr>`? What happens without it?

```rust
enum Expr { Num(i64), Add(Expr, Expr) }

fn main() {}
```

- **A.** It compiles; the box was only for performance
- **B.** Compile error E0072: recursive type `Expr` has infinite size
- **C.** Compile error E0277: `Expr` does not implement `Sized`

<details>
<summary>Answer</summary>

**B.** Compile error E0072: recursive type `Expr` has infinite size

Right. An enum is as large as its largest variant, and a variant holding two `Expr`s directly would make that infinite. A `Box`, an `Rc` or an index into an arena adds the indirection; rustc's help message suggests a `Box`, `Rc` or `&`.

▶ Must fail with E0072: [00-overview/snippets/l09_2_quiz_recursive_enum.rs](00-overview/snippets/l09_2_quiz_recursive_enum.rs)

</details>

### Exercise

A new operation over an enum needs no visitor. Write `depth(&Expr) -> usize` (a lone `Num` has depth 1) and `show(&Expr) -> String` that prints `Add` with parentheses and `Neg` with a leading minus.

<details>
<summary>Show solution</summary>

```rust
enum Expr { Num(i64), Neg(Box<Expr>), Add(Box<Expr>, Box<Expr>) }
use Expr::*;

fn depth(e: &Expr) -> usize {
    match e {
        Num(_) => 1,
        Neg(x) => 1 + depth(x),
        Add(a, b) => 1 + depth(a).max(depth(b)),
    }
}

fn show(e: &Expr) -> String {
    match e {
        Num(n) => n.to_string(),
        Neg(x) => format!("-{}", show(x)),
        Add(a, b) => format!("({} + {})", show(a), show(b)),
    }
}

fn main() {
    let e = Add(Box::new(Num(1)), Box::new(Neg(Box::new(Add(Box::new(Num(2)), Box::new(Num(3)))))));
    assert_eq!((depth(&Num(7)), depth(&e)), (1, 4));
    assert_eq!(show(&e), "(1 + -(2 + 3))");
    println!("ok");
}
```

▶ Run: `cargo run -p patterns-00-overview --example l09_3_solution_depth_show`

Each operation is one exhaustive `match`; if a variant is added later, the compiler lists every function that needs a new arm. A visitor pays off when most operations care about only a few node kinds.

</details>

## Part 3: API design

<a id="l10"></a>

## Extension and sealed traits

[Deep dive: Extension and sealed traits →](10-extension/README.md)

An extension trait adds methods to a type you do not own: define a trait, implement it for the foreign type (or blanket-implement it for every type with some bound), and callers get the methods once the trait is in scope. itertools' `Itertools` trait extends every `Iterator` this way.

A sealed trait is the opposite tool: a public trait that other crates can use but not implement, because its supertrait lives in a private module. Sealing lets you add methods later without a breaking change, since no outside impl exists that would lack them.

```rust
trait StrExt { fn word_count(&self) -> usize; }

impl StrExt for str {
    fn word_count(&self) -> usize { self.split_whitespace().count() }
}

mod shape {
    mod private { pub trait Sealed {} }

    pub trait Shape: private::Sealed { fn area(&self) -> f64; }

    pub struct Square(pub f64);
    impl private::Sealed for Square {}
    impl Shape for Square {
        fn area(&self) -> f64 { self.0 * self.0 }
    }
}

use shape::Shape;

fn main() {
    println!("{}", "design patterns in rust".word_count()); // 4
    println!("{}", shape::Square(3.0).area()); // 9
}
```

▶ Run: `cargo run -p patterns-00-overview --example l10_1_extension_sealed`

**Quiz:** Code outside the `shape` module tries to implement the sealed trait. What happens?

```rust
mod shape {
    mod private { pub trait Sealed {} }
    pub trait Shape: private::Sealed { fn area(&self) -> f64; }
}

struct Circle(f64);

impl shape::Shape for Circle { fn area(&self) -> f64 { 3.14 * self.0 * self.0 } }

fn main() {
    println!("{}", shape::Shape::area(&Circle(1.0)));
}
```

- **A.** It compiles and prints 3.14
- **B.** Compile error E0603: trait `Shape` is private
- **C.** Compile error E0277: the trait bound `Circle: Sealed` is not satisfied

<details>
<summary>Answer</summary>

**C.** Compile error E0277: the trait bound `Circle: Sealed` is not satisfied

Right. `Shape` itself is public, but its supertrait `Sealed` sits in a private module, so nobody outside can write `impl Sealed for Circle`. rustc 1.97 even adds a note calling `Shape` a "sealed trait".

▶ Must fail with E0277: [00-overview/snippets/l10_2_quiz_implement_sealed_trait.rs](00-overview/snippets/l10_2_quiz_implement_sealed_trait.rs)

</details>

### Exercise

Write an extension trait `IterStats` for every iterator over `i32`, with provided methods `sum_squares(self) -> i32` and `min_max(self) -> Option<(i32, i32)>`. Use a blanket impl so arrays, ranges and adapters all get them.

<details>
<summary>Show solution</summary>

```rust
trait IterStats: Iterator<Item = i32> + Sized {
    fn sum_squares(self) -> i32 {
        self.map(|x| x * x).sum()
    }
    fn min_max(self) -> Option<(i32, i32)> {
        self.fold(None, |acc, x| match acc {
            None => Some((x, x)),
            Some((lo, hi)) => Some((lo.min(x), hi.max(x))),
        })
    }
}

impl<I: Iterator<Item = i32>> IterStats for I {}

fn main() {
    assert_eq!([1, 2, 3].into_iter().sum_squares(), 14);
    assert_eq!((1..=4).sum_squares(), 30);
    assert_eq!([5, -2, 9].into_iter().filter(|x| *x != 9).min_max(), Some((-2, 5)));
    assert_eq!(std::iter::empty::<i32>().min_max(), None);
    println!("ok");
}
```

▶ Run: `cargo run -p patterns-00-overview --example l10_3_solution_iter_stats`

Every method has a default body, so the blanket impl is empty. The `Sized` supertrait is needed because the methods take `self` by value.

</details>

<a id="l11"></a>

## Error handling patterns

[Deep dive: Error handling patterns →](11-errors/README.md)

The basics covered the mechanics of `Result`, `?` and custom error enums. The patterns are about design. A library error is read by code, so it should be a concrete type callers can match on, ideally `#[non_exhaustive]` or an opaque struct with a `kind()` accessor like `std::io::Error`, so it can evolve without breaking anyone. An application error is read by a person, so a catch-all (`Box<dyn Error + Send + Sync>`, or the anyhow crate) with good context is enough.

Each error's `Display` describes only its own layer, and `source()` links to the cause, so a reporter can walk the chain and print every layer once. At the program's edge the chain becomes a message, a log line, an HTTP status or an exit code. For validation, errors are just values: collect them all into a `Vec` instead of stopping at the first.

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;
use std::process::ExitCode;

#[derive(Debug)]
struct ConfigError { key: &'static str, source: ParseIntError }

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad value for `{}`", self.key) // this layer only
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> { Some(&self.source) }
}

fn port(raw: &str) -> Result<u16, ConfigError> {
    raw.parse().map_err(|source| ConfigError { key: "port", source })
}

fn main() -> ExitCode {
    match port("80x") {
        Ok(p) => { println!("port {p}"); ExitCode::SUCCESS }
        Err(e) => {
            let mut msg = e.to_string();
            let mut cur = e.source();
            while let Some(cause) = cur {
                msg += &format!(": {cause}");
                cur = cause.source();
            }
            println!("error: {msg}"); // a real CLI would use eprintln!
            ExitCode::from(65) // EX_DATAERR
        }
    }
}
```

▶ Run: `cargo run -p patterns-00-overview --example l11_1_error_chain_exit_code` (it prints `` error: bad value for `port`: invalid digit found in string `` and exits with status 65 on purpose)

**Quiz:** `ConfigError` converts from `io::Error`, and `AppError` converts from `ConfigError`. What happens?

```rust
#[derive(Debug)]
struct ConfigError(std::io::Error);

#[derive(Debug)]
struct AppError(ConfigError);

impl From<std::io::Error> for ConfigError { fn from(e: std::io::Error) -> Self { ConfigError(e) } }
impl From<ConfigError> for AppError { fn from(e: ConfigError) -> Self { AppError(e) } }

fn load() -> Result<String, AppError> {
    Ok(std::fs::read_to_string("app.toml")?)
}

fn main() {
    println!("{}", load().is_ok());
}
```

- **A.** It compiles: `?` converts `io::Error` to `ConfigError`, then to `AppError`
- **B.** Compile error E0277: `?` couldn't convert the error to `AppError`
- **C.** Compile error E0119: conflicting implementations of `From`

<details>
<summary>Answer</summary>

**B.** Compile error E0277: `?` couldn't convert the error to `AppError`

Right. `?` calls `From::from` exactly once; conversions never chain. rustc points out that `From<std::io::Error>` is not implemented for `AppError`, though `From<ConfigError>` is. Let each layer convert only from the layer directly below it.

▶ Must fail with E0277: [00-overview/snippets/l11_2_quiz_from_not_transitive.rs](00-overview/snippets/l11_2_quiz_from_not_transitive.rs)

</details>

### Exercise

Write `validate(name: &str, age: &str) -> Result<(String, u8), Vec<String>>` that reports every problem at once: `name: is empty` for a blank name, and for the age either `age: must be a whole number` (it must parse as a `u8` after trimming) or `age: must be at least 13`.

<details>
<summary>Show solution</summary>

```rust
fn validate(name: &str, age: &str) -> Result<(String, u8), Vec<String>> {
    let mut errors = Vec::new();
    if name.trim().is_empty() {
        errors.push("name: is empty".to_string());
    }
    let age = match age.trim().parse::<u8>() {
        Ok(a) if a >= 13 => Some(a),
        Ok(_) => { errors.push("age: must be at least 13".to_string()); None }
        Err(_) => { errors.push("age: must be a whole number".to_string()); None }
    };
    match age {
        Some(age) if errors.is_empty() => Ok((name.trim().to_string(), age)),
        _ => Err(errors),
    }
}

fn main() {
    println!("{:?}", validate("Ada", "36"));
    println!("{:?}", validate("", "9"));
    println!("{:?}", validate("Bo", "old"));
}
```

▶ Run: `cargo run -p patterns-00-overview --example l11_3_solution_collect_errors`

Every check pushes into the list instead of returning, so a blank name and a bad age are reported together. The age check produces an `Option`, so the final `match` builds the result only when every check passed.

</details>

## Part 4: data and concurrency without shared ownership

<a id="l12"></a>

## Arenas and index-based graphs

[Deep dive: Arenas and index-based graphs →](12-arena/README.md)

Trees with parent links, doubly linked lists and graphs with cycles give a node more than one owner, which single ownership forbids. `Rc<RefCell<T>>` plus `Weak` can express it, at the cost of an allocation, two counters and a runtime borrow flag per node. The idiomatic alternative is an arena: one struct owns all nodes in a `Vec`, and links are indices wrapped in a newtype like `NodeId(u32)`. Ownership is a tree again, cycles cost nothing, and algorithms use `Vec<bool>` visited sets and plain `Copy` ids.

The catch is that the borrow checker no longer tracks the links. Removing nodes leaves stale ids behind, which generational indices (an index plus a counter that changes on every reuse) turn into detectable `None`s. That is the design of the slotmap crate and of entity ids in an ECS.

```rust
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NodeId(u32);

#[derive(Default)]
struct Graph { names: Vec<&'static str>, adj: Vec<Vec<NodeId>> }

impl Graph {
    fn add(&mut self, name: &'static str) -> NodeId {
        self.names.push(name);
        self.adj.push(Vec::new());
        NodeId(self.names.len() as u32 - 1)
    }
    fn link(&mut self, a: NodeId, b: NodeId) { self.adj[a.0 as usize].push(b); }

    /// Hop distance from `start` to every node, by breadth-first search.
    fn distances(&self, start: NodeId) -> Vec<Option<u32>> {
        let mut dist = vec![None; self.names.len()];
        dist[start.0 as usize] = Some(0);
        let mut queue = VecDeque::from([start]);
        while let Some(n) = queue.pop_front() {
            for &m in &self.adj[n.0 as usize] {
                if dist[m.0 as usize].is_none() {
                    dist[m.0 as usize] = Some(dist[n.0 as usize].unwrap() + 1);
                    queue.push_back(m);
                }
            }
        }
        dist
    }
}

fn main() {
    let mut g = Graph::default();
    let (a, b, c) = (g.add("a"), g.add("b"), g.add("c"));
    g.add("d"); // never linked
    g.link(a, b);
    g.link(b, c);
    g.link(c, a); // a cycle: no Rc, no Weak, no RefCell
    println!("{:?}", g.distances(a)); // [Some(0), Some(1), Some(2), None]
    println!("{:?}", g.adj[c.0 as usize]); // [NodeId(0)]
}
```

▶ Run: `cargo run -p patterns-00-overview --example l12_1_arena_graph`

**Quiz:** Two nodes of an arena need to change at the same time. What happens?

```rust
struct Node { score: i32 }

fn main() {
    let mut nodes = vec![Node { score: 10 }, Node { score: 0 }];
    let a = &mut nodes[0];
    let b = &mut nodes[1];
    a.score -= 5;
    b.score += 5;
}
```

- **A.** It compiles: the two indices are different, so the borrows do not overlap
- **B.** Compile error E0499: cannot borrow `nodes` as mutable more than once at a time
- **C.** It compiles, then panics with `already borrowed`

<details>
<summary>Answer</summary>

**B.** Compile error E0499: cannot borrow `nodes` as mutable more than once at a time

Right. Indices are runtime values, so the compiler treats any `&mut nodes[i]` as a borrow of the whole `Vec`. The fixes are `nodes.get_disjoint_mut([0, 1])` (stable since Rust 1.86, returns an error for equal indices), `split_at_mut`, or reading `Copy` values first and writing afterwards.

▶ Must fail with E0499: [00-overview/snippets/l12_2_quiz_two_mut_nodes.rs](00-overview/snippets/l12_2_quiz_two_mut_nodes.rs)

</details>

### Exercise

Write `transpose`, which reverses every edge of a graph stored as adjacency lists (`Vec<Vec<usize>>`): the result's list for node `v` holds every `u` with an edge `u -> v`, in ascending order of `u`. It answers "who points at me?" without scanning every edge each time.

<details>
<summary>Show solution</summary>

```rust
fn transpose(adj: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut rev = vec![Vec::new(); adj.len()];
    for (from, targets) in adj.iter().enumerate() {
        for &to in targets {
            rev[to].push(from);
        }
    }
    rev
}

fn main() {
    let adj = vec![vec![1, 2], vec![2], vec![0]];
    assert_eq!(transpose(&adj), vec![vec![2], vec![0], vec![0, 1]]);
    assert_eq!(transpose(&transpose(&adj)), adj);
    assert!(transpose(&[]).is_empty());
    println!("ok");
}
```

▶ Run: `cargo run -p patterns-00-overview --example l12_3_solution_transpose`

Walking the sources in index order makes every reversed list come out sorted, so transposing twice gives back the original graph when its lists were sorted. Keep both directions when an algorithm needs predecessors and successors; they are just two `Vec`s indexed by the same ids.

</details>

<a id="l13"></a>

## Actors and message passing

[Deep dive: Actors and message passing →](13-actors/README.md)

An actor is a thread (or async task) that owns its state outright and changes it only by handling messages from its mailbox, one at a time. Because no other thread can reach the state, it needs no `Mutex`, and because messages are handled in order, every message is atomic with respect to the others.

The idiomatic shape has three parts: a private message `enum`, a loop over the channel's `Receiver`, and a cloneable handle struct that wraps the `Sender` and offers typed methods. A method that only queues a message is a *tell*; a method that needs an answer is an *ask*, and it sends a reply channel inside the message and waits on it. The loop ends when every `Sender` (every handle) has been dropped.

```rust
use std::sync::mpsc::{self, Sender};
use std::thread;

enum Msg { Add(u64), Get(Sender<u64>) }

#[derive(Clone)]
struct Counter { tx: Sender<Msg> }

impl Counter {
    fn spawn() -> Counter {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut total = 0; // owned by this thread alone: no Mutex
            for msg in rx {
                match msg {
                    Msg::Add(n) => total += n,
                    Msg::Get(reply) => { let _ = reply.send(total); }
                }
            }
        });
        Counter { tx }
    }
    fn add(&self, n: u64) { self.tx.send(Msg::Add(n)).unwrap(); } // tell
    fn get(&self) -> u64 { // ask
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx.send(Msg::Get(reply_tx)).unwrap();
        reply_rx.recv().unwrap()
    }
}

fn main() {
    let counter = Counter::spawn();
    let workers: Vec<_> = (1..=3)
        .map(|i| { let c = counter.clone(); thread::spawn(move || c.add(i)) })
        .collect();
    for w in workers { w.join().unwrap(); }
    println!("{}", counter.get()); // 6
}
```

▶ Run: `cargo run -p patterns-00-overview --example l13_1_actor_counter`

**Quiz:** What happens when you call `total()`?

```rust
use std::sync::mpsc;
use std::thread;

fn total() -> u32 {
    let (tx, rx) = mpsc::channel::<u32>();
    let actor = thread::spawn(move || rx.iter().sum::<u32>());
    for n in 1..=3 { tx.send(n).unwrap(); }
    actor.join().unwrap()
}
```

- **A.** Returns 6
- **B.** It blocks forever
- **C.** It panics, because `join` is called while the channel is open

<details>
<summary>Answer</summary>

**B.** It blocks forever

Right. The actor sums the three numbers, then waits in `rx.iter()` for more, because `tx` is still alive in `total`. `total` meanwhile waits in `join`. Add `drop(tx);` before `join` (or send an explicit shutdown message) and it returns 6. The example runs `total()` on a helper thread and reports that it is still blocked after 500 ms.

▶ Run: `cargo run -p patterns-00-overview --example l13_2_quiz_join_without_drop`

</details>

### Exercise

Write a `Stack` actor over `Vec<i32>` with a cloneable handle: `push(n)` is a tell, `pop()` is an ask returning `Option<i32>`. `Stack::spawn()` returns the handle and the actor's `JoinHandle`, and joining after every handle is dropped returns the items left on the stack.

<details>
<summary>Show solution</summary>

```rust
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

enum Msg { Push(i32), Pop(Sender<Option<i32>>) }

#[derive(Clone)]
struct Stack { tx: Sender<Msg> }

impl Stack {
    fn spawn() -> (Stack, JoinHandle<Vec<i32>>) {
        let (tx, rx) = mpsc::channel();
        let actor = thread::spawn(move || {
            let mut items = Vec::new();
            for msg in rx {
                match msg {
                    Msg::Push(n) => items.push(n),
                    Msg::Pop(reply) => { let _ = reply.send(items.pop()); }
                }
            }
            items // returned once every handle is dropped
        });
        (Stack { tx }, actor)
    }
    fn push(&self, n: i32) { self.tx.send(Msg::Push(n)).unwrap(); }
    fn pop(&self) -> Option<i32> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.tx.send(Msg::Pop(reply_tx)).unwrap();
        reply_rx.recv().unwrap()
    }
}

fn main() {
    let (stack, actor) = Stack::spawn();
    let other = stack.clone();
    stack.push(1);
    stack.push(2);
    other.push(3);
    assert_eq!(other.pop(), Some(3));
    drop(stack);
    drop(other); // the last handle: the actor's loop ends
    assert_eq!(actor.join().unwrap(), vec![1, 2]);
    println!("ok");
}
```

▶ Run: `cargo run -p patterns-00-overview --example l13_3_solution_stack_actor`

`other.push(3)` and `other.pop()` come from the same thread, so they reach the actor in that order and the pop sees 3. Dropping the last handle closes the mailbox, the `for` loop ends, and the thread returns its state through `join`.

</details>

---

## Suggested order

The pages build on each other, so reading them in order pays off. Newtype and Builder introduce the ideas that Typestate combines: wrapper types that carry meaning, and construction that moves checks to compile time. RAII returns in Observer, where a subscription handle unsubscribes when dropped. Strategy, State machines, Command and Visitor each compare the same three tools (enums, closures and trait objects) on a different problem, so the trade-offs become familiar. Extension and sealed traits turn to API design: how to add methods to types you do not own and how to keep a public trait free to evolve. Error handling patterns continue that theme with error types that can evolve too. Arenas and actors close the tutorial with two ways to structure larger programs without shared ownership: index-based data for graphs, and message passing for state that many threads touch.

[Back to Advanced Rust](../02-advanced/README.md)

[Start: Newtype](01-newtype/README.md)
