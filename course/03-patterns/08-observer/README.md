*Rust Design Patterns · Deep dive 8 of 10*

# Observer: callbacks, Weak and channels

Observer is the pattern where Rust pushes back hardest. The textbook version is a graph of objects that all point at each other and all mutate each other, which is exactly what the borrow checker exists to prevent. This page works through the shapes that do fit: owned callback lists, shared observers behind `Rc<RefCell>`, `Weak` so observers can die, subscription tokens that unsubscribe on drop, channels that decouple the two sides completely, and returning events instead of calling anyone at all. Along the way you will meet every runtime panic and leak that the "just add `Rc<RefCell>`" approach hides. Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This directory is a Cargo package, `patterns-08-observer`, in the course workspace.

- Every runnable code block below is an example in [`examples/`](examples/). Run one with `cargo run -p patterns-08-observer --example <name>`; the name is given under each block. Where the output is deterministic, the expected stdout is recorded at the bottom of the example file and checked.
- Every block that is meant to fail to compile (or to warn) is in [`snippets/`](snippets/), with the error code it must produce in its first lines.
- The exercises (section 9) are real code: stubs in [`src/exercises.rs`](src/exercises.rs), tests in [`tests/exercises.rs`](tests/exercises.rs), reference solutions in [`src/solutions.rs`](src/solutions.rs). Run `cargo test -p patterns-08-observer` while you work, and `cargo test -p patterns-08-observer --features solutions` to run the same tests against the reference solutions.
- `cargo xtask check course/03-patterns/08-observer` checks everything at once: it runs every example against its recorded output, checks every snippet's error code, and runs the tests against the solutions.

**Sections:** [1 · GoF shape and the borrow wall](#s1) · [2 · Callback lists](#s2) · [3 · Rc<RefCell> observers](#s3) · [4 · Weak and leaks](#s4) · [5 · Subscription handles](#s5) · [6 · Channels](#s6) · [7 · Push, pull and deferred notify](#s7) · [8 · Real-world shapes](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## The GoF Observer and the borrow wall

In the Gang of Four book a *subject* keeps a list of *observers*. Observers register with `attach`, and when the subject's state changes it calls `notify` on each of them. In Java or C# both sides are garbage-collected references: the subject holds pointers to the observers, the observers often hold a pointer back to the subject to pull its state, and anyone else can hold pointers to either. Nobody owns anything and everything is mutable.

The trait part translates directly. The part that does not translate is the list. If the subject owns its observers outright, the code is simple and compiles:

```rust
trait Observer {
    fn notify(&mut self, event: &str);
}

struct Logger {
    prefix: &'static str,
}

impl Observer for Logger {
    fn notify(&mut self, event: &str) {
        println!("{}: {event}", self.prefix);
    }
}

struct Subject {
    observers: Vec<Box<dyn Observer>>,
}

impl Subject {
    fn attach(&mut self, o: Box<dyn Observer>) {
        self.observers.push(o);
    }
    fn emit(&mut self, event: &str) {
        for o in &mut self.observers {
            o.notify(event);
        }
    }
}

fn main() {
    let mut s = Subject { observers: Vec::new() };
    s.attach(Box::new(Logger { prefix: "audit" }));
    s.attach(Box::new(Logger { prefix: "metrics" }));
    s.emit("saved");
}
```

▶ Run: `cargo run -p patterns-08-observer --example s01_subject_owns_observers`

```text
audit: saved
metrics: saved
```

That works as long as nobody else needs the observer. As soon as an observer accumulates state that someone outside wants to read (a counter, a cache, a view model), the subject cannot own it alone. The literal GoF translation is to store a reference instead, and since `notify` mutates, it has to be a mutable reference:

```rust
trait Observer {
    fn notify(&mut self, e: &str);
}

struct Subject<'a> {
    observers: Vec<&'a mut dyn Observer>,
}

impl<'a> Subject<'a> {
    fn attach(&mut self, o: &'a mut dyn Observer) {
        self.observers.push(o);
    }
    fn emit(&mut self, e: &str) {
        for o in self.observers.iter_mut() {
            o.notify(e);
        }
    }
}

struct Counter {
    n: u32,
}

impl Observer for Counter {
    fn notify(&mut self, _: &str) {
        self.n += 1;
    }
}

fn main() {
    let mut c = Counter { n: 0 };
    let mut s = Subject { observers: Vec::new() };
    s.attach(&mut c);
    s.emit("a");
    println!("{}", c.n);
    s.emit("b");
}
```

▶ Must fail with E0502: [snippets/s01_subject_holds_mut_observer.rs](snippets/s01_subject_holds_mut_observer.rs)

```text
error[E0502]: cannot borrow `c.n` as immutable because it is also borrowed as mutable
  --> src/main.rs:35:20
   |
33 |     s.attach(&mut c);
   |              ------ mutable borrow occurs here
34 |     s.emit("a");
35 |     println!("{}", c.n);
   |                    ^^^ immutable borrow occurs here
36 |     s.emit("b");
   |     - mutable borrow later used here
```

A `&mut` is an exclusive borrow, and the subject now holds it for as long as the subject is used. The observer is locked away inside the subject: you cannot read it, you cannot attach it to a second subject, and you cannot let it hold a reference back to the subject. This is not a quirk to work around; it is the borrow checker telling you that the GoF design is a shared mutable graph. Every option on this page is a different answer to "who owns the observer, and who may mutate it when":

- **The subject owns it** (above, and boxed closures in section 2). Cheapest and simplest. Outside state must be shared deliberately.
- **Shared ownership with interior mutability**: `Rc<RefCell<T>>` (section 3), with `Weak` so the subject does not keep observers alive (section 4).
- **The subject owns a token, not the observer**: subscription handles (section 5).
- **Nobody shares anything**: messages over a channel (section 6), or events returned to the caller (section 7).

**Quiz:** Same types as the failing example. Only `main` changes: the `println!` moves below the second `emit`. What happens?

```rust
trait Observer {
    fn notify(&mut self, e: &str);
}

struct Subject<'a> {
    observers: Vec<&'a mut dyn Observer>,
}

impl<'a> Subject<'a> {
    fn attach(&mut self, o: &'a mut dyn Observer) { self.observers.push(o); }
    fn emit(&mut self, e: &str) {
        for o in self.observers.iter_mut() { o.notify(e); }
    }
}

struct Counter { n: u32 }

impl Observer for Counter {
    fn notify(&mut self, _: &str) { self.n += 1; }
}

fn main() {
    let mut c = Counter { n: 0 };
    let mut s = Subject { observers: Vec::new() };
    s.attach(&mut c);
    s.emit("a");
    s.emit("b");
    println!("{}", c.n);
}
```

▶ Run: `cargo run -p patterns-08-observer --example s01_quiz_read_after_last_emit`

- **A.** E0502, the subject still borrows `c` at the end of `main`
- **B.** Compiles and prints `2`
- **C.** Compiles and prints `0`

<details>
<summary>Answer</summary>

**B.** Compiles and prints `2`

Right. Non-lexical lifetimes end the borrow after the last use of `s`, and `Subject` has no destructor that could use it later (a `Vec` of plain references has no drop glue that touches the referents). So reading `c.n` afterwards is fine. The pattern works only when the subject is short-lived, a scope you finish before looking at the observers.

</details>

**Quiz:** Now the subject stores shared references and the counter uses a `Cell`. What happens?

```rust
use std::cell::Cell;

trait Observer {
    fn notify(&self, e: &str);
}

struct Counter {
    n: Cell<u32>,
}

impl Observer for Counter {
    fn notify(&self, _: &str) {
        self.n.set(self.n.get() + 1);
    }
}

struct Subject<'a> {
    observers: Vec<&'a dyn Observer>,
}

impl<'a> Subject<'a> {
    fn emit(&self, e: &str) {
        for o in &self.observers {
            o.notify(e);
        }
    }
}

fn main() {
    let c = Counter { n: Cell::new(0) };
    let s = Subject { observers: vec![&c, &c] };
    s.emit("a");
    print!("{} ", c.n.get());
    s.emit("b");
    println!("{}", c.n.get());
}
```

▶ Run: `cargo run -p patterns-08-observer --example s01_quiz_shared_refs_and_cell`

- **A.** E0502, `c` is borrowed by the subject
- **B.** Prints `1 2`
- **C.** Prints `2 4`

<details>
<summary>Answer</summary>

**C.** Prints `2 4`

Right. Shared borrows coexist, so reading `c` between emits is allowed, and the same observer can even be attached twice. Interior mutability (`Cell` here) moves the "who may mutate" question from compile time to the type. This is the lightest-weight observer Rust has: no allocation, no reference counting, but it is still tied to a scope.

</details>

<a id="s2"></a>

## Callback lists: `Vec<Box<dyn FnMut>>`

In Rust the observer interface is usually just a closure. A one-method trait whose only job is "call me back" is what `Fn`, `FnMut` and `FnOnce` already are, and a closure carries its own state in its captures. The subject owns a list of boxed closures:

```rust
#![allow(dead_code)] // Logout's field is only read through Debug
#[derive(Debug)]
enum Event {
    Login { user: String },
    Logout { user: String },
}

#[derive(Default)]
struct EventBus {
    handlers: Vec<Box<dyn FnMut(&Event)>>,
}

impl EventBus {
    fn subscribe(&mut self, f: impl FnMut(&Event) + 'static) {
        self.handlers.push(Box::new(f));
    }
    fn publish(&mut self, e: &Event) {
        for h in &mut self.handlers {
            h(e);
        }
    }
}

fn main() {
    let mut bus = EventBus::default();

    let mut logins = 0; // moved into the closure below
    bus.subscribe(move |e| {
        if let Event::Login { user } = e {
            logins += 1;
            println!("login #{logins}: {user}");
        }
    });
    bus.subscribe(|e| println!("audit: {e:?}"));

    bus.publish(&Event::Login { user: "ana".into() });
    bus.publish(&Event::Logout { user: "ana".into() });
    bus.publish(&Event::Login { user: "bo".into() });
}
```

▶ Run: `cargo run -p patterns-08-observer --example s02_callback_list`

```text
login #1: ana
audit: Login { user: "ana" }
audit: Logout { user: "ana" }
login #2: bo
audit: Login { user: "bo" }
```

Notes on the choices made here:

- **`FnMut`, not `Fn`.** Handlers can keep private state (the login counter) without any cell. The price is that `publish` needs `&mut self`. If you want `publish(&self)` (because the bus is shared), store `Box<dyn Fn(&Event)>` and let handlers use `Cell` or `RefCell` for their state.
- **The event is passed as `&Event`.** No clone per handler. The handler cannot keep the reference past the call; section 7 covers when to pass owned events instead.
- **One allocation per handler, one indirect call per notification.** For an event bus that is irrelevant. For a hot inner loop with a fixed set of listeners, a generic parameter (`struct Bus<F: FnMut(&Event)>`) or an enum of known listeners gives static dispatch, at the cost of a closed set. The trade-off is the same as in the [Strategy deep dive](../05-strategy/README.md).
- **Handlers run in registration order**, because it is a `Vec`. That is a guarantee you are now making to your callers.

### The hidden `'static`

The `move` above is not decoration. Try to register a closure that borrows a local instead of owning it:

```rust
struct Emitter {
    handlers: Vec<Box<dyn FnMut(u32)>>,
}

impl Emitter {
    fn on(&mut self, f: Box<dyn FnMut(u32)>) {
        self.handlers.push(f);
    }
    fn emit(&mut self, x: u32) {
        for h in &mut self.handlers {
            h(x);
        }
    }
}

fn main() {
    let mut total = 0;
    let mut e = Emitter { handlers: Vec::new() };
    e.on(Box::new(|x| total += x));
    e.emit(5);
}
```

▶ Must fail with E0597: [snippets/s02_boxed_callback_borrows_local.rs](snippets/s02_boxed_callback_borrows_local.rs)

```text
error[E0597]: `total` does not live long enough
  --> src/main.rs:19:23
   |
17 |     let mut total = 0;
   |         --------- binding `total` declared here
18 |     let mut e = Emitter { handlers: Vec::new() };
19 |     e.on(Box::new(|x| total += x));
   |          -------------^^^^^------
   |          |        |   |
   |          |        |   borrowed value does not live long enough
   |          |        value captured here
   |          coercion requires that `total` is borrowed for `'static`
20 |     e.emit(5);
21 | }
   | - `total` dropped here while still borrowed
   |
   = note: due to object lifetime defaults, `Box<dyn FnMut(u32)>` actually means `Box<(dyn FnMut(u32) + 'static)>`
```

The last note is the whole story. A trait object always has a lifetime bound, and in `Box<dyn Trait>` written without one, the default is `'static`. So a stored callback may not borrow anything from the stack. If the parameter is written as `impl FnMut(u32) + 'static` instead, you get E0373 ("closure may outlive the current function") with a suggestion to add `move` ([snippets/s02_impl_static_param_needs_move.rs](snippets/s02_impl_static_param_needs_move.rs)). Either way you have three ways out:

1. **Move the state in** (`move` closure), as in the first example. Nobody else can see it afterwards.
2. **Share the state**: move an `Rc<Cell<u32>>` clone into the closure and keep another clone outside. This is what most real callback code does.
3. **Give the trait object a shorter lifetime**: `Box<dyn FnMut(u32) + 'a>`, making the emitter itself borrow from its environment.

```rust
struct Emitter<'a> {
    handlers: Vec<Box<dyn FnMut(u32) + 'a>>,
}

impl<'a> Emitter<'a> {
    fn new() -> Self {
        Emitter { handlers: Vec::new() }
    }
    fn on(&mut self, f: impl FnMut(u32) + 'a) {
        self.handlers.push(Box::new(f));
    }
    fn emit(&mut self, x: u32) {
        for h in &mut self.handlers {
            h(x);
        }
    }
}

fn main() {
    let mut total = 0;
    let mut seen = Vec::new();
    {
        let mut e = Emitter::new();
        e.on(|x| total += x);
        e.on(|x| seen.push(x));
        e.emit(5);
        e.emit(7);
    } // e is dropped here, which ends the borrows of total and seen
    println!("{total} {seen:?}"); // 12 [5, 7]
}
```

▶ Run: `cargo run -p patterns-08-observer --example s02_scoped_emitter`

The `'a` version is a scoped observer: perfect for "run this algorithm and report progress to these closures", useless for anything that outlives a stack frame. Note how the lifetime parameter now infects every type that holds an `Emitter`.

**Quiz:** The scoped `Emitter<'a>` from above, but without the inner block. What happens?

```rust
struct Emitter<'a> {
    handlers: Vec<Box<dyn FnMut(u32) + 'a>>,
}

impl<'a> Emitter<'a> {
    fn new() -> Self {
        Emitter { handlers: Vec::new() }
    }
    fn on(&mut self, f: impl FnMut(u32) + 'a) {
        self.handlers.push(Box::new(f));
    }
    fn emit(&mut self, x: u32) {
        for h in &mut self.handlers {
            h(x);
        }
    }
}

fn main() {
    let mut total = 0;
    let mut e = Emitter::new();
    e.on(|x| total += x);
    e.emit(5);
    println!("{total}");
}
```

▶ Must fail with E0502: [snippets/s02_quiz_scoped_emitter_drop_glue.rs](snippets/s02_quiz_scoped_emitter_drop_glue.rs)

- **A.** Prints `5`: NLL ends the borrow after the last `emit`
- **B.** E0502: the borrow may still be used when `e` is dropped
- **C.** E0597: `total` does not live long enough

<details>
<summary>Answer</summary>

**B.** E0502: the borrow may still be used when `e` is dropped

Right. Unlike the `Vec<&mut dyn Observer>` in quiz 1, a `Box<dyn FnMut + 'a>` has drop glue: dropping the box runs the closure's destructor, which the compiler must assume can use `'a`. rustc says so: "mutable borrow might be used here, when `e` is dropped and runs the destructor for type `Emitter<'\_>`". Drop `e` explicitly or scope it.

</details>

**Quiz:** A simplified `EventBus` (events are `&str`, handlers keep the default `'static` bound) and a counter that lives outside it. What happens?

```rust
use std::cell::Cell;
use std::rc::Rc;

struct EventBus {
    handlers: Vec<Box<dyn FnMut(&str)>>,
}

impl EventBus {
    fn subscribe(&mut self, f: impl FnMut(&str) + 'static) {
        self.handlers.push(Box::new(f));
    }
    fn publish(&mut self, e: &str) {
        for h in &mut self.handlers {
            h(e);
        }
    }
}

fn main() {
    let mut bus = EventBus { handlers: Vec::new() };
    let count = Rc::new(Cell::new(0));
    let c = Rc::clone(&count);
    bus.subscribe(move |_| c.set(c.get() + 1));
    bus.publish("a");
    bus.publish("b");
    println!("{}", count.get());
}
```

▶ Run: `cargo run -p patterns-08-observer --example s02_quiz_rc_cell_shared_counter`

- **A.** Compiles and prints `2`
- **B.** E0373: the closure captures `c`, which is not `'static`
- **C.** Compiles and prints `0`, because the closure got its own copy of the counter

<details>
<summary>Answer</summary>

**A.** Compiles and prints `2`

Right. The closure owns `c` (an `Rc`, so it is `'static`), and `count` points at the same `Cell`. This is the standard "share state with a callback" idiom on one thread; on several threads it becomes `Arc<AtomicUsize>` or `Arc<Mutex<T>>`.

</details>

<a id="s3"></a>

## Shared observers with `Rc<RefCell<T>>`

When an observer is a real object that other code also reads and mutates (a view, a cache, a statistics collector), shared ownership is the direct translation of the GoF graph: the subject holds one `Rc`, the rest of the program holds others, and `RefCell` provides mutation through any of them.

```rust
use std::cell::RefCell;
use std::rc::Rc;

trait Observer {
    fn notify(&mut self, price: f64);
}

#[derive(Default)]
struct Stats {
    count: u32,
    max: f64,
}

impl Observer for Stats {
    fn notify(&mut self, price: f64) {
        self.count += 1;
        self.max = self.max.max(price);
    }
}

#[derive(Default)]
struct Ticker {
    observers: Vec<Rc<RefCell<dyn Observer>>>,
}

impl Ticker {
    fn attach(&mut self, o: Rc<RefCell<dyn Observer>>) {
        self.observers.push(o);
    }
    fn tick(&mut self, price: f64) {
        for o in &self.observers {
            o.borrow_mut().notify(price);
        }
    }
}

fn main() {
    let stats = Rc::new(RefCell::new(Stats::default()));
    let mut ticker = Ticker::default();
    // Rc<RefCell<Stats>> coerces to Rc<RefCell<dyn Observer>>
    ticker.attach(stats.clone());
    ticker.tick(10.0);
    ticker.tick(12.5);

    let s = stats.borrow();
    println!("{} ticks, max {}", s.count, s.max);
    println!("strong count: {}", Rc::strong_count(&stats));
}
```

▶ Run: `cargo run -p patterns-08-observer --example s03_rc_refcell_observers`

```text
2 ticks, max 12.5
strong count: 2
```

The unsized coercion from `Rc<RefCell<Stats>>` to `Rc<RefCell<dyn Observer>>` works because `RefCell<T: ?Sized>` and `Rc` both support it. The caller keeps the concrete type and can read `count` without any downcasting. That is the main reason to choose this shape over a closure list.

**Quiz:** A style-conscious reviewer changes `stats.clone()` to `Rc::clone(&stats)`, as the Book recommends. What happens?

```rust
use std::cell::RefCell;
use std::rc::Rc;

trait Observer {
    fn notify(&mut self, price: f64);
}

#[derive(Default)]
struct Stats {
    count: u32,
}

impl Observer for Stats {
    fn notify(&mut self, _: f64) {
        self.count += 1;
    }
}

fn attach(list: &mut Vec<Rc<RefCell<dyn Observer>>>, o: Rc<RefCell<dyn Observer>>) {
    list.push(o);
}

fn main() {
    let stats = Rc::new(RefCell::new(Stats::default()));
    let mut list = Vec::new();
    attach(&mut list, Rc::clone(&stats));
    println!("{}", Rc::strong_count(&stats));
}
```

▶ Must fail with E0308: [snippets/s03_quiz_rc_clone_no_coercion.rs](snippets/s03_quiz_rc_clone_no_coercion.rs)

- **A.** Prints `2`; it is the same call written differently
- **B.** E0308 mismatched types
- **C.** E0277: `Stats` does not implement `Clone`

<details>
<summary>Answer</summary>

**B.** E0308 mismatched types

Right. The expected type `Rc<RefCell<dyn Observer>>` flows into the generic call, so the compiler picks `Rc::<RefCell<dyn Observer>>::clone`, which wants a `&Rc<RefCell<dyn Observer>>`, and coercions do not apply behind that reference: "expected `&Rc<RefCell<dyn Observer>>`, found `&Rc<RefCell<Stats>>`". `stats.clone()` works because method resolution fixes the type first and the coercion happens on the returned value. Alternatives: `Rc::clone(&stats) as _` or a `let` with the concrete type first.

</details>

### Re-entrancy: the panic you will hit

`RefCell` turns borrow errors into runtime panics, and Observer is the pattern that produces re-entrant borrows. During `tick` the subject is mutably borrowed; if an observer tries to look at the subject (the GoF "pull" style, where the notification says "something changed" and the observer asks the subject what), it borrows something that is already borrowed:

```rust
use std::cell::RefCell;
use std::rc::Rc;

trait Observer {
    fn notify(&mut self, price: f64);
}

#[derive(Default)]
struct Ticker {
    last: f64,
    observers: Vec<Rc<RefCell<dyn Observer>>>,
}

impl Ticker {
    fn tick(&mut self, price: f64) {
        self.last = price;
        for o in &self.observers {
            o.borrow_mut().notify(price);
        }
    }
}

// Pull style: the observer reads the subject when notified.
struct Spread {
    ticker: Rc<RefCell<Ticker>>,
}

impl Observer for Spread {
    fn notify(&mut self, price: f64) {
        let last = self.ticker.borrow().last; // ticker is mutably borrowed by tick()
        println!("{price} vs {last}");
    }
}

fn main() {
    let ticker = Rc::new(RefCell::new(Ticker::default()));
    let spread = Rc::new(RefCell::new(Spread { ticker: ticker.clone() }));
    ticker.borrow_mut().observers.push(spread);
    ticker.borrow_mut().tick(10.0);
}
```

▶ Run: `cargo run -p patterns-08-observer --example s03_reentrant_pull_panics` (panics on purpose)

```text
thread 'main' panicked at src/main.rs:30:32:
RefCell already mutably borrowed
```

On rustc 1.97 the two messages are `RefCell already mutably borrowed` (a `borrow()` while a `borrow_mut()` is live) and `RefCell already borrowed` (a `borrow_mut()` while any borrow is live). Older toolchains printed `already borrowed: BorrowMutError` and `already mutably borrowed: BorrowError`, so search for both when reading old issues.

The standard fix is to **release the subject before notifying**: update state and snapshot the observer list inside a short borrow, then call observers with no borrow of the subject held. Cloning a `Vec<Rc<_>>` costs one allocation and one refcount bump per observer, which is almost always fine.

```rust
use std::cell::RefCell;
use std::rc::Rc;

trait Observer {
    fn notify(&mut self, price: f64);
}

#[derive(Default)]
struct Ticker {
    last: f64,
    observers: Vec<Rc<RefCell<dyn Observer>>>,
}

// Takes the RefCell, not &mut Ticker, so it can control how long the borrow lasts.
fn tick(ticker: &RefCell<Ticker>, price: f64) {
    let observers = {
        let mut t = ticker.borrow_mut();
        t.last = price;
        t.observers.clone()
    }; // borrow of the ticker ends here
    for o in observers {
        o.borrow_mut().notify(price);
    }
}

struct Spread {
    ticker: Rc<RefCell<Ticker>>,
}

impl Observer for Spread {
    fn notify(&mut self, price: f64) {
        let last = self.ticker.borrow().last;
        println!("{price} vs {last}");
    }
}

fn main() {
    let ticker = Rc::new(RefCell::new(Ticker::default()));
    let spread = Rc::new(RefCell::new(Spread { ticker: ticker.clone() }));
    ticker.borrow_mut().observers.push(spread);
    tick(&ticker, 10.0);
    tick(&ticker, 11.0);
}
```

▶ Run: `cargo run -p patterns-08-observer --example s03_snapshot_then_notify`

```text
10 vs 10
11 vs 11
```

Two side effects of snapshotting worth knowing. An observer attached during a notification is not called until the next one, and an observer detached during a notification still receives the current one. Both are usually what you want, but write them down. (This program also leaks: `Spread` and `Ticker` point at each other with strong references. Section 4 fixes that.)

**Quiz:** Back to the first, non-snapshotting `Ticker`. This observer does not read the ticker; it re-emits through it. What happens?

```rust
use std::cell::RefCell;
use std::rc::Rc;

trait Observer {
    fn notify(&mut self, price: f64);
}

#[derive(Default)]
struct Ticker {
    observers: Vec<Rc<RefCell<dyn Observer>>>,
}

impl Ticker {
    fn tick(&mut self, price: f64) {
        for o in &self.observers { o.borrow_mut().notify(price); }
    }
}

struct Rounder { ticker: Rc<RefCell<Ticker>> }

impl Observer for Rounder {
    fn notify(&mut self, price: f64) {
        println!("got {price}");
        if price.fract() != 0.0 {
            self.ticker.borrow_mut().tick(price.round());
        }
    }
}

fn main() {
    let ticker = Rc::new(RefCell::new(Ticker::default()));
    let r = Rc::new(RefCell::new(Rounder { ticker: ticker.clone() }));
    ticker.borrow_mut().observers.push(r);
    ticker.borrow_mut().tick(9.6);
}
```

▶ Run: `cargo run -p patterns-08-observer --example s03_quiz_reentrant_emit_panics` (panics on purpose)

- **A.** Prints `got 9.6` then `got 10`
- **B.** Prints `got 9.6`, then panics with `RefCell already borrowed`
- **C.** Prints `got 9.6`, then panics with `RefCell already mutably borrowed`
- **D.** Stack overflow from infinite recursion

<details>
<summary>Answer</summary>

**B.** Prints `got 9.6`, then panics with `RefCell already borrowed`

Right. `borrow_mut()` on a cell that is already borrowed (here mutably, by the outer `tick`) reports "already borrowed". Snapshotting the list would get past the ticker, but then the nested `tick` would call `borrow_mut()` on the `Rounder` itself, which is still borrowed by the outer notification, and panic with the same message. Re-entrant emission needs a queue (section 7), not just a snapshot.

</details>

<a id="s4"></a>

## Weak references: letting observers die

A subject that holds `Rc` observers keeps them alive. A window that was closed still gets notifications, still holds memory, and if it points back to the subject, neither is ever freed. Reference counting cannot collect cycles:

```rust
#![allow(dead_code)]
use std::cell::RefCell;
use std::rc::Rc;

struct Subject {
    observers: Vec<Rc<RefCell<Watcher>>>,
}

struct Watcher {
    subject: Rc<RefCell<Subject>>,
}

impl Drop for Subject {
    fn drop(&mut self) {
        println!("drop subject");
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        println!("drop watcher");
    }
}

fn main() {
    let subject = Rc::new(RefCell::new(Subject { observers: vec![] }));
    let watcher = Rc::new(RefCell::new(Watcher { subject: subject.clone() }));
    subject.borrow_mut().observers.push(watcher.clone());

    println!("subject strong = {}", Rc::strong_count(&subject));
    println!("watcher strong = {}", Rc::strong_count(&watcher));
    drop(watcher);
    drop(subject);
    println!("end of main");
}
```

▶ Run: `cargo run -p patterns-08-observer --example s04_rc_cycle_leaks`

```text
subject strong = 2
watcher strong = 2
end of main
```

No destructor ran. After the two `drop` calls each allocation still has a strong count of 1, held by the other one. Leaking is safe in Rust (no undefined behaviour), so nothing warns you. In a long-running GUI this is a slow memory leak plus ghost observers that keep doing work.

The fix is to decide which edge is the owning one and make the other `Weak`. For Observer the usual answer is that **the subject should not own its observers**: whoever created the observer owns it, and the subject keeps a `Weak` that it upgrades for each notification. Dead observers are pruned as a side effect:

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

trait Observer {
    fn notify(&mut self, event: &str);
}

struct Panel {
    name: &'static str,
}

impl Observer for Panel {
    fn notify(&mut self, event: &str) {
        println!("{} got {event}", self.name);
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        println!("{} closed", self.name);
    }
}

#[derive(Default)]
struct Subject {
    observers: Vec<Weak<RefCell<dyn Observer>>>,
}

impl Subject {
    fn attach<O: Observer + 'static>(&mut self, o: &Rc<RefCell<O>>) {
        let weak: Weak<RefCell<O>> = Rc::downgrade(o);
        self.observers.push(weak); // coerces to Weak<RefCell<dyn Observer>>
    }
    fn emit(&mut self, event: &str) {
        self.observers.retain(|w| match w.upgrade() {
            Some(o) => {
                o.borrow_mut().notify(event);
                true
            }
            None => false, // the observer was dropped: prune it
        });
    }
}

fn main() {
    let mut subject = Subject::default();
    let a = Rc::new(RefCell::new(Panel { name: "a" }));
    let b = Rc::new(RefCell::new(Panel { name: "b" }));
    subject.attach(&a);
    subject.attach(&b);

    subject.emit("first");
    drop(b);
    subject.emit("second");
    println!("live observers: {}", subject.observers.len());
}
```

▶ Run: `cargo run -p patterns-08-observer --example s04_weak_observers`

```text
a got first
b got first
b closed
a got second
live observers: 1
a closed
```

Details that matter:

- **`upgrade()` returns an `Option<Rc<T>>`** that keeps the observer alive for the duration of the call, so an observer cannot be freed halfway through its own `notify`.
- **The value and the allocation die at different times.** When the strong count reaches zero the value is dropped (you see "b closed" immediately), but the heap block holding the counts lives until the last `Weak` is gone too. Pruning dead entries matters for memory, not just for speed.
- **Pruning lazily in `emit`** is the cheapest strategy. A subject that rarely emits can accumulate dead entries; prune on `attach` as well if that matters.
- **An object that must register itself** (an observer whose constructor attaches to a subject) needs a `Weak` to itself before it exists. `Rc::new_cyclic` exists for exactly that: it hands the closure a `&Weak<T>` pointing at the allocation under construction.
- **Threads**: the same shapes exist as `Arc`, `std::sync::Weak` and `Mutex` or `RwLock`. The re-entrancy hazard then usually becomes a deadlock instead of a clean panic: locking a std `Mutex` again on the thread that holds it is documented as unspecified (it might deadlock or panic), which is worse to debug.

**Quiz:** What does this print?

```rust
use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("observer"));
    let w = Rc::downgrade(&a);
    let w2 = w.clone();
    let strong = a.clone();
    print!("{} {} ", Rc::strong_count(&a), Rc::weak_count(&a));
    drop(a);
    print!("{} ", w.upgrade().is_some());
    drop(strong);
    println!("{} {}", w.upgrade().is_some(), w2.strong_count());
}
```

▶ Run: `cargo run -p patterns-08-observer --example s04_quiz_strong_weak_counts`

- **A.** `2 2 true false 0`
- **B.** `2 2 false false 0`
- **C.** `2 1 true false 1`

<details>
<summary>Answer</summary>

**A.** `2 2 true false 0`

Right. Two strong handles (`a` and `strong`) and two weak ones (`w` and its clone). Dropping `a` leaves `strong`, so upgrading still succeeds. After the last strong handle goes, every `upgrade` returns `None` and `Weak::strong_count` reports 0.

</details>

**Quiz:** Using the `Subject` and `Panel` from above, what does this `main` print?

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

trait Observer { fn notify(&mut self, event: &str); }

struct Panel { name: &'static str }
impl Observer for Panel {
    fn notify(&mut self, event: &str) { println!("{} got {event}", self.name); }
}
impl Drop for Panel {
    fn drop(&mut self) { println!("{} closed", self.name); }
}

#[derive(Default)]
struct Subject { observers: Vec<Weak<RefCell<dyn Observer>>> }

impl Subject {
    fn attach<O: Observer + 'static>(&mut self, o: &Rc<RefCell<O>>) {
        let weak: Weak<RefCell<O>> = Rc::downgrade(o);
        self.observers.push(weak);
    }
    fn emit(&mut self, event: &str) {
        self.observers.retain(|w| match w.upgrade() {
            Some(o) => { o.borrow_mut().notify(event); true }
            None => false,
        });
    }
}

fn main() {
    let mut subject = Subject::default();
    subject.attach(&Rc::new(RefCell::new(Panel { name: "tmp" })));
    subject.emit("hello");
    println!("live: {}", subject.observers.len());
}
```

▶ Run: `cargo run -p patterns-08-observer --example s04_quiz_temporary_observer`

- **A.** `tmp got hello`, `live: 1`, `tmp closed`
- **B.** `tmp closed`, `live: 0`
- **C.** E0716: temporary value dropped while borrowed

<details>
<summary>Answer</summary>

**B.** `tmp closed`, `live: 0`

Right. The only strong reference is a temporary that dies at the end of the `attach` statement, so the panel is closed before anything is emitted, and `emit` prunes the dead entry. It compiles because `attach` keeps only a `Weak`, not the borrow. This is the classic Weak-observer bug: "I subscribed and never got called". Somebody has to own the observer.

</details>

<a id="s5"></a>

## Subscription handles: unsubscribe on drop

`Weak` observers tie the subscription's lifetime to the observer's lifetime. Often you want to tie it to something else: a component's lifetime, a scope, a request. The RAII answer (see the [RAII deep dive](../04-raii/README.md)) is that `subscribe` returns a **token**, and dropping the token unsubscribes. The subject keeps owning the callback; the caller owns the right to stay subscribed.

The implementation needs two things: an id per subscription, and a way for the token to reach the registry. The registry lives in an `Rc<RefCell<_>>`, and the token holds a `Weak` back-pointer so that a token outliving the bus is harmless and does not keep the bus alive.

```rust
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

type Handler<E> = Box<dyn FnMut(&E)>;

struct Registry<E> {
    next_id: u64,
    handlers: Vec<(u64, Handler<E>)>,
}

struct Bus<E> {
    inner: Rc<RefCell<Registry<E>>>,
}

#[must_use = "dropping a Subscription unsubscribes immediately"]
struct Subscription<E> {
    id: u64,
    registry: Weak<RefCell<Registry<E>>>,
}

impl<E> Bus<E> {
    fn new() -> Self {
        let reg = Registry { next_id: 0, handlers: Vec::new() };
        Bus { inner: Rc::new(RefCell::new(reg)) }
    }
    fn subscribe(&self, f: impl FnMut(&E) + 'static) -> Subscription<E> {
        let mut reg = self.inner.borrow_mut();
        let id = reg.next_id;
        reg.next_id += 1;
        reg.handlers.push((id, Box::new(f)));
        Subscription { id, registry: Rc::downgrade(&self.inner) }
    }
    fn publish(&self, e: &E) {
        for (_, h) in self.inner.borrow_mut().handlers.iter_mut() {
            h(e);
        }
    }
    fn len(&self) -> usize {
        self.inner.borrow().handlers.len()
    }
}

impl<E> Drop for Subscription<E> {
    fn drop(&mut self) {
        if let Some(reg) = self.registry.upgrade() {
            reg.borrow_mut().handlers.retain(|(id, _)| *id != self.id);
        }
    }
}

fn main() {
    let bus = Bus::new();
    let hits = Rc::new(Cell::new(0));
    let h = hits.clone();
    let sub = bus.subscribe(move |n: &i32| h.set(h.get() + n));

    bus.publish(&5);
    println!("subscribers: {}", bus.len());
    drop(sub);
    bus.publish(&100);
    println!("hits = {}, subscribers: {}", hits.get(), bus.len());
}
```

▶ Run: `cargo run -p patterns-08-observer --example s05_subscription_tokens`

```text
subscribers: 1
hits = 5, subscribers: 0
```

Design notes:

- **Ids, not indices.** Removing entry 0 shifts every index, so a token storing an index would unsubscribe the wrong handler. A monotonically increasing `u64` never repeats in practice. A `Vec` with linear removal is fine for tens of subscribers; use a `BTreeMap<u64, Handler>` (ordered, so notification order stays deterministic) or a slab for thousands. Avoid `HashMap` if callers can observe the order.
- **`#[must_use]`** catches the most common bug, a subscription that is created and immediately dropped. A bare `bus.subscribe(...);` statement produces `` warning: unused `Subscription` that must be used `` with your custom note ([snippets/s05_must_use_subscription.rs](snippets/s05_must_use_subscription.rs)). Beware the help line that comes with it: rustc suggests `let _ = ...` to ignore the value, and for a guard that is exactly the wrong fix (see the quiz).
- **Escape hatch.** Offer an explicit way to subscribe forever (a `detach(self)` that uses `std::mem::forget`, or a separate `subscribe_forever`) rather than making users call `mem::forget` themselves.
- **Re-entrancy again.** A one-shot handler that drops its own token inside `publish` would call `borrow_mut()` on the registry while `publish` holds it, and panic with `RefCell already borrowed`. Robust implementations use `try_borrow_mut()` in `Drop` and, if it fails, push the id onto a separate "pending removals" list that `publish` drains after its loop.

Real-world shapes: in GTK's Rust bindings, `connect_*` methods return a `SignalHandlerId` that you pass to `disconnect` explicitly (a token without RAII). In tokio, a `broadcast::Receiver` is itself the subscription: dropping it unsubscribes. In Leptos, effects belong to a reactive owner and are cleaned up when that owner is disposed, the same ownership idea one level up.

**Quiz:** A stand-in for a subscription token. What does this print?

```rust
struct Subscription(&'static str);

impl Drop for Subscription {
    fn drop(&mut self) {
        println!("unsubscribe {}", self.0);
    }
}

fn main() {
    let _ = Subscription("a");
    let _b = Subscription("b");
    println!("publishing");
}
```

▶ Run: `cargo run -p patterns-08-observer --example s05_quiz_let_underscore_drops`

- **A.** `publishing`, `unsubscribe b`, `unsubscribe a`
- **B.** `unsubscribe a`, `publishing`, `unsubscribe b`
- **C.** `publishing`, `unsubscribe a`, `unsubscribe b`

<details>
<summary>Answer</summary>

**B.** `unsubscribe a`, `publishing`, `unsubscribe b`

Right. `_` is not a binding; the value is a temporary dropped at the end of the statement, so "a" unsubscribes before anything is published. `_b` is a real binding that lives to the end of the scope. For guards, always name the binding (`_sub`, `_guard`).

</details>

**Quiz:** With a compact version of the token bus, the token outlives the bus. What happens?

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

type Registry = Vec<(u64, Box<dyn FnMut(&i32)>)>;

struct Bus {
    inner: Rc<RefCell<Registry>>,
    next_id: u64,
}

struct Subscription {
    id: u64,
    registry: Weak<RefCell<Registry>>,
}

impl Bus {
    fn subscribe(&mut self, f: impl FnMut(&i32) + 'static) -> Subscription {
        self.next_id += 1;
        self.inner.borrow_mut().push((self.next_id, Box::new(f)));
        Subscription { id: self.next_id, registry: Rc::downgrade(&self.inner) }
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        match self.registry.upgrade() {
            Some(reg) => reg.borrow_mut().retain(|(id, _)| *id != self.id),
            None => println!("bus already gone"),
        }
    }
}

fn main() {
    let sub = {
        let mut bus = Bus { inner: Rc::new(RefCell::new(Vec::new())), next_id: 0 };
        bus.subscribe(|n| println!("{n}"))
    };
    println!("bus dropped");
    drop(sub);
}
```

▶ Run: `cargo run -p patterns-08-observer --example s05_quiz_token_outlives_bus`

- **A.** E0597: the subscription borrows `bus`
- **B.** Panics in `Drop` because the registry was freed
- **C.** Prints `bus dropped` then `bus already gone`

<details>
<summary>Answer</summary>

**C.** Prints `bus dropped` then `bus already gone`

Right. The token holds no borrow (so no lifetime ties it to `bus`) and no strong reference (so it does not keep the registry alive). When the bus goes, the registry and its handlers go with it, and the token's `upgrade` returns `None`. With an `Rc` back-pointer instead, the registry and every handler in it would live until the token was dropped.

</details>

<a id="s6"></a>

## Channels as observers

Every hazard so far came from the subject calling observer code synchronously, on its own stack, while holding borrows. A channel removes that coupling entirely. The subject sends a value and returns; the observer receives it later, on its own schedule, often on its own thread. No shared mutable state, no re-entrancy, no lifetimes beyond `'static + Send` on the message.

```rust
#![allow(dead_code)]
use std::sync::mpsc;
use std::thread;

#[derive(Debug)]
enum Event {
    Progress(u8),
    Done,
}

fn main() {
    let (tx, rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        for p in [25, 50, 100] {
            tx.send(Event::Progress(p)).unwrap();
        }
        tx.send(Event::Done).unwrap();
    }); // tx is dropped when the thread ends, which ends the loop below

    for ev in rx {
        println!("{ev:?}");
    }
    worker.join().unwrap();
}
```

▶ Run: `cargo run -p patterns-08-observer --example s06_channel_observer`

```text
Progress(25)
Progress(50)
Progress(100)
Done
```

The receiving loop ends when **every** `Sender` has been dropped. That is the channel's version of "unsubscribe": the receiver learns the subject is gone because `recv()` returns `Err(RecvError)`. In the other direction, `send` returns `Err(SendError(value))` once the receiver is gone, handing the value back to you.

### Broadcasting with std

`mpsc` means multi-producer, single-consumer. Cloning a `Sender` gives you more producers; there is no way to clone a `Receiver`, and even multi-consumer channels (crossbeam's, for example) deliver each message to *one* receiver, which is a work queue, not Observer. To broadcast with std you keep one `Sender` per subscriber and clone the event for each. A failed `send` is your notification that the subscriber went away, so it doubles as pruning:

```rust
use std::sync::mpsc::{self, Receiver, Sender};

#[derive(Debug, Clone)]
struct Tick(u32);

#[derive(Default)]
struct Hub {
    subscribers: Vec<Sender<Tick>>,
}

impl Hub {
    fn subscribe(&mut self) -> Receiver<Tick> {
        let (tx, rx) = mpsc::channel();
        self.subscribers.push(tx);
        rx
    }
    /// Sends to every live subscriber, drops dead ones, returns how many got it.
    fn publish(&mut self, t: Tick) -> usize {
        self.subscribers.retain(|tx| tx.send(t.clone()).is_ok());
        self.subscribers.len()
    }
}

fn main() {
    let mut hub = Hub::default();
    let a = hub.subscribe();
    let b = hub.subscribe();
    println!("delivered to {}", hub.publish(Tick(1)));
    drop(b);
    println!("delivered to {}", hub.publish(Tick(2)));
    let got: Vec<u32> = a.try_iter().map(|t| t.0).collect();
    println!("a got {got:?}");
}
```

▶ Run: `cargo run -p patterns-08-observer --example s06_broadcast_hub`

```text
delivered to 2
delivered to 1
a got [1, 2]
```

The same hub works across threads unchanged, since `Sender` and `Receiver` are `Send` when the message is. Each subscriber thread loops on its receiver and exits when the hub is dropped:

```rust
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

#[derive(Default)]
struct Hub {
    subscribers: Vec<Sender<u32>>,
}

impl Hub {
    fn subscribe(&mut self) -> Receiver<u32> {
        let (tx, rx) = mpsc::channel();
        self.subscribers.push(tx);
        rx
    }
    fn publish(&mut self, v: u32) {
        self.subscribers.retain(|tx| tx.send(v).is_ok());
    }
}

fn main() {
    let mut hub = Hub::default();
    let workers: Vec<_> = (1..=3)
        .map(|k| {
            let rx = hub.subscribe();
            thread::spawn(move || rx.iter().map(|v| v * k).sum::<u32>())
        })
        .collect();

    for v in 1..=4 {
        hub.publish(v);
    }
    drop(hub); // drops every Sender, so each rx.iter() ends

    let totals: Vec<u32> = workers.into_iter().map(|w| w.join().unwrap()).collect();
    println!("{totals:?}"); // [10, 20, 30]
}
```

▶ Run: `cargo run -p patterns-08-observer --example s06_hub_across_threads`

Trade-offs of channels as observers:

- **Owned messages.** Every subscriber gets its own value, so events must be `Clone` (or wrapped in `Arc` to make the clone cheap) and `Send` to cross threads.
- **Unbounded by default.** `mpsc::channel` never blocks the sender, so a slow subscriber grows its queue without limit. `mpsc::sync_channel(n)` is bounded and makes `send` block when full; in a broadcast hub that means one slow subscriber stalls everyone, so `try_send` with a drop-or-disconnect policy is common.
- **Asynchronous delivery.** When `publish` returns, nobody has reacted yet. If the caller needs the observers' effects to be visible immediately (a UI that must be consistent before the next frame), synchronous callbacks are the right tool.
- **Per-sender ordering only.** Messages from one sender arrive in order. Messages from different senders interleave arbitrarily.

**In async code** use the purpose-built channels. `tokio::sync::broadcast` is a real multi-consumer broadcast: `Sender::subscribe()` creates a new `Receiver` that sees every value sent after it subscribed, values must be `Clone`, and the buffer is bounded, so a receiver that falls behind gets `RecvError::Lagged(n)` telling it how many messages it missed, instead of blocking the sender. `tokio::sync::watch` keeps only the latest value: receivers `await` `changed()` and read with `borrow()`. Watch is the right shape for state (current config, connection status) where intermediate values do not matter; broadcast is for events where each one matters.

**Quiz:** What does this print?

```rust
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel::<i32>();
    drop(rx);
    let r = tx.send(7);
    println!("{r:?}");
    if let Err(e) = r {
        println!("{e} / got back {}", e.0);
    }
}
```

▶ Run: `cargo run -p patterns-08-observer --example s06_quiz_send_to_closed_channel`

- **A.** Panics: sending on a closed channel
- **B.** `Err(SendError { .. })` then `sending on a closed channel / got back 7`
- **C.** `Ok(())`, because the value is buffered

<details>
<summary>Answer</summary>

**B.** `Err(SendError { .. })` then `sending on a closed channel / got back 7`

Right. `send` never panics; it returns `Err(SendError(value))` so you get the value back. Its `Debug` output hides the payload (`SendError { .. }`), and its `Display` text is "sending on a closed channel". This is the signal the hub uses to prune subscribers.

</details>

**Quiz:** What does `run()` do?

```rust
use std::sync::mpsc;
use std::thread;

pub fn run() -> u32 {
    let (tx, rx) = mpsc::channel();
    for i in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || tx.send(i).unwrap());
    }
    rx.iter().sum()
}
```

▶ Run: `cargo run -p patterns-08-observer --example s06_quiz_original_sender_alive` (its `main` calls `run` on a helper thread and shows that it is still waiting after 500 ms)

- **A.** Returns `3`
- **B.** Never returns
- **C.** Panics in one of the threads

<details>
<summary>Answer</summary>

**B.** Never returns

Right. The three clones are dropped when their threads finish, but the original `tx` is still alive in `run`, so the channel is never disconnected and `rx.iter()` waits forever after the third value. Add `drop(tx);` before summing. The same bug appears in a broadcast hub that is never dropped.

</details>

<a id="s7"></a>

## Push vs pull, borrowed vs owned, and deferred notification

### Push or pull

In **push** style the event carries the data (`PriceChanged { old, new }`). In **pull** style it only says "something changed" and the observer queries the subject. Pull is popular in OO because events stay tiny and observers fetch exactly what they need. In Rust, pull means the observer needs access to the subject during notification, which is exactly the re-entrant borrow from section 3. Prefer push: put everything an observer needs into the event, and observers never touch the subject. If the payload is large, push an `Arc` or a cheap snapshot.

### Borrowed or owned events

- **`&Event`** (callbacks): zero copies, the event can borrow from the subject's state, but observers cannot keep it. An observer that wants to keep part of it clones that part.
- **Owned `Event: Clone`** (channels): one clone per subscriber, required whenever the observer runs later or elsewhere. `Arc<Event>` turns N deep clones into N refcount bumps.
- **Owned, delivered once** (`FnOnce` or a single consumer): when exactly one party should take the value, it is not Observer anymore; it is a callback or a future.

### Notifying in the middle of a mutation

Even with plain owned callbacks and no `RefCell`, the borrow checker objects to the most natural code: notifying from inside a loop that mutates the subject.

```rust
struct Change {
    sku: &'static str,
    qty: u32,
}

struct Inventory {
    items: Vec<(&'static str, u32)>,
    listeners: Vec<Box<dyn FnMut(&Change)>>,
}

impl Inventory {
    fn notify(&mut self, c: &Change) {
        for l in &mut self.listeners {
            l(c);
        }
    }
    fn restock(&mut self, n: u32) {
        for (sku, qty) in self.items.iter_mut() {
            *qty += n;
            self.notify(&Change { sku, qty: *qty });
        }
    }
}
```

▶ Must fail with E0499: [snippets/s07_notify_inside_mutation.rs](snippets/s07_notify_inside_mutation.rs)

```text
error[E0499]: cannot borrow `*self` as mutable more than once at a time
  --> src/lib.rs:20:13
   |
18 |         for (sku, qty) in self.items.iter_mut() {
   |                           ---------------------
   |                           |
   |                           first mutable borrow occurs here
   |                           first borrow later used here
19 |             *qty += n;
20 |             self.notify(&Change { sku, qty: *qty });
   |             ^^^^ second mutable borrow occurs here
```

`self.notify` borrows all of `self`, including `items`, which the loop is mutating. The compiler is preventing something real: in a language without this check, a listener that reads the inventory would see it half-restocked. The **deferred notify** pattern finishes the mutation first, collects the events, and notifies once the state is consistent:

```rust
struct Change {
    sku: &'static str,
    qty: u32,
}

struct Inventory {
    items: Vec<(&'static str, u32)>,
    listeners: Vec<Box<dyn FnMut(&Change)>>,
}

impl Inventory {
    fn notify(&mut self, c: &Change) {
        for l in &mut self.listeners {
            l(c);
        }
    }
    fn restock(&mut self, n: u32) {
        let changes: Vec<Change> = self
            .items
            .iter_mut()
            .map(|(sku, qty)| {
                *qty += n;
                Change { sku, qty: *qty }
            })
            .collect(); // mutation finished, borrow of items ended
        for c in &changes {
            self.notify(c);
        }
    }
}

fn main() {
    let mut inv = Inventory { items: vec![("bolt", 3), ("nut", 0)], listeners: Vec::new() };
    inv.listeners.push(Box::new(|c| println!("{} now {}", c.sku, c.qty)));
    inv.restock(10);
}
```

▶ Run: `cargo run -p patterns-08-observer --example s07_collect_then_notify`

```text
bolt now 13
nut now 10
```

Generalised, this is the "collect, then notify" rule: **never call foreign code while your invariants are broken or your borrows are live**. It applies equally to `RefCell` borrows (section 3's snapshot), mutex guards (calling callbacks under a lock invites deadlock) and plain `&mut` (this example).

**Quiz:** Instead of deferring, a colleague inlines the listener loop in `restock`. What happens?

```rust
struct Change {
    sku: &'static str,
    qty: u32,
}

struct Inventory {
    items: Vec<(&'static str, u32)>,
    listeners: Vec<Box<dyn FnMut(&Change)>>,
}

impl Inventory {
    fn restock(&mut self, n: u32) {
        for (sku, qty) in self.items.iter_mut() {
            *qty += n;
            for l in &mut self.listeners {
                l(&Change { sku, qty: *qty });
            }
        }
    }
}

fn main() {
    let mut inv = Inventory { items: vec![("bolt", 3), ("nut", 0)], listeners: Vec::new() };
    inv.listeners.push(Box::new(|c| println!("{} now {}", c.sku, c.qty)));
    inv.restock(10);
}
```

▶ Run: `cargo run -p patterns-08-observer --example s07_quiz_disjoint_field_borrows`

- **A.** E0499 again: `self` is borrowed twice
- **B.** Compiles and prints `bolt now 13`, `nut now 10`
- **C.** Compiles but panics at runtime

<details>
<summary>Answer</summary>

**B.** Compiles and prints `bolt now 13`, `nut now 10`

Right. Inside one function body the borrow checker tracks fields separately, so borrowing `self.items` and `self.listeners` mutably at the same time is fine. It is a legitimate fix when listeners cannot see the inventory anyway (they cannot here: they only get the `Change`). Deferring is still the better default, because it keeps working when listeners later get read access through some shared handle.

</details>

### Ordering and re-entrant emission: use a queue

Quiz 6 showed that an observer emitting a new event during notification panics with `RefCell`. Even where it does not panic, nested emission produces depth-first ordering: observer 2 sees the follow-up event before observer 3 has seen the original. Most event systems avoid both problems the same way: events raised during dispatch are **queued** and delivered after the current one has reached every observer. In Rust the cleanest version does not even give handlers a reference to the bus. Handlers *return* follow-up events and the dispatcher owns the queue:

```rust
#![allow(dead_code)]
use std::collections::VecDeque;

#[derive(Debug)]
enum Ev {
    OrderPlaced(u32),
    StockLow(&'static str),
    EmailSent(&'static str),
}

struct Dispatcher {
    handlers: Vec<Box<dyn FnMut(&Ev) -> Vec<Ev>>>,
}

impl Dispatcher {
    fn run(&mut self, first: Ev) -> Vec<Ev> {
        let mut queue = VecDeque::from([first]);
        let mut log = Vec::new();
        while let Some(ev) = queue.pop_front() {
            for h in &mut self.handlers {
                queue.extend(h(&ev));
            }
            log.push(ev);
        }
        log
    }
}

fn main() {
    let mut d = Dispatcher { handlers: Vec::new() };
    d.handlers.push(Box::new(|e| match e {
        Ev::OrderPlaced(n) if *n > 5 => vec![Ev::StockLow("widget")],
        _ => vec![],
    }));
    d.handlers.push(Box::new(|e| match e {
        Ev::StockLow(item) => vec![Ev::EmailSent(item)],
        _ => vec![],
    }));
    d.handlers.push(Box::new(|e| match e {
        Ev::OrderPlaced(_) => vec![Ev::EmailSent("customer")],
        _ => vec![],
    }));
    for ev in d.run(Ev::OrderPlaced(9)) {
        println!("{ev:?}");
    }
}
```

▶ Run: `cargo run -p patterns-08-observer --example s07_dispatcher_queue`

Handlers stay pure functions of the event (easy to unit test), there is no shared state, no `RefCell`, and every handler sees every event in a well-defined breadth-first order. If a cycle of handlers could ping-pong forever, cap the number of processed events.

**Quiz:** What does the dispatcher above print?

- **A.** `OrderPlaced(9)`, `StockLow("widget")`, `EmailSent("widget")`, `EmailSent("customer")`
- **B.** `OrderPlaced(9)`, `StockLow("widget")`, `EmailSent("customer")`, `EmailSent("widget")`
- **C.** `OrderPlaced(9)`, `EmailSent("customer")`, `StockLow("widget")`, `EmailSent("widget")`

<details>
<summary>Answer</summary>

**B.** `OrderPlaced(9)`, `StockLow("widget")`, `EmailSent("customer")`, `EmailSent("widget")`

Right. Processing `OrderPlaced(9)` runs all three handlers, which enqueue `StockLow("widget")` (handler 1) and then `EmailSent("customer")` (handler 3). Only then does `StockLow` get dispatched, enqueuing `EmailSent("widget")` behind the customer email. Breadth-first, registration order within each level.

</details>

<a id="s8"></a>

## Real-world shapes, and choosing

### Signals and fine-grained reactivity

GUI toolkits call observers *signals* and *slots*. Reactive frameworks go further: a *signal* is an observable value, and derived values and side effects subscribe to it. A hand-rolled push-based signal is a value plus a subscriber list:

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Signal<T> {
    value: RefCell<T>,
    subscribers: RefCell<Vec<Rc<dyn Fn(&T)>>>,
}

impl<T: Clone> Signal<T> {
    fn new(v: T) -> Rc<Self> {
        Rc::new(Signal { value: RefCell::new(v), subscribers: RefCell::new(Vec::new()) })
    }
    fn get(&self) -> T {
        self.value.borrow().clone()
    }
    fn subscribe(&self, f: impl Fn(&T) + 'static) {
        self.subscribers.borrow_mut().push(Rc::new(f));
    }
    fn set(&self, v: T) {
        *self.value.borrow_mut() = v.clone();
        let subs = self.subscribers.borrow().clone(); // snapshot, see section 3
        for s in subs {
            s(&v);
        }
    }
}

fn main() {
    let count = Signal::new(1);
    let doubled = Signal::new(count.get() * 2);

    // A derived signal: count pushes into doubled.
    let d = Rc::clone(&doubled);
    count.subscribe(move |c| d.set(c * 2));
    // An "effect".
    doubled.subscribe(|v| println!("doubled is now {v}"));

    count.set(5);
    count.set(6);
    println!("final: {} {}", count.get(), doubled.get());
}
```

▶ Run: `cargo run -p patterns-08-observer --example s08_signal`

```text
doubled is now 10
doubled is now 12
final: 6 12
```

Notice everything this toy makes you do by hand: wire each dependency with `subscribe`, clone `Rc`s into closures, snapshot to survive re-entrancy, and never unsubscribe. Frameworks like Leptos exist to remove that. In Leptos, an effect or memo does not subscribe explicitly: while it runs, the reactive system records which signals it reads, and when any of them changes it is re-run. Dependencies are discovered automatically and can change from run to run (a branch that stops reading a signal stops depending on it). Reactive nodes are owned by a reactive owner and cleaned up when it is disposed, so subscriptions do not outlive the component that created them. That is fine-grained reactivity: an update re-runs exactly the effects that read the changed signal, rather than re-rendering a whole tree. Conceptually it is still Observer, with automatic subscription and RAII-style cleanup layered on top.

### Event buses keyed by type

Larger applications sometimes want one bus that carries many unrelated event types, without a giant `enum`. `TypeId` and `Any` give you an open set at the cost of a runtime downcast:

```rust
use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Default)]
struct TypedBus {
    handlers: HashMap<TypeId, Vec<Box<dyn FnMut(&dyn Any)>>>,
}

impl TypedBus {
    fn on<E: 'static>(&mut self, mut f: impl FnMut(&E) + 'static) {
        self.handlers
            .entry(TypeId::of::<E>())
            .or_default()
            .push(Box::new(move |e: &dyn Any| f(e.downcast_ref::<E>().unwrap())));
    }
    /// Returns how many handlers received the event.
    fn emit<E: 'static>(&mut self, e: E) -> usize {
        match self.handlers.get_mut(&TypeId::of::<E>()) {
            Some(hs) => {
                for h in hs.iter_mut() {
                    h(&e);
                }
                hs.len()
            }
            None => 0,
        }
    }
}

struct UserCreated(String);
struct OrderShipped(u32);

fn main() {
    let mut bus = TypedBus::default();
    bus.on(|e: &UserCreated| println!("welcome, {}", e.0));
    bus.on(|e: &OrderShipped| println!("order {} shipped", e.0));
    bus.on(|e: &OrderShipped| println!("analytics: order {}", e.0));

    println!("{}", bus.emit(UserCreated("ana".into())));
    println!("{}", bus.emit(OrderShipped(42)));
}
```

▶ Run: `cargo run -p patterns-08-observer --example s08_typed_bus`

```text
welcome, ana
1
order 42 shipped
analytics: order 42
2
```

The `unwrap` cannot fail because the map key guarantees the type. The real cost is that the compiler no longer checks that anyone listens for what you emit. Use this shape at plugin boundaries where the set of events is genuinely open; inside one crate, an `enum` keeps exhaustiveness checking and is easier to follow.

**Quiz:** With the `TypedBus` above, what does this print?

```rust
use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Default)]
struct TypedBus { handlers: HashMap<TypeId, Vec<Box<dyn FnMut(&dyn Any)>>> }

impl TypedBus {
    fn on<E: 'static>(&mut self, mut f: impl FnMut(&E) + 'static) {
        let h = move |e: &dyn Any| f(e.downcast_ref::<E>().unwrap());
        self.handlers.entry(TypeId::of::<E>()).or_default().push(Box::new(h));
    }
    fn emit<E: 'static>(&mut self, e: E) -> usize {
        let Some(hs) = self.handlers.get_mut(&TypeId::of::<E>()) else { return 0 };
        for h in hs.iter_mut() { h(&e); }
        hs.len()
    }
}

fn main() {
    let mut bus = TypedBus::default();
    bus.on(|s: &String| println!("log: {s}"));
    println!("{}", bus.emit("disk full"));
}
```

▶ Run: `cargo run -p patterns-08-observer --example s08_quiz_str_vs_string_type_id`

- **A.** `log: disk full` then `1`
- **B.** `0`
- **C.** Panics in `downcast_ref(...).unwrap()`
- **D.** E0308: expected `String`, found `&str`

<details>
<summary>Answer</summary>

**B.** `0`

Right. `emit("disk full")` infers `E = &'static str`, whose `TypeId` differs from `String`'s. No handler is found, nothing is printed, and the event silently vanishes. This is the main argument against type-keyed buses inside a single codebase.

</details>

### Choosing, and when not to use Observer

- **One caller wants the result?** Return it. A function that returns `Vec<Event>` or `impl Iterator<Item = Event>` (like the handlers in section 7) is an observer with exactly one subscriber, the caller, and none of the ownership problems.
- **Progress reporting from an algorithm?** Take a `&mut impl FnMut(Progress)` parameter. Scoped, zero allocation, no registration.
- **Another thread or task reacts?** A channel. Use `watch`-style "latest value" semantics for state and broadcast semantics for events.
- **Several independent listeners on one thread, owned by the subject?** `Vec<Box<dyn FnMut(&E)>>`, with subscription tokens if listeners come and go.
- **Listeners are objects with their own lifetime that others also use?** `Weak<RefCell<dyn Observer>>` with snapshot-then-notify. This is the most complex option; reach for it last.
- **A UI with derived state?** Use your framework's signals rather than hand-rolling any of the above.

> The strongest Rust-specific advice about Observer is to make the dependency graph a tree. Every time you find yourself adding an `Rc` back-pointer so an observer can reach its subject, ask whether the event could carry the data instead (push), whether the observer could return a value instead of mutating something (section 7), or whether a channel could carry it. The borrow checker's resistance is a design review, not just friction.

<a id="s9"></a>

## Exercises

The exercises are real code. Each one is a module in [`src/exercises.rs`](src/exercises.rs) with `todo!()` bodies; [`tests/exercises.rs`](tests/exercises.rs) holds the tests.

- Work in `src/exercises.rs` and check with `cargo test -p patterns-08-observer` (all exercise tests fail until you fill in the stubs).
- Reference solutions are in [`src/solutions.rs`](src/solutions.rs): `cargo test -p patterns-08-observer --features solutions` runs the same tests against them.

### 1. A counting callback list [Level 1]

Write `struct Emitter` holding `Vec<Box<dyn Fn(u32)>>` with `on(&mut self, f)` and `emit(&self, x: u32)` (note: `&self`). Register two handlers: one that sums every value into a shared total, one that counts how many events it saw. Emit 1, 2, 3 and assert the total is 6 and the count is 3. In the crate, `Emitter::new()` is provided and the tests do the registering and asserting.

Work in module `ex1_emitter` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

Because `emit` takes `&self`, the handlers are `Fn`, so they cannot mutate captured integers directly. Share an `Rc<Cell<u32>>` between the closure (via `move`) and the code that reads the totals.

</details>

<details>
<summary>Show solution</summary>

This is module `ex1_emitter` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex1_emitter` in src/solutions.rs, which `cargo test -p patterns-08-observer --features solutions` checks -->
```rust
#[derive(Default)]
pub struct Emitter {
    handlers: Vec<Box<dyn Fn(u32)>>,
}

impl Emitter {
    pub fn new() -> Self {
        Emitter::default()
    }

    /// Register a handler. Handlers run in registration order.
    pub fn on(&mut self, f: impl Fn(u32) + 'static) {
        self.handlers.push(Box::new(f));
    }

    /// Call every handler with `x`. Takes `&self`, so handlers are `Fn`.
    pub fn emit(&self, x: u32) {
        for h in &self.handlers {
            h(x);
        }
    }
}
```

`Fn` handlers plus `Cell` let `emit` work through a shared reference, which is what you need when the emitter itself is shared. The strong count shows the closure really holds its own handle.

</details>

### 2. Weak observers with pruning [Level 2]

Implement `Subject` holding `Vec<Weak<RefCell<dyn Observer>>>`, where `trait Observer { fn notify(&mut self, v: i32); }`. Give it `attach`, `emit(&mut self, v) -> usize` returning how many observers were notified, and `len()`. Write an observer `Sum` that adds values up. Attach two sums, emit, drop one, emit again, and assert on the return values, both sums, and that the dead observer was pruned. The tests do the attaching, dropping and asserting.

Work in module `ex2_weak` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

Make `attach` generic over `O: Observer + 'static` and take `&Rc<RefCell<O>>`; `Rc::downgrade` gives a `Weak<RefCell<O>>` that coerces when pushed. In `emit`, use `retain` with `upgrade()` and count the successes. Read a dropped sum's value before dropping it.

</details>

<details>
<summary>Show solution</summary>

This is module `ex2_weak` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex2_weak` in src/solutions.rs, which `cargo test -p patterns-08-observer --features solutions` checks -->
```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub trait Observer {
    fn notify(&mut self, v: i32);
}

/// Adds up every value it is notified with.
#[derive(Default)]
pub struct Sum(pub i32);

impl Observer for Sum {
    fn notify(&mut self, v: i32) {
        self.0 += v;
    }
}

#[derive(Default)]
pub struct Subject {
    observers: Vec<Weak<RefCell<dyn Observer>>>,
}

impl Subject {
    /// Keep a `Weak` to `o`; the subject never keeps an observer alive.
    pub fn attach<O: Observer + 'static>(&mut self, o: &Rc<RefCell<O>>) {
        let w: Weak<RefCell<O>> = Rc::downgrade(o);
        self.observers.push(w);
    }

    /// Notify every live observer, prune dead ones, return how many were notified.
    pub fn emit(&mut self, v: i32) -> usize {
        let mut notified = 0;
        self.observers.retain(|w| match w.upgrade() {
            Some(o) => {
                o.borrow_mut().notify(v);
                notified += 1;
                true
            }
            None => false,
        });
        notified
    }

    /// Number of entries, including dead ones not yet pruned.
    pub fn len(&self) -> usize {
        self.observers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.observers.is_empty()
    }
}
```

The subject never extends an observer's life. Pruning is lazy, which the `len() == 2` assertion makes explicit, and `weak_count` confirms the subject holds exactly one weak handle to the survivor.

</details>

### 3. Subscription tokens [Level 3]

Build a `Bus` for `&str` events where `subscribe` returns a `#[must_use]` `Subscription` that unsubscribes on drop, using an id and a `Weak` back-pointer. Store handlers in a `BTreeMap<u64, Box<dyn FnMut(&str)>>` so notification order is deterministic. Test that: both subscribers receive events in subscription order; dropping the first token removes only that handler; a token that outlives the bus drops without panicking. The tests check those three properties.

Work in module `ex3_tokens` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

Record received events into an `Rc<RefCell<Vec<String>>>` log shared by both handlers, prefixing each entry with the subscriber's name. In `Drop`, `upgrade()` the weak pointer and call `remove(&self.id)` on the map if the bus still exists.

</details>

<details>
<summary>Show solution</summary>

This is module `ex3_tokens` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex3_tokens` in src/solutions.rs, which `cargo test -p patterns-08-observer --features solutions` checks -->
```rust
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

type Handlers = BTreeMap<u64, Box<dyn FnMut(&str)>>;

pub struct Bus {
    handlers: Rc<RefCell<Handlers>>,
    next_id: u64,
}

/// Unsubscribes its handler when dropped.
#[must_use = "dropping a Subscription unsubscribes immediately"]
pub struct Subscription {
    id: u64,
    handlers: Weak<RefCell<Handlers>>,
}

impl Bus {
    pub fn new() -> Self {
        Bus {
            handlers: Rc::new(RefCell::new(BTreeMap::new())),
            next_id: 0,
        }
    }

    pub fn subscribe(&mut self, f: impl FnMut(&str) + 'static) -> Subscription {
        let id = self.next_id;
        self.next_id += 1;
        self.handlers.borrow_mut().insert(id, Box::new(f));
        Subscription {
            id,
            handlers: Rc::downgrade(&self.handlers),
        }
    }

    /// Call every handler, in subscription order.
    pub fn publish(&self, e: &str) {
        for h in self.handlers.borrow_mut().values_mut() {
            h(e);
        }
    }

    pub fn len(&self) -> usize {
        self.handlers.borrow().len()
    }

    pub fn is_empty(&self) -> bool {
        self.handlers.borrow().is_empty()
    }
}

impl Default for Bus {
    fn default() -> Self {
        Bus::new()
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        if let Some(h) = self.handlers.upgrade() {
            h.borrow_mut().remove(&self.id);
        }
    }
}
```

The final assertion checks the memory story: once the bus is gone, its handlers (and the `Rc` clones they captured) are freed even though a token was still alive, because the token's back-pointer is weak.

</details>

### 4. A re-entrancy-safe bus [Level 4]

Build `Bus<E>` whose `emit(&self, e: E)` may be called from inside a handler without panicking, and whose delivery is breadth-first: an event emitted during dispatch is delivered after the current event has reached every handler. Handlers have type `Rc<dyn Fn(&Bus<E>, &E)>`, so they receive the bus as a parameter and need no back-pointer. Handlers may also subscribe new handlers during dispatch; those start receiving from the next event. Test with a handler that turns `Ping(n)` into `Ping(n - 1)` until 0, and a logging handler. In the crate, the struct's fields and `new()` are provided, plus `is_dispatching()` for the tests.

Work in module `ex4_reentrant` of `src/exercises.rs`.

<details>
<summary>Hint</summary>

Use `RefCell<VecDeque<E>>` for the queue and a `Cell<bool>` "dispatching" flag. `emit` always pushes; if the flag is already set it returns (the outer loop will deliver the event). Otherwise it sets the flag and loops: pop an event in its own short borrow, snapshot the handler list in another short borrow, call each handler with no borrow held. Clear the flag at the end.

</details>

<details>
<summary>Show solution</summary>

This is module `ex4_reentrant` of [`src/solutions.rs`](src/solutions.rs); the tests in `tests/exercises.rs` check it.

<!-- not checked: copy of `ex4_reentrant` in src/solutions.rs, which `cargo test -p patterns-08-observer --features solutions` checks -->
```rust
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

pub type Handler<E> = Rc<dyn Fn(&Bus<E>, &E)>;

pub struct Bus<E> {
    handlers: RefCell<Vec<Handler<E>>>,
    queue: RefCell<VecDeque<E>>,
    dispatching: Cell<bool>,
}

impl<E> Bus<E> {
    pub fn new() -> Self {
        Bus {
            handlers: RefCell::new(Vec::new()),
            queue: RefCell::new(VecDeque::new()),
            dispatching: Cell::new(false),
        }
    }

    /// Add a handler. Safe to call during dispatch; the new handler starts
    /// receiving from the next event.
    pub fn subscribe(&self, f: impl Fn(&Bus<E>, &E) + 'static) {
        self.handlers.borrow_mut().push(Rc::new(f));
    }

    /// Queue `e`. If no dispatch is running, deliver queued events breadth-first
    /// until the queue is empty. Safe to call from inside a handler.
    pub fn emit(&self, e: E) {
        self.queue.borrow_mut().push_back(e);
        if self.dispatching.replace(true) {
            return; // an outer emit is already draining the queue
        }
        loop {
            let next = self.queue.borrow_mut().pop_front(); // borrow ends at the semicolon
            let Some(ev) = next else { break };
            let snapshot = self.handlers.borrow().clone();
            for h in snapshot {
                h(self, &ev);
            }
        }
        self.dispatching.set(false);
    }

    /// True while an `emit` is draining the queue.
    pub fn is_dispatching(&self) -> bool {
        self.dispatching.get()
    }
}

impl<E> Default for Bus<E> {
    fn default() -> Self {
        Bus::new()
    }
}
```

No borrow is held while a handler runs: the queue is borrowed only to push or pop, the handler list only to clone it. The `dispatching` flag turns nested `emit` calls into enqueues, which gives breadth-first order and bounded stack depth. Passing `&Bus` to handlers avoids the `Rc` cycle you would get if each handler captured the bus. One limitation remains: a panicking handler leaves `dispatching` set; a drop guard that clears it would fix that, which is the RAII deep dive applied here.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **The GoF shape is a shared mutable graph.** A subject cannot hold `&mut` observers while anyone else uses them. Decide who owns observers before writing code.
- **Closures are the observer interface.** `Vec<Box<dyn FnMut(&E)>>` for `&mut self` emit, `Fn` plus cells for `&self` emit.
- **`Box<dyn Trait>` means `+ 'static`.** Move state in, share it via `Rc<Cell>`, or add an explicit `+ 'a` for scoped emitters (which then hold the borrow until dropped).
- **`Rc<RefCell>` trades compile errors for panics.** "RefCell already mutably borrowed" and "RefCell already borrowed" are the signs of re-entrant notification. Snapshot the list and release borrows before calling observers.
- **`Rc` cycles leak silently.** Subjects hold `Weak`, prune on `upgrade() == None`, and someone else must own each observer.
- **Tokens tie subscriptions to scopes.** Id plus `Weak` back-pointer, `#[must_use]`, and never `let _ =`.
- **Channels remove re-entrancy entirely** at the cost of owned, `Clone`, `Send` messages and asynchronous delivery. std broadcast is one `Sender` per subscriber, pruned on `send` errors.
- **Push, collect, then notify.** Put data in the event, finish mutating before calling out, queue events raised during dispatch, or have handlers return events.

| Situation | Reach for | Why |
|---|---|---|
| One caller needs the outcome | Return value, `Vec<Event>`, iterator | No registration, no ownership puzzle |
| Progress from a function | `&mut impl FnMut(P)` parameter | Scoped, static dispatch, no allocation |
| Listeners owned by the subject | `Vec<Box<dyn FnMut(&E)>>` | Simple, ordered, state lives in captures |
| Listeners come and go | Subscription token with `Drop` | RAII unsubscribe, scope-bound lifetime |
| Observer objects shared elsewhere | `Weak<RefCell<dyn Observer>>` | Observers can die, no cycles |
| Handlers emit more events | Queue (or handlers return events) | No re-entrant borrows, breadth-first order |
| Other threads react | `mpsc`, one `Sender` per subscriber | Decoupled, prune on `send` error |
| Async fan-out of events | `tokio::sync::broadcast` | Multi-consumer, bounded, reports lag |
| Async "latest state" | `tokio::sync::watch` | Only the newest value matters |
| UI with derived state | Framework signals (Leptos etc.) | Automatic dependency tracking and cleanup |

**Quiz:** A single-threaded GUI has a document model and several panels. Panels are created and closed by the user, other code reads each panel's state, and a closed panel must stop receiving updates and be freed. Which design fits?

- **A.** Model holds `Vec<Rc<RefCell<dyn Observer>>>`, and panels hold an `Rc` to the model to pull state
- **B.** Model holds `Vec<Weak<RefCell<dyn Observer>>>`, the window that created a panel owns its `Rc`, and events push the data panels need
- **C.** Model holds `Vec<&mut dyn Observer>` for zero overhead
- **D.** One `std::sync::mpsc` channel whose receiver is shared by all panels

<details>
<summary>Answer</summary>

**B.** Model holds `Vec<Weak<RefCell<dyn Observer>>>`, the window that created a panel owns its `Rc`, and events push the data panels need

Right. Weak entries let closed panels die and get pruned, ownership stays with the window (so other code can read panels through its `Rc`), and push-style events mean panels never borrow the model during notification. A token-based callback bus would also work if panel state could live in closures.

</details>

---

Further reading: [Rust Design Patterns book](https://rust-unofficial.github.io/patterns/) · [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) · [The Book: reference cycles can leak memory](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html) · [std::rc::Weak](https://doc.rust-lang.org/std/rc/struct.Weak.html) · [std::cell::RefCell](https://doc.rust-lang.org/std/cell/struct.RefCell.html) · [std::sync::mpsc](https://doc.rust-lang.org/std/sync/mpsc/index.html) · [tokio::sync::broadcast](https://docs.rs/tokio/latest/tokio/sync/broadcast/index.html) · [tokio::sync::watch](https://docs.rs/tokio/latest/tokio/sync/watch/index.html) · [The Leptos book](https://book.leptos.dev/)

[Back to the Rust Design Patterns overview](../README.md)

[Next: Visitor](../09-visitor/README.md)
