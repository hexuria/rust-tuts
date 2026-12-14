*Rust Design Patterns · Deep dive 5 of 10*

# Strategy: traits, closures and enums

Strategy means "pass the varying part of an algorithm in from outside". In an OO language that is one interface plus a field. In Rust it is at least five different encodings (a generic parameter, a trait object, a closure, an enum, a function pointer), each with its own answer to the questions that matter: can users add their own, can it change at runtime, does it allocate, does it inline, can you name its type, can you serialize it. This page works through all five, the dyn compatibility and closure-trait rules that bite in practice, the places std already uses the pattern, and a decision table at the end. Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This lesson is the Cargo package `patterns-05-strategy` (run the commands from the repository root).

- Every runnable code block is an example in [examples/](examples/). The line under the block names it: `cargo run -p patterns-05-strategy --example <name>`. Examples with deterministic output record it in an `// expect-stdout:` header; examples that are meant to panic say `// expect: panic`.
- Every block that must fail to compile (or warn) is in [snippets/](snippets/), with the error it must produce in its first lines. For quizzes the link sits inside the answer, so it does not give the answer away.
- The exercises of section 9 are in [src/exercises.rs](src/exercises.rs): fill in the `todo!()`s and run `cargo test -p patterns-05-strategy`. Reference solutions are in [src/solutions.rs](src/solutions.rs) (`cargo test -p patterns-05-strategy --features solutions`).
- `cargo xtask check course/03-patterns/05-strategy` runs every example, compiles every snippet and runs the tests against the solutions.

**Sections:** [1 · GoF shape and five encodings](#s1) · [2 · Generic strategies](#s2) · [3 · Trait objects](#s3) · [4 · Closures](#s4) · [5 · Enums](#s5) · [6 · fn pointers](#s6) · [7 · Strategy in std](#s7) · [8 · Choosing](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## The GoF shape, then five Rust encodings

The textbook Strategy has three roles: a *Strategy* interface with one operation, several *concrete strategies* implementing it, and a *Context* that holds one strategy and delegates the varying step to it. The client picks the concrete strategy and can replace it later. Transliterated into Rust with no thought about Rust, it looks like this:

```rust
// Strategy interface
trait Discount {
    fn apply(&self, cents: u64) -> u64;
}

// Concrete strategies
struct NoDiscount;
struct Percent(u64);
struct Flat(u64);

impl Discount for NoDiscount {
    fn apply(&self, cents: u64) -> u64 { cents }
}
impl Discount for Percent {
    fn apply(&self, cents: u64) -> u64 { cents - cents * self.0 / 100 }
}
impl Discount for Flat {
    fn apply(&self, cents: u64) -> u64 { cents.saturating_sub(self.0) }
}

// Context: holds one strategy, delegates to it
struct Checkout {
    discount: Box<dyn Discount>,
}

impl Checkout {
    fn total(&self, items: &[u64]) -> u64 {
        self.discount.apply(items.iter().sum())
    }
}

fn main() {
    let items = [1200, 800];
    let mut c = Checkout { discount: Box::new(NoDiscount) };
    println!("{}", c.total(&items)); // 2000
    c.discount = Box::new(Percent(15));
    println!("{}", c.total(&items)); // 1700
    c.discount = Box::new(Flat(2500));
    println!("{}", c.total(&items)); // 0
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s01_gof_checkout`

That works, and sometimes it is exactly right. But it silently made four decisions: the set of strategies is open (anyone can implement `Discount`), the choice is made at runtime, each strategy lives on the heap, and every call goes through a vtable. Rust lets you make each of those decisions separately. Here is the same "ten percent off" in the five encodings this page covers:

```rust
#![allow(dead_code)]
trait Discount { fn apply(&self, cents: u64) -> u64; }
struct TenOff;
impl Discount for TenOff { fn apply(&self, c: u64) -> u64 { c - c / 10 } }

enum Rule { None, Percent(u64) }
impl Rule {
    fn apply(&self, c: u64) -> u64 {
        match self { Rule::None => c, Rule::Percent(p) => c - c * p / 100 }
    }
}

struct ByGeneric<D: Discount> { d: D }          // 1. compile time, open set
struct ByObject { d: Box<dyn Discount> }        // 2. runtime, open set
struct ByClosure<F: Fn(u64) -> u64> { f: F }    // 3. ad hoc code + captured config
struct ByEnum { r: Rule }                       // 4. closed set, plain data
struct ByFnPtr { f: fn(u64) -> u64 }            // 5. runtime, open, no captures

fn main() {
    let a = ByGeneric { d: TenOff };
    let b = ByObject { d: Box::new(TenOff) };
    let c = ByClosure { f: |c| c - c / 10 };
    let d = ByEnum { r: Rule::Percent(10) };
    let e = ByFnPtr { f: |c| c - c / 10 };
    println!("{} {} {} {} {}",
        a.d.apply(500), b.d.apply(500), (c.f)(500), d.r.apply(500), (e.f)(500));
    // 450 450 450 450 450
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s01_five_encodings`

Note the call syntax `(c.f)(500)`: `c.f(500)` would look for a *method* named `f`. The parentheses say "call the field".

| Encoding | Set of strategies | Swap | Cost and catch |
|---|---|---|---|
| `C<S: Strategy>` | open | compile time (changes the type) | zero cost, inlined; one copy of the code per strategy; the strategy leaks into the context's type |
| `Box<dyn Strategy>` | open | runtime | allocation plus vtable call; trait must be dyn compatible; `Send`/`'static` must be spelled out |
| `F: Fn(..)` / `Box<dyn Fn>` | open, anonymous | compile time / runtime | captures config for free; the type has no name; pick `Fn`/`FnMut`/`FnOnce` correctly |
| `enum` + `match` | closed | runtime | no allocation, `Copy`, comparable, serializable; users cannot add variants |
| `fn(T) -> U` | open | runtime | one pointer, `Copy`, usable in `const`; no captured state |

**Quiz:** A colleague "simplifies" `Flat` to plain subtraction. Same `main` as above (debug build, items sum to 2000, last strategy is `Flat(2500)`). What happens?

```rust
trait Discount { fn apply(&self, cents: u64) -> u64; }
struct Percent(u64);
struct Flat(u64);
impl Discount for Percent {
    fn apply(&self, cents: u64) -> u64 { cents - cents * self.0 / 100 }
}
impl Discount for Flat {
    fn apply(&self, cents: u64) -> u64 { cents - self.0 }
}
struct Checkout { discount: Box<dyn Discount> }
impl Checkout {
    fn total(&self, items: &[u64]) -> u64 { self.discount.apply(items.iter().sum()) }
}
fn main() {
    let items = [1200, 800];
    let mut c = Checkout { discount: Box::new(Percent(15)) };
    println!("{}", c.total(&items));
    c.discount = Box::new(Flat(2500));
    println!("{}", c.total(&items));
}
```

- **A.** Prints 1700 then 0
- **B.** Prints 1700, then panics with "attempt to subtract with overflow"
- **C.** Prints 1700 then 18446744073709551116
- **D.** Compile error: the compiler can see the subtraction may underflow

<details>
<summary>Answer</summary>

**B.** Prints 1700, then panics with "attempt to subtract with overflow"

Right. Debug builds check integer overflow, so `2000 - 2500` on `u64` panics. A release build would wrap to a huge number instead (unless `overflow-checks` is on). Strategies that do arithmetic on money should say which behaviour they want: `saturating_sub`, `checked_sub`, or a signed type.

▶ Run: `cargo run -p patterns-05-strategy --example quiz_s01_flat_underflow`

</details>

<a id="s2"></a>

## Generic strategies: static dispatch, defaults, zero-sized types

Make the context generic over the strategy and you get the C++ "policy-based design" flavour of Strategy. The compiler stamps out one copy of `Checkout<D>` per concrete `D` (monomorphization), so every call to `apply` is a direct call that can be inlined. `Checkout<NoDiscount>::total` compiles to "sum the items", with no trace of the strategy left.

```rust
use std::mem::size_of;

trait Discount {
    fn apply(&self, cents: u64) -> u64;
}

struct NoDiscount;
struct Percent(u64);

impl Discount for NoDiscount {
    fn apply(&self, c: u64) -> u64 { c }
}
impl Discount for Percent {
    fn apply(&self, c: u64) -> u64 { c - c * self.0 / 100 }
}

// Forwarding impl: a boxed strategy is itself a strategy.
impl<D: Discount + ?Sized> Discount for Box<D> {
    fn apply(&self, c: u64) -> u64 { (**self).apply(c) }
}

struct Checkout<D: Discount> {
    items: Vec<u64>,
    discount: D,
}

impl<D: Discount> Checkout<D> {
    fn new(discount: D) -> Self { Checkout { items: Vec::new(), discount } }
    fn add(&mut self, cents: u64) -> &mut Self { self.items.push(cents); self }
    fn total(&self) -> u64 { self.discount.apply(self.items.iter().sum()) }
}

fn main() {
    let mut a = Checkout::new(NoDiscount);
    a.add(1200).add(800);
    let mut b = Checkout::new(Percent(25));
    b.add(1200).add(800);
    // Generic context, runtime-chosen strategy: works thanks to the Box impl.
    let chosen: Box<dyn Discount> = if b.total() > 1000 { Box::new(Percent(10)) } else { Box::new(NoDiscount) };
    let mut c = Checkout::new(chosen);
    c.add(2000);
    println!("{} {} {}", a.total(), b.total(), c.total()); // 2000 1500 1800
    println!("{}", size_of::<NoDiscount>());                // 0
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s02_generic_checkout`

Three things to take from this block:

- **Zero-sized strategies are free.** `NoDiscount` has no fields, so `size_of` is 0 and the `discount` field costs nothing in `Checkout<NoDiscount>`. Stateless strategies should be unit structs.
- **The forwarding impl** `impl<D: Discount + ?Sized> Discount for Box<D>` lets callers who need runtime choice pass a `Box<dyn Discount>` into your generic context. Generic APIs with this impl serve both camps; std does the same (`Box<I>` is an `Iterator` when `I` is, `&mut W` is `Write` when `W` is). Add impls for `&D` and `Arc<D>` the same way when useful.
- **The strategy is part of the type.** `Checkout<NoDiscount>` and `Checkout<Percent>` are unrelated types. You cannot store both in one `Vec`, and you cannot reassign one to the other:

```rust
struct NoDiscount;
struct Percent(u64);
struct Checkout<D> { discount: D }

fn main() {
    let mut c = Checkout { discount: NoDiscount };
    c = Checkout { discount: Percent(10) };
    let _ = c.discount;
}
```

▶ Must fail with E0308: [snippets/s02_strategy_in_type.rs](snippets/s02_strategy_in_type.rs)

```text
error[E0308]: mismatched types
 --> src/main.rs:7:30
  |
7 |     c = Checkout { discount: Percent(10) };
  |                              ^^^^^^^^^^^ expected `NoDiscount`, found `Percent`
```

If a value really needs to change strategy, consume it and return a new type (`fn with_discount<D2>(self, d: D2) -> Checkout<D2>`), which is the trick from the [Typestate](../03-typestate/README.md) deep dive, or switch to a trait object or enum.

### Type-level strategies: no value at all

When the strategy has no configuration, its methods do not need `self`. The strategy is then chosen purely by a type parameter and carried with `PhantomData`:

```rust
use std::marker::PhantomData;

trait Rounding {
    // Round a value in ten-thousandths of a cent to whole cents.
    fn round(x: u64) -> u64;
}
struct Up;
struct Down;
impl Rounding for Up { fn round(x: u64) -> u64 { x.div_ceil(10_000) } }
impl Rounding for Down { fn round(x: u64) -> u64 { x / 10_000 } }

struct Tax<R: Rounding> {
    basis_points: u64, // 1 bp = 0.01 %
    _rounding: PhantomData<R>,
}

impl<R: Rounding> Tax<R> {
    fn new(basis_points: u64) -> Self { Tax { basis_points, _rounding: PhantomData } }
    fn on(&self, cents: u64) -> u64 { R::round(cents * self.basis_points) }
}

fn main() {
    let up = Tax::<Up>::new(825);     // 8.25 %
    let down = Tax::<Down>::new(825);
    println!("{} {}", up.on(999), down.on(999)); // 83 82
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s02_type_level_rounding`

### Default type parameters

Generic strategies make every user spell out a type. A default type parameter picks the common case: `struct Cache<E = Lru>` means a bare `Cache` in type position is `Cache<Lru>`. std's `HashMap<K, V, S = RandomState>` is the best-known example (section 7).

```rust
trait Evict {
    // entries are (key, inserted_at, last_used); return the index to drop
    fn victim(&self, entries: &[(u32, u64, u64)]) -> usize;
}

struct Lru;
struct Fifo;

impl Evict for Lru {
    fn victim(&self, e: &[(u32, u64, u64)]) -> usize {
        (0..e.len()).min_by_key(|&i| e[i].2).unwrap()
    }
}
impl Evict for Fifo {
    fn victim(&self, e: &[(u32, u64, u64)]) -> usize {
        (0..e.len()).min_by_key(|&i| e[i].1).unwrap()
    }
}

struct Cache<E = Lru> {
    cap: usize,
    clock: u64,
    entries: Vec<(u32, u64, u64)>,
    evict: E,
}

impl Cache {
    // `impl Cache` is `impl Cache<Lru>`: the default fills the gap.
    fn new(cap: usize) -> Self { Cache::with_evict(cap, Lru) }
}

impl<E: Evict> Cache<E> {
    fn with_evict(cap: usize, evict: E) -> Self {
        Cache { cap, clock: 0, entries: Vec::new(), evict }
    }
    fn get(&mut self, key: u32) -> bool {
        self.clock += 1;
        match self.entries.iter_mut().find(|e| e.0 == key) {
            Some(e) => { e.2 = self.clock; true }
            None => false,
        }
    }
    fn put(&mut self, key: u32) {
        if self.get(key) { return; }
        if self.entries.len() == self.cap {
            let i = self.evict.victim(&self.entries);
            self.entries.swap_remove(i);
        }
        self.entries.push((key, self.clock, self.clock));
    }
    fn keys(&self) -> Vec<u32> {
        let mut k: Vec<u32> = self.entries.iter().map(|e| e.0).collect();
        k.sort();
        k
    }
}

fn warm(c: &mut Cache) { c.put(42); } // `Cache` here means Cache<Lru>

fn main() {
    let mut lru = Cache::new(2);
    let mut fifo = Cache::with_evict(2, Fifo);
    lru.put(1); lru.put(2); lru.get(1); lru.put(3);
    fifo.put(1); fifo.put(2); fifo.get(1); fifo.put(3);
    println!("lru keeps {:?}, fifo keeps {:?}", lru.keys(), fifo.keys());
    // lru keeps [1, 3], fifo keeps [2, 3]
    warm(&mut lru);
    println!("{:?}", lru.keys()); // [3, 42]
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s02_default_type_param`

> Defaults apply where a *type* is written (`Cache`, `impl Cache`, `fn warm(c: &mut Cache)`). They do not steer type inference in expressions. That is why std puts `HashMap::new` in `impl<K, V> HashMap<K, V, RandomState>` rather than in the generic impl, and why the cache above defines `new` in `impl Cache`. The next quiz shows what happens otherwise.

**Quiz:** Same `Evict` and `Lru` as above, but `new` moved into the generic impl. What happens?

```rust
trait Evict { fn victim(&self, last_used: &[u64]) -> usize; }
#[derive(Default)]
struct Lru;
impl Evict for Lru {
    fn victim(&self, last_used: &[u64]) -> usize {
        (0..last_used.len()).min_by_key(|&i| last_used[i]).unwrap()
    }
}
struct Cache<E = Lru> { evict: E }
impl<E: Evict + Default> Cache<E> {
    fn new() -> Self { Cache { evict: E::default() } }
    fn victim(&self, last_used: &[u64]) -> usize { self.evict.victim(last_used) }
}
fn main() {
    let c = Cache::new();
    println!("{}", c.victim(&[3, 1, 2]));
}
```

- **A.** Prints 1: the default `E = Lru` is used
- **B.** error[E0283]: type annotations needed
- **C.** error[E0107]: missing generics for struct `Cache`

<details>
<summary>Answer</summary>

**B.** error[E0283]: type annotations needed

Right. In the expression `Cache::new()` the parameter `E` is an inference variable, and type parameter defaults are not used as an inference fallback. Nothing else constrains `E`, so rustc asks for annotations (and helpfully adds "the trait `Evict` is implemented for `Lru`"). Writing `let c: Cache = Cache::new();` fixes it, because now the default applies in type position. Better: define `new` in `impl Cache`.

▶ Must fail with E0283: [snippets/quiz_s02_default_not_inferred.rs](snippets/quiz_s02_default_not_inferred.rs)

</details>

**Quiz:** On a 64-bit target, what does this print?

```rust
#![allow(dead_code)]
use std::mem::size_of;
trait Discount { fn apply(&self, c: u64) -> u64; }
struct NoDiscount;
struct Percent(u64);
impl Discount for NoDiscount { fn apply(&self, c: u64) -> u64 { c } }
impl Discount for Percent { fn apply(&self, c: u64) -> u64 { c - c * self.0 / 100 } }
impl<D: Discount + ?Sized> Discount for Box<D> {
    fn apply(&self, c: u64) -> u64 { (**self).apply(c) }
}
struct Checkout<D: Discount> { items: Vec<u64>, discount: D }
fn main() {
    println!("{} {} {}",
        size_of::<Checkout<NoDiscount>>(),
        size_of::<Checkout<Percent>>(),
        size_of::<Checkout<Box<dyn Discount>>>());
}
```

- **A.** 32 32 32
- **B.** 24 32 40
- **C.** 25 32 32
- **D.** 24 32 32

<details>
<summary>Answer</summary>

**B.** 24 32 40

Right. A `Vec` is 24 bytes (pointer, capacity, length). `NoDiscount` adds nothing, `Percent` adds its `u64`, and `Box<dyn Discount>` is a fat pointer (data pointer plus vtable pointer), 16 bytes.

▶ Run: `cargo run -p patterns-05-strategy --example quiz_s02_context_sizes`

</details>

<a id="s3"></a>

## Trait-object strategies: runtime choice, open set

When the strategy is picked from a config file, a CLI flag or a plugin registry, its concrete type is not known at compile time. That is what `Box<dyn Strategy>` is for. It also gives you heterogeneous collections: a pipeline of different strategies in one `Vec`.

```rust
trait Discount {
    fn name(&self) -> String;
    fn apply(&self, cents: u64) -> u64;
}

struct Percent(u64);
struct Flat(u64);

impl Discount for Percent {
    fn name(&self) -> String { format!("{}% off", self.0) }
    fn apply(&self, c: u64) -> u64 { c - c * self.0 / 100 }
}
impl Discount for Flat {
    fn name(&self) -> String { format!("{} off", self.0) }
    fn apply(&self, c: u64) -> u64 { c.saturating_sub(self.0) }
}

// The factory is where the runtime decision lives.
fn from_config(s: &str) -> Option<Box<dyn Discount>> {
    let (kind, arg) = s.split_once(':')?;
    let n: u64 = arg.parse().ok()?;
    match kind {
        "percent" if n <= 100 => Some(Box::new(Percent(n))),
        "flat" => Some(Box::new(Flat(n))),
        _ => None,
    }
}

fn main() {
    let config = ["percent:10", "flat:150", "bogus:1", "percent:250"];
    let chain: Vec<Box<dyn Discount>> = config.iter().filter_map(|s| from_config(s)).collect();
    let mut total = 2000;
    for d in &chain {
        total = d.apply(total);
        println!("{:>8} -> {total}", d.name());
    }
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s03_runtime_factory`

```text
 10% off -> 1800
 150 off -> 1650
```

Each arm of the factory returns `Some(Box::new(..))` of a different concrete type; the declared return type makes each one coerce to `Box<dyn Discount>`. Notice the factory is the only place that knows the concrete types. Code after it sees only the trait.

### dyn compatibility: the rules that bite strategies

A trait can be used as `dyn Trait` only if the compiler can build a vtable for it (this used to be called "object safety"; the Reference now says "dyn compatible"). Two rules hit strategy traits all the time. The first: **no generic methods**, because a vtable has one slot per method, not one per instantiation.

```rust
trait Discount {
    // "Accept any collection of prices" looks friendly...
    fn apply_all<I: IntoIterator<Item = u64>>(&self, prices: I) -> u64;
}
struct Half;
impl Discount for Half {
    fn apply_all<I: IntoIterator<Item = u64>>(&self, prices: I) -> u64 {
        prices.into_iter().sum::<u64>() / 2
    }
}
fn main() {
    let d: Box<dyn Discount> = Box::new(Half);
    println!("{}", d.apply_all(vec![10, 20]));
}
```

▶ Must fail with E0038: [snippets/s03_generic_method_not_dyn.rs](snippets/s03_generic_method_not_dyn.rs)

```text
error[E0038]: the trait `Discount` is not dyn compatible
  --> src/main.rs:12:20
   |
12 |     let d: Box<dyn Discount> = Box::new(Half);
   |                    ^^^^^^^^ `Discount` is not dyn compatible
   |
note: for a trait to be dyn compatible it needs to allow building a vtable
      for more information, visit <https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility>
  --> src/main.rs:3:8
   |
 1 | trait Discount {
   |       -------- this trait is not dyn compatible...
 2 |     // "Accept any collection of prices" looks friendly...
 3 |     fn apply_all<I: IntoIterator<Item = u64>>(&self, prices: I) -> u64;
   |        ^^^^^^^^^ ...because method `apply_all` has generic type parameters
   = help: consider moving `apply_all` to another trait
   = help: only type `Half` implements `Discount`; consider using it directly instead.
```

Fixes, in order of preference: take a concrete type (`&[u64]`), take a trait object (`&mut dyn Iterator<Item = u64>`), or keep the generic method but add `where Self: Sized` to it. That last one removes the method from the vtable: the trait becomes dyn compatible, and the method simply cannot be called on a `dyn Discount`. It is the right tool for convenience methods that wrap a dyn-compatible core method.

```rust
trait Discount {
    fn apply(&self, cents: u64) -> u64;

    // Generic convenience, excluded from the vtable.
    fn apply_all<I: IntoIterator<Item = u64>>(&self, prices: I) -> u64
    where
        Self: Sized,
    {
        self.apply(prices.into_iter().sum())
    }
}

struct Half;
impl Discount for Half {
    fn apply(&self, c: u64) -> u64 { c / 2 }
}

fn main() {
    println!("{}", Half.apply_all([10, 20, 30]));   // 30
    let d: Box<dyn Discount> = Box::new(Half);
    println!("{}", d.apply(60));                    // 30
    // d.apply_all([1, 2]) would not compile: Self = dyn Discount is not Sized.
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s03_where_self_sized`

The second rule: **no `Self` by value in signatures** (returns or arguments), and no `Sized` supertrait. A `dyn Discount` does not know which concrete type `Self` is, so `fn clone(&self) -> Self` has no meaningful vtable entry. This is why `trait Discount: Clone` kills dyn use (next quiz) and why cloneable strategy objects need the `clone_box` pattern from exercise 3.

**Quiz:** You want to clone a strategy chain, so you add `Clone` as a supertrait. What happens?

```rust
trait Discount: Clone {
    fn apply(&self, c: u64) -> u64;
}
#[derive(Clone)]
struct Half;
impl Discount for Half { fn apply(&self, c: u64) -> u64 { c / 2 } }
fn main() {
    let chain: Vec<Box<dyn Discount>> = vec![Box::new(Half)];
    let copy = chain.clone();
    println!("{}", copy.len());
}
```

- **A.** Prints 1: `Vec<Box<T>>` is `Clone` when `T: Clone`
- **B.** error[E0038]: the trait `Discount` is not dyn compatible
- **C.** error[E0277]: the trait bound `dyn Discount: Clone` is not satisfied, but the trait itself is fine

<details>
<summary>Answer</summary>

**B.** error[E0038]: the trait `Discount` is not dyn compatible

Right. `Clone: Sized`, so a trait with `Clone` as a supertrait requires `Self: Sized`, and rustc says so: "...because it requires `Self: Sized`". The fix is a dyn-compatible method `fn clone_box(&self) -> Box<dyn Discount>` plus `impl Clone for Box<dyn Discount>`; exercise 3 builds it.

▶ Must fail with E0038: [snippets/quiz_s03_clone_supertrait.rs](snippets/quiz_s03_clone_supertrait.rs)

</details>

### What a trait-object strategy costs

- **Allocation:** once per strategy object, not per call. If the context can borrow, `&dyn Discount` needs no allocation at all.
- **Calls:** load the vtable slot, indirect call. The real cost is usually the lost inlining: the optimizer cannot see through the call into a tight loop. For a strategy called once per HTTP request this is noise; for one called per pixel or per byte it is not.
- **Auto traits and lifetimes are not inferred.** `Box<dyn Discount>` means `Box<dyn Discount + 'static>` and is *not* `Send` or `Sync`. If the context crosses threads or lives in an async task, write `Box<dyn Discount + Send + Sync>` or `Arc<dyn Discount + Send + Sync>`. Shared, thread-safe strategy objects behind `Arc` are common in server code (tower's `BoxService` and `BoxCloneService` are boxed versions of its `Service` trait for the same reason: naming and storing a type-erased service).

**Quiz:** What happens?

```rust
trait Discount { fn apply(&self, c: u64) -> u64; }
struct Percent(u64);
impl Discount for Percent { fn apply(&self, c: u64) -> u64 { c - c * self.0 / 100 } }
struct Checkout { discount: Box<dyn Discount> }
fn main() {
    let c = Checkout { discount: Box::new(Percent(10)) };
    let h = std::thread::spawn(move || c.discount.apply(1000));
    println!("{}", h.join().unwrap());
}
```

- **A.** Prints 900: `Percent` is `Send`, and the compiler sees that
- **B.** error[E0277]: `dyn Discount` cannot be sent between threads safely
- **C.** error[E0597]: `c` does not live long enough

<details>
<summary>Answer</summary>

**B.** error[E0277]: `dyn Discount` cannot be sent between threads safely

Right. Once the value is erased to `dyn Discount`, the compiler only knows what the type says, and `dyn Discount` promises nothing about `Send`. Declare the field as `Box<dyn Discount + Send>` (and `+ Sync` if shared by reference), which also forces every strategy you box into it to be thread-safe.

▶ Must fail with E0277: [snippets/quiz_s03_dyn_not_send.rs](snippets/quiz_s03_dyn_not_send.rs)

</details>

<a id="s4"></a>

## Closures as strategies

Most strategy interfaces have one method. A one-method interface is a function type, and in Rust function types with state are closures. Taking `F: Fn(..)` instead of defining a trait means callers write the strategy inline, and any configuration it needs is *captured* rather than stored in a hand-written struct.

```rust
struct Retry<B: Fn(u32) -> u64> {
    max_attempts: u32,
    backoff: B, // attempt number -> wait in ms
}

impl<B: Fn(u32) -> u64> Retry<B> {
    fn new(max_attempts: u32, backoff: B) -> Self { Retry { max_attempts, backoff } }

    // Returns the result and the waits it would have slept.
    fn run<T, E>(&self, mut op: impl FnMut(u32) -> Result<T, E>) -> (Result<T, E>, Vec<u64>) {
        let mut waits = Vec::new();
        let mut attempt = 0;
        loop {
            match op(attempt) {
                Ok(v) => return (Ok(v), waits),
                Err(e) if attempt + 1 >= self.max_attempts => return (Err(e), waits),
                Err(_) => {
                    waits.push((self.backoff)(attempt));
                    attempt += 1;
                }
            }
        }
    }
}

// A strategy factory: captures its configuration, returns an unnameable closure.
fn exponential(base_ms: u64, cap_ms: u64) -> impl Fn(u32) -> u64 {
    move |n| (base_ms << n).min(cap_ms)
}

fn main() {
    let fixed = Retry::new(4, |_| 250);
    let expo = Retry::new(5, exponential(100, 1000));
    let flaky = |n: u32| if n < 3 { Err("busy") } else { Ok(n) };
    println!("{:?}", fixed.run(flaky));
    println!("{:?}", expo.run(|_| Err::<(), _>("down")));
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s04_retry_closures`

```text
(Ok(3), [250, 250, 250])
(Err("down"), [100, 200, 400, 800])
```

Two strategies appear here: `backoff` is a stored strategy (part of the context), and `op` is a per-call strategy passed to a method, the way `Iterator::map` takes one. Both are generic, so both inline.

### Which closure trait?

| Bound | The strategy may | Consequence for the context |
|---|---|---|
| `Fn` | read captured state | callable through `&self`; shareable; with `Sync` captures, callable from many threads. The default for stored strategies. |
| `FnMut` | mutate captured state (counters, RNG, caches) | the context needs `&mut self` to call it; fine for per-call strategies like `op` above. |
| `FnOnce` | consume captured state | callable once. Right for one-shot hooks (`unwrap_or_else`, `thread::spawn`), wrong for a strategy called repeatedly. |

Choose the *weakest requirement on the caller* that your context can live with. `FnMut` accepts more closures than `Fn` (every `Fn` is also `FnMut`), but forces `&mut` on you. For a strategy stored in a struct and used through `&self`, that usually means `Fn`.

**Quiz:** What happens?

```rust
struct Runner<F: Fn() -> u32> { f: F }
impl<F: Fn() -> u32> Runner<F> {
    fn run(&self) -> u32 { (self.f)() }
}
fn main() {
    let mut n = 0;
    let counter = || { n += 1; n };
    let r = Runner { f: counter };
    println!("{} {}", r.run(), r.run());
}
```

- **A.** Prints `1 2`
- **B.** Prints `1 1`: each call sees a fresh copy of `n`
- **C.** error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`

<details>
<summary>Answer</summary>

**C.** error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`

Right. The closure mutates `n`, so it is only `FnMut`, and the `Fn` bound on `Runner` rejects it ("closure is `FnMut` because it mutates the variable `n` here"). To accept it, bound `F: FnMut() -> u32` and make `run` take `&mut self`; then it prints `1 2`.

▶ Must fail with E0525: [snippets/quiz_s04_fnmut_vs_fn.rs](snippets/quiz_s04_fnmut_vs_fn.rs)

</details>

### The unnameable type problem

Every closure has its own anonymous type. That is fine in a function signature (`impl Fn` in argument or return position) but you cannot write it in a field:

```rust
struct Service {
    backoff: impl Fn(u32) -> u64,
}
fn main() {}
```

▶ Must fail with E0562: [snippets/s04_impl_trait_field.rs](snippets/s04_impl_trait_field.rs)

```text
error[E0562]: `impl Trait` is not allowed in field types
 --> src/main.rs:2:14
  |
2 |     backoff: impl Fn(u32) -> u64,
  |              ^^^^^^^^^^^^^^^^^^^
  |
  = note: `impl Trait` is only allowed in arguments and return types of functions and methods
```

Your options, from cheapest to most flexible:

1. **Make the struct generic** (`Retry<B>` above). Zero cost, but the parameter spreads to everything that holds a `Retry`, and you cannot store two retries with different closures in one collection. Constructors can still hide the type: `fn exponential_retry(n: u32) -> Retry<impl Fn(u32) -> u64>` compiles fine.
2. **Use a function pointer** if the closure captures nothing (section 6).
3. **Box it**: `Box<dyn Fn(u32) -> u64 + Send + Sync>`, or `Arc<..>` to share and clone cheaply. One allocation, dynamic call, and the struct has a plain name.

(Naming the type through `type Backoff = impl Fn(u32) -> u64;` is the unstable `type_alias_impl_trait` feature; it is not available on stable 1.97.)

Boxing comes with the same `'static` default as any trait object, which is easy to trip over when the closure borrows local configuration:

```rust
struct Checkout {
    discount: Box<dyn Fn(u64) -> u64>,
}
fn main() {
    let vip_ids = vec![7u32, 9];
    let c = Checkout {
        discount: Box::new(|p| if vip_ids.contains(&7) { p * 9 / 10 } else { p }),
    };
    println!("{}", (c.discount)(1000));
}
```

▶ Must fail with E0597: [snippets/s04_boxed_closure_static.rs](snippets/s04_boxed_closure_static.rs)

```text
error[E0597]: `vip_ids` does not live long enough
...
  = note: due to object lifetime defaults, `Box<dyn Fn(u64) -> u64>` actually means `Box<(dyn Fn(u64) -> u64 + 'static)>`
```

Either move the data in (`move |p| ...`, the closure then owns `vip_ids`) or let the context borrow: `struct Checkout<'a> { discount: Box<dyn Fn(u64) -> u64 + 'a> }`. Owning is almost always simpler for a stored strategy.

**Quiz:** A backoff strategy captures its base delay. What does this print?

```rust
fn main() {
    let mut base: u64 = 100;
    let backoff = move |n: u32| base << n;
    base = 1000;
    println!("{} {}", backoff(1), base);
}
```

- **A.** `200 1000`
- **B.** `2000 1000`
- **C.** Compile error: `base` was moved into the closure

<details>
<summary>Answer</summary>

**A.** `200 1000`

Right. `move` copies the `u64` into the closure when it is created. The closure holds a snapshot of the configuration; later changes to the outer variable do not reach it. That is usually what you want from a strategy: its config is fixed at construction.

▶ Run: `cargo run -p patterns-05-strategy --example quiz_s04_move_snapshot`

</details>

<a id="s5"></a>

## Enum strategies: the closed set

If you, not your users, define every strategy, you do not need dynamic dispatch or generics at all. An enum lists the strategies, a `match` implements them, and the strategy becomes plain data: `Copy`, comparable, hashable, printable, storable in a config file, sendable over the wire. No allocation, no vtable, no type parameter spreading through your structs.

```rust
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Discount {
    None,
    Percent(u8),
    Flat(u64),
    CheapestFree { min_items: u8 },
}

impl Discount {
    fn apply(self, items: &[u64]) -> u64 {
        let sum: u64 = items.iter().sum();
        match self {
            Discount::None => sum,
            Discount::Percent(p) => sum - sum * u64::from(p) / 100,
            Discount::Flat(f) => sum.saturating_sub(f),
            Discount::CheapestFree { min_items } if items.len() >= usize::from(min_items) => {
                sum - items.iter().copied().min().unwrap_or(0)
            }
            Discount::CheapestFree { .. } => sum,
        }
    }
}

// Config format: "none", "percent:10", "flat:500", "cheapest-free:3"
impl FromStr for Discount {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let (kind, arg) = s.split_once(':').unwrap_or((s, ""));
        let num = |a: &str| a.parse::<u64>().map_err(|e| format!("{s}: {e}"));
        match kind {
            "none" => Ok(Discount::None),
            "percent" => match num(arg)? {
                p @ 0..=100 => Ok(Discount::Percent(p as u8)),
                _ => Err(format!("{s}: over 100")),
            },
            "flat" => Ok(Discount::Flat(num(arg)?)),
            "cheapest-free" => Ok(Discount::CheapestFree { min_items: num(arg)?.min(255) as u8 }),
            other => Err(format!("unknown discount {other:?}")),
        }
    }
}

impl fmt::Display for Discount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Discount::None => write!(f, "none"),
            Discount::Percent(p) => write!(f, "percent:{p}"),
            Discount::Flat(c) => write!(f, "flat:{c}"),
            Discount::CheapestFree { min_items } => write!(f, "cheapest-free:{min_items}"),
        }
    }
}

fn main() {
    let items = [1200, 800, 300];
    for s in ["none", "percent:10", "flat:500", "cheapest-free:3", "percent:150", "bogo"] {
        match s.parse::<Discount>() {
            Ok(d) => {
                assert_eq!(d.to_string().parse::<Discount>(), Ok(d)); // round trip
                println!("{:<16} {}", d.to_string(), d.apply(&items));
            }
            Err(e) => println!("error: {e}"),
        }
    }
    println!("{}", std::mem::size_of::<Discount>());
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s05_enum_discount`

```text
none             2300
percent:10       2070
flat:500         1800
cheapest-free:3  2000
error: percent:150: over 100
error: unknown discount "bogo"
16
```

The whole strategy is 16 bytes (a tag plus the largest payload), lives inline in the struct that holds it, and the `assert_eq!` on the round trip only works because enum strategies get `PartialEq` for free. With serde, `#[derive(Serialize, Deserialize)]` is all it takes to read strategies from JSON or TOML; by default variants are externally tagged, so `Discount::Percent(10)` is `{"Percent":10}` in JSON and `Discount::None` is `"None"`. Try doing that with a `Box<dyn Discount>`: you would end up writing this enum anyway, as the factory.

### Closed is a feature until it is not

Adding a variant breaks every exhaustive `match` on the enum. Inside an application that is exactly what you want: the compiler hands you the list of places to update.

**Quiz:** You add `Bogo` to the enum. A `match` elsewhere was not updated. What happens?

```rust
#[derive(Clone, Copy)]
enum Discount { None, Percent(u8), Flat(u64), Bogo }

fn label(d: Discount) -> &'static str {
    match d {
        Discount::None => "full price",
        Discount::Percent(_) => "percent off",
        Discount::Flat(_) => "money off",
    }
}

fn main() {
    println!("{}", label(Discount::Bogo));
}
```

- **A.** It compiles; the call panics at runtime with "unreachable"
- **B.** error[E0004]: non-exhaustive patterns: `Discount::Bogo` not covered
- **C.** It compiles with a warning, and `label` returns the first arm

<details>
<summary>Answer</summary>

**B.** error[E0004]: non-exhaustive patterns: `Discount::Bogo` not covered

Right. Exhaustiveness checking turns "I added a strategy" into a compile-time checklist. This is the main reason to avoid a catch-all `_ =>` arm in matches over your own strategy enums: it would silently swallow the new variant.

▶ Must fail with E0004: [snippets/quiz_s05_new_variant.rs](snippets/quiz_s05_new_variant.rs)

</details>

In a library the same property cuts the other way. Your users cannot add a strategy at all, and if they match on your enum, every new variant you add is a breaking change for them. `#[non_exhaustive]` fixes the second problem (downstream crates must write a `_` arm, so you can add variants in a minor release). Nothing fixes the first: if users need their own strategies, the enum is the wrong tool, or it needs an escape hatch such as a `Custom(Arc<dyn Fn(u64) -> u64 + Send + Sync>)` variant. The escape hatch costs you the derives: a `dyn Fn` has no `Debug`, `PartialEq`, `Copy` or serde support, so you write those by hand or give them up (exercise 4).

**Quiz:** Same crate, enum marked `#[non_exhaustive]`, match without a wildcard. What happens?

```rust
#![allow(dead_code)]
#[non_exhaustive]
#[derive(Debug)]
pub enum Discount { None, Percent(u8) }

pub fn label(d: &Discount) -> &'static str {
    match d {
        Discount::None => "full",
        Discount::Percent(_) => "off",
    }
}

fn main() {
    println!("{}", label(&Discount::Percent(5)));
}
```

- **A.** error[E0004]: a `#[non_exhaustive]` enum always needs a `_` arm
- **B.** Prints `off`
- **C.** Compiles with a warning asking for a wildcard arm, then prints `off`

<details>
<summary>Answer</summary>

**B.** Prints `off`

Right. `#[non_exhaustive]` only affects *other* crates. Inside the defining crate the enum is matched exhaustively as usual, which is what lets you keep the compile-time checklist for your own code while downstream users are forced to handle "something new".

▶ Run: `cargo run -p patterns-05-strategy --example quiz_s05_non_exhaustive_same_crate`

</details>

<a id="s6"></a>

## Function pointers: the humble strategy

`fn(u64) -> u64` is a concrete, nameable, `Copy`, `'static`, `Send + Sync` type, one pointer wide. Named functions coerce to it, and so do closures *that capture nothing*. It is open (anyone can write a function) and swappable at runtime, with none of `Box<dyn Fn>`'s allocation or lifetime defaults. It even works in `const`:

```rust
fn none(c: u64) -> u64 { c }
fn staff(c: u64) -> u64 { c - c * 30 / 100 }
fn student(c: u64) -> u64 { c - c / 10 }

// A const table of strategies: no allocation, no lazy initialization.
const RULES: &[(&str, fn(u64) -> u64)] = &[
    ("none", none),
    ("staff", staff),
    ("student", student),
    ("loyal", |c| c.saturating_sub(500)), // non-capturing closure coerces
];

fn lookup(name: &str) -> fn(u64) -> u64 {
    RULES.iter().find(|(n, _)| *n == name).map(|&(_, f)| f).unwrap_or(none)
}

#[derive(Clone, Copy)]
struct Price {
    base: u64,
    rule: fn(u64) -> u64, // no type parameter, still Copy
}

fn main() {
    for who in ["staff", "loyal", "nobody"] {
        let p = Price { base: 2000, rule: lookup(who) };
        println!("{who}: {}", (p.rule)(p.base));
    }
    // fn items and fn pointers implement the Fn traits, so they fit closure APIs:
    let totals: Vec<u64> = vec![1000, 2000].into_iter().map(student).collect();
    println!("{totals:?}");
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s06_fn_pointer_table`

```text
staff: 1400
loyal: 1500
nobody: 2000
[900, 1800]
```

The coercion stops the moment the closure captures something, because a plain code pointer has nowhere to keep the captured value:

```rust
fn main() {
    let rate = 10;
    let f: fn(u64) -> u64 = |c| c - c * rate / 100;
    println!("{}", f(2000));
}
```

▶ Must fail with E0308: [snippets/s06_capturing_closure_no_coerce.rs](snippets/s06_capturing_closure_no_coerce.rs)

```text
error[E0308]: mismatched types
 --> src/main.rs:3:29
  |
3 |     let f: fn(u64) -> u64 = |c| c - c * rate / 100;
  |            --------------   ^^^^^^^^^^^^^^^^^^^^^^ expected fn pointer, found closure
  |            |
  |            expected due to this
  |
  = note: expected fn pointer `fn(u64) -> u64`
                found closure `{closure@src/main.rs:3:29: 3:32}`
note: closures can only be coerced to `fn` types if they do not capture any variables
 --> src/main.rs:3:41
  |
3 |     let f: fn(u64) -> u64 = |c| c - c * rate / 100;
  |                                         ^^^^ `rate` captured here
```

### Sizes, and what each one costs to call

```rust
use std::mem::{size_of, size_of_val};

fn double(x: i32) -> i32 { x * 2 }

fn main() {
    let k = 3i64;
    let item = double;                    // fn item: unique zero-sized type
    let ptr: fn(i32) -> i32 = double;     // fn pointer: one word
    let plain = |x: i32| x + 1;           // closure, no captures
    let capt = move |x: i64| x + k;       // closure capturing an i64
    let boxed: Box<dyn Fn(i32) -> i32> = Box::new(plain);
    println!("{} {} {} {} {} {}",
        size_of_val(&item), size_of_val(&ptr), size_of::<Option<fn(i32) -> i32>>(),
        size_of_val(&plain), size_of_val(&capt), size_of_val(&boxed));
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s06_sizes`

```text
0 8 8 0 8 16
```

A fn *item* (`double` before coercion) is a zero-sized type unique to that function, exactly like a non-capturing closure. Generic code called with it is monomorphized and inlined. Once coerced to a fn *pointer*, calls are indirect, like a vtable call without the vtable. `Option<fn(..)>` is still one word because fn pointers are never null.

Prefer fn pointers when the strategy is stateless and you want a nameable, `Copy` field without a type parameter: dispatch tables, `const` registries, plain-data structs, and C callbacks (`extern "C" fn`, the only kind of strategy C can call). Prefer closures when the strategy needs configuration or when inlining matters.

**Quiz:** Two strategies in one `Vec`, no `Box`. What happens?

```rust
fn main() {
    let v = vec![|x: i32| x + 1, |x: i32| x * 2];
    println!("{}", v[1](5));
}
```

- **A.** error[E0308]: no two closures, even if identical, have the same type
- **B.** Prints `10`
- **C.** Prints `6`

<details>
<summary>Answer</summary>

**B.** Prints `10`

Right. Neither closure captures anything, so when the compiler needs one common type for the vector elements, it coerces both to the fn pointer type `fn(i32) -> i32`. Add a captured variable (for example `move |x: i32| x + k`) and you get exactly the E0308 "no two closures, even if identical, have the same type" error, with a hint to box them.

▶ Run: `cargo run -p patterns-05-strategy --example quiz_s06_vec_of_closures`

</details>

**Quiz:** You want to log "custom discount" whenever the strategy is not the built-in `none`. What does rustc do with this?

```rust
fn none(c: u64) -> u64 { c }
fn custom(c: u64) -> u64 { c - 1 }
fn main() {
    let rule: fn(u64) -> u64 = custom;
    let builtin: fn(u64) -> u64 = none;
    if rule != builtin {
        println!("custom discount");
    }
}
```

- **A.** error: fn pointers do not implement `PartialEq`
- **B.** Compiles, but warns that function pointer comparisons do not produce meaningful results
- **C.** Compiles cleanly; comparing fn pointers is guaranteed to be by identity

<details>
<summary>Answer</summary>

**B.** Compiles, but warns that function pointer comparisons do not produce meaningful results

Right. Fn pointers do implement `PartialEq`, but rustc warns by default (`unpredictable_function_pointer_comparisons`): the same function can have different addresses in different codegen units, and different functions with identical bodies can be merged to one address. If you need to know which strategy is active, that is a sign you want an enum (or an enum with a `Custom(fn(u64) -> u64)` variant).

▶ Compiles with a warning: [snippets/quiz_s06_fn_ptr_compare.rs](snippets/quiz_s06_fn_ptr_compare.rs)

</details>

<a id="s7"></a>

## Strategy in std (and template method)

std is full of strategy parameters. Most are generic closures, so they cost nothing. Recognising them helps you design APIs that feel native.

### Comparators and keys

```rust
use std::cmp::Reverse;

#[derive(Debug)]
struct Order { id: u32, customer: &'static str, cents: u64 }

fn ids(v: &[Order]) -> Vec<u32> { v.iter().map(|o| o.id).collect() }

fn main() {
    let mut orders = vec![
        Order { id: 1, customer: "ann", cents: 1200 },
        Order { id: 2, customer: "bob", cents: 300 },
        Order { id: 3, customer: "ann", cents: 4500 },
        Order { id: 4, customer: "cat", cents: 300 },
    ];

    // Key strategy. Reverse flips any Ord, so this is "largest first".
    orders.sort_by_key(|o| Reverse(o.cents));
    println!("{:?}", ids(&orders)); // [3, 1, 2, 4]  (stable: 2 stays before 4)

    // Comparator strategy, composed with Ordering::then.
    orders.sort_by(|a, b| a.customer.cmp(b.customer).then(a.cents.cmp(&b.cents)));
    println!("{:?}", ids(&orders)); // [1, 3, 2, 4]

    // Search strategies must agree with the sort order.
    orders.sort_by_key(|o| o.cents);
    println!("{:?}", ids(&orders)); // [2, 4, 1, 3]
    println!("{:?}", orders.binary_search_by(|o| o.cents.cmp(&1200)));  // Ok(2)
    println!("{:?}", orders.binary_search_by_key(&1000, |o| o.cents));  // Err(2)
    println!("{:?}", orders.iter().max_by_key(|o| o.cents).map(|o| o.id)); // Some(3)
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s07_comparators`

`sort_by` takes a comparator `FnMut(&T, &T) -> Ordering`; `sort_by_key` takes a key extractor `FnMut(&T) -> K` where `K: Ord`. `std::cmp::Reverse` is itself a tiny strategy object: a newtype whose `Ord` impl inverts the inner one, so it composes with every key-based API (including `BinaryHeap<Reverse<T>>` as a min-heap). The key form has one well-known trap:

**Quiz:** What happens?

```rust
struct Order { customer: String, cents: u64 }
fn main() {
    let mut orders = vec![
        Order { customer: "bob".into(), cents: 300 },
        Order { customer: "ann".into(), cents: 1200 },
    ];
    orders.sort_by_key(|o| &o.customer);
    println!("{}", orders[0].customer);
}
```

- **A.** Prints `ann`
- **B.** Compile error: lifetime may not live long enough
- **C.** error[E0507]: cannot move out of `o.customer`

<details>
<summary>Answer</summary>

**B.** Compile error: lifetime may not live long enough

Right. `sort_by_key`'s signature is `F: FnMut(&T) -> K` with a single `K` that cannot depend on the lifetime of each `&T`, so the key cannot borrow from the element ("returning this value requires that `'1` must outlive `'2`"). Use `sort_by(|a, b| a.customer.cmp(&b.customer))`, or `sort_by_cached_key(|o| o.customer.clone())` if the key is expensive and you accept one allocation per element.

▶ Must fail to compile: [snippets/quiz_s07_sort_by_key_borrow.rs](snippets/quiz_s07_sort_by_key_borrow.rs)

</details>

### Patterns: `str::split` and friends

```rust
fn main() {
    let s = "ann,bob;cat dan";
    let a: Vec<&str> = s.split(',').collect();                              // char
    let b: Vec<&str> = s.split([',', ';', ' ']).collect();                  // [char; N]
    let c: Vec<&str> = s.split(|ch: char| !ch.is_alphabetic()).collect();   // closure
    let d = s.find("cat");                                                  // &str
    println!("{a:?}\n{b:?}\n{c:?}\n{d:?}");
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s07_str_patterns`

```text
["ann", "bob;cat dan"]
["ann", "bob", "cat", "dan"]
["ann", "bob", "cat", "dan"]
Some(8)
```

`split`, `find`, `trim_matches`, `replace` and the rest are generic over `P: Pattern`, a strategy trait with impls for (among others) `char`, `&str`, `&String`, `[char; N]`, `&[char]` and `FnMut(char) -> bool`. Implementing `Pattern` yourself is still unstable, but using it is not: one method name, many matching strategies, all statically dispatched. Iterator adapters work the same way: `map`, `filter`, `take_while`, `fold` are contexts that each take an `FnMut` strategy.

### Hashing: `HashMap<K, V, S = RandomState>`

The hashing algorithm of a `HashMap` is a generic strategy with a default type parameter, exactly the `Cache<E = Lru>` shape from section 2. The strategy trait is `BuildHasher` (a factory for `Hasher`s); `RandomState` builds hashers seeded with random keys (currently SipHash-1-3) to resist HashDoS. When keys are trusted and speed matters, swap it:

```rust
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

// FNV-1a: fast for short keys, no protection against HashDoS.
struct Fnv1a(u64);

impl Default for Fnv1a {
    fn default() -> Self { Fnv1a(0xcbf2_9ce4_8422_2325) }
}

impl Hasher for Fnv1a {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
    fn finish(&self) -> u64 { self.0 }
}

type FnvMap<K, V> = HashMap<K, V, BuildHasherDefault<Fnv1a>>;

fn main() {
    let mut hits: FnvMap<&str, u32> = FnvMap::default();
    for w in "a b a c a b".split(' ') {
        *hits.entry(w).or_default() += 1;
    }
    let mut v: Vec<(&str, u32)> = hits.into_iter().collect();
    v.sort();
    println!("{v:?}"); // [("a", 3), ("b", 2), ("c", 1)]
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s07_custom_hasher`

`BuildHasherDefault<H>` turns any `Hasher + Default` into a zero-sized `BuildHasher`. Crates such as `rustc-hash` (`FxHashMap`) and `ahash` ship exactly this kind of alias. Note `FnvMap::default()` rather than `new()`:

**Quiz:** What happens?

```rust
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, DefaultHasher};
fn main() {
    let m: HashMap<&str, u32, BuildHasherDefault<DefaultHasher>> = HashMap::new();
    println!("{}", m.len());
}
```

- **A.** Prints 0: `new` builds the hasher with `Default`
- **B.** error[E0308]: mismatched types (found `HashMap<_, _, RandomState>`)
- **C.** error[E0283]: type annotations needed

<details>
<summary>Answer</summary>

**B.** error[E0308]: mismatched types (found `HashMap<_, _, RandomState>`)

Right. `HashMap::new` lives in `impl<K, V> HashMap<K, V, RandomState>`, so it can only produce the default strategy; that is the design choice from section 2 that keeps `HashMap::new()` free of annotations. For another hasher use `HashMap::default()`, `with_hasher(s)` or `with_capacity_and_hasher(n, s)`.

▶ Must fail with E0308: [snippets/quiz_s07_hashmap_new_hasher.rs](snippets/quiz_s07_hashmap_new_hasher.rs)

</details>

### Template method: default trait methods

Template method is Strategy's sibling in the GoF book: instead of delegating one step to another object, a base class fixes the skeleton of an algorithm and subclasses fill in the steps. Rust's version is a trait with required methods (the steps), default methods (optional hooks) and one default method that is the skeleton:

```rust
trait Exporter {
    // Required step.
    fn row(&self, name: &str, cents: u64) -> String;
    // Hooks with defaults.
    fn header(&self) -> Option<String> { None }
    fn footer(&self, total: u64) -> String { format!("total: {total}") }

    // The template method: a fixed skeleton calling the steps.
    fn export(&self, rows: &[(&str, u64)]) -> String {
        let mut out = Vec::new();
        out.extend(self.header());
        for &(name, cents) in rows {
            out.push(self.row(name, cents));
        }
        out.push(self.footer(rows.iter().map(|r| r.1).sum()));
        out.join("\n")
    }
}

struct Plain;
struct Csv;

impl Exporter for Plain {
    fn row(&self, name: &str, cents: u64) -> String { format!("{name:<6}{cents:>6}") }
}

impl Exporter for Csv {
    fn header(&self) -> Option<String> { Some("name,cents".into()) }
    fn row(&self, name: &str, cents: u64) -> String { format!("{name},{cents}") }
    fn footer(&self, total: u64) -> String { format!("TOTAL,{total}") }
}

fn main() {
    let rows = [("tea", 450), ("cake", 1200)];
    println!("{}\n---\n{}", Plain.export(&rows), Csv.export(&rows));
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s07_template_method`

```text
tea      450
cake    1200
total: 1650
---
name,cents
tea,450
cake,1200
TOTAL,1650
```

Rust has no `final`: any implementor may override `export` and break the skeleton. If the skeleton must not change, move it out of the overridable trait: a free function `fn export(e: &impl Exporter, ..)`, or an extension trait with a blanket impl (`impl<T: Exporter + ?Sized> ExportExt for T {}`), which implementors cannot override because their own impl would conflict with the blanket one. The [Extension traits](../10-extension/README.md) deep dive covers that shape.

<a id="s8"></a>

## Choosing an encoding

| If... | Reach for | Because |
|---|---|---|
| You own every strategy; it comes from config or the wire; you compare, hash or log it | `enum` + `match` | closed set, plain data, derives, serde, exhaustiveness checking |
| Users of your library must plug in their own | trait + generic param (with a `Box<D>` forwarding impl) | open set, zero cost by default, still usable with `dyn` |
| The strategy is one function, configured by a few values | `F: Fn(..)` (or `impl Fn`) | no trait or struct to write; config is captured |
| Chosen at runtime from an open set; stored long term; mixed in one collection | `Box<dyn T + Send + Sync>` / `Arc<dyn ..>` | one nameable type, runtime swap |
| Stateless, needs to be `Copy`, `const`, or passed to C | `fn(..) -> ..` | one word, no lifetimes, no allocation |
| Called in a hot loop | generic or closure; dispatch once at the top | inlining; see the hoisting example below |
| Many strategies times many contexts, binary size or compile time hurts | enum or `dyn` | one copy of the code instead of one per instantiation |
| Trait would need generic methods or `Self` returns | generic dispatch only, or `where Self: Sized` on those methods | dyn compatibility |
| Tests must inject a fake | generic with a default type param, plus a blanket impl for closures | production code needs no annotations; tests pass a closure |

### Injecting a test strategy

Testability is the most common reason to introduce a strategy in application code: time, randomness, I/O. A generic parameter with a default keeps production call sites clean, and a blanket impl for closures lets tests pass a one-liner instead of declaring a fake type:

```rust
use std::cell::Cell;
use std::time::{SystemTime, UNIX_EPOCH};

trait Clock {
    fn now_secs(&self) -> u64;
}

struct SystemClock;
impl Clock for SystemClock {
    fn now_secs(&self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
    }
}

// Any closure returning u64 is a clock too.
impl<F: Fn() -> u64> Clock for F {
    fn now_secs(&self) -> u64 { self() }
}

struct Session<C: Clock = SystemClock> {
    issued_at: u64,
    ttl: u64,
    clock: C,
}

impl Session {
    fn start(ttl: u64) -> Self { Session::start_with(ttl, SystemClock) }
}

impl<C: Clock> Session<C> {
    fn start_with(ttl: u64, clock: C) -> Self {
        Session { issued_at: clock.now_secs(), ttl, clock }
    }
    fn expired(&self) -> bool { self.clock.now_secs() >= self.issued_at + self.ttl }
}

fn main() {
    // Production: real clock, no annotations.
    let real = Session::start(3600);
    assert!(!real.expired());

    // Test: a fake clock we can move by hand. The closure borrows `now`.
    let now = Cell::new(1_000);
    let s = Session::start_with(60, || now.get());
    assert!(!s.expired());
    now.set(1_059);
    assert!(!s.expired());
    now.set(1_060);
    assert!(s.expired());
    println!("ok");
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s08_fake_clock`

The blanket impl and the `SystemClock` impl do not conflict: the closure traits are `#[fundamental]`, so the compiler may assume a local type like `SystemClock` does not implement `Fn`. If you ever need `Clock` on a foreign type, though, the blanket impl will be in the way, so add it deliberately.

### Hoisting the dispatch

Runtime choice does not force dynamic dispatch inside the hot path. Match once at the top and call a generic function in each arm; each arm gets its own monomorphized, inlined loop:

```rust
trait Kernel { fn step(&self, x: u64) -> u64; }
struct AddOne;
struct Double;
impl Kernel for AddOne { fn step(&self, x: u64) -> u64 { x + 1 } }
impl Kernel for Double { fn step(&self, x: u64) -> u64 { x.wrapping_mul(2) } }

fn run<K: Kernel>(k: K, n: u32) -> u64 {
    let mut x = 1;
    for _ in 0..n { x = k.step(x); } // statically dispatched, inlinable
    x
}

fn main() {
    let choice = std::env::args().count(); // a runtime value: 1 with no arguments
    let result = match choice {
        1 => run(AddOne, 10),
        _ => run(Double, 10),
    };
    println!("{result}"); // 11
}
```

▶ Run: `cargo run -p patterns-05-strategy --example s08_hoisted_dispatch`

### Pitfalls and when not to bother

- **A strategy with one implementation** "for flexibility" is indirection with no payoff. Write the function; introduce the parameter when the second behaviour actually exists.
- **A trait for what is a closure.** `trait Predicate { fn test(&self, x: &Item) -> bool; }` forces callers to declare a type per predicate. Take `impl Fn(&Item) -> bool` unless you need several methods, associated types, or named reusable strategies.
- **`Box<dyn Fn>` by reflex.** Start generic; box only where you need a nameable type or a heterogeneous collection.
- **Strategies that want the whole context.** If the strategy needs `&mut Context` and the context owns the strategy, the borrow checker objects:

```rust
trait Discount { fn apply(&self, checkout: &mut Checkout); }
struct Checkout { items: Vec<u64>, total: u64, discount: Box<dyn Discount> }
impl Checkout {
    fn finish(&mut self) {
        self.total = self.items.iter().sum();
        self.discount.apply(self);
    }
}
struct Half;
impl Discount for Half { fn apply(&self, c: &mut Checkout) { c.total /= 2; } }
fn main() {
    let mut c = Checkout { items: vec![100, 300], total: 0, discount: Box::new(Half) };
    c.finish();
    println!("{}", c.total);
}
```

▶ Must fail with E0502: [snippets/s08_strategy_borrows_context.rs](snippets/s08_strategy_borrows_context.rs)

```text
error[E0502]: cannot borrow `*self` as mutable because it is also borrowed as immutable
 --> src/main.rs:6:9
  |
6 |         self.discount.apply(self);
  |         -------------^-----^^^^^^
  |         |             |
  |         |             immutable borrow later used by call
  |         mutable borrow occurs here
  |         immutable borrow occurs here
```

Pass the strategy only what it needs (`self.total = self.discount.apply(self.total)`: disjoint field borrows are fine), or put that data in its own struct and pass `&mut self.state`. Temporarily moving the strategy out with `Option::take` also compiles but hides the design problem: a strategy should be a function of its inputs, not a second owner of the context.

**Quiz:** Your library compresses log files with one of three algorithms you implement. Users select one in a TOML config, tests assert which one is active, and you log it at startup. Which encoding fits best?

- **A.** `Box<dyn Compressor + Send + Sync>` built by a factory
- **B.** An enum `Codec { Gzip, Zstd, Lz4 }` with a `match` in `compress`
- **C.** A generic `Writer<C: Compressor>`

<details>
<summary>Answer</summary>

**B.** An enum `Codec { Gzip, Zstd, Lz4 }` with a `match` in `compress`

Right. The set is closed and owned by you, it arrives as data, and you need `PartialEq`, `Debug` and deserialization: all things an enum derives for free. A trait object would need a factory that is this enum in disguise, and a generic parameter cannot be chosen from a config file without an outer `match` anyway. Mark it `#[non_exhaustive]` if it is public.

</details>

**Quiz:** This test helper uses the `Clock` design above, but with the bound `C: Clock + Send + 'static` on `Session` because sessions move to a background thread. What happens?

```rust
use std::cell::Cell;
trait Clock { fn now_secs(&self) -> u64; }
impl<F: Fn() -> u64> Clock for F { fn now_secs(&self) -> u64 { self() } }
struct Session<C: Clock + Send + 'static> { issued_at: u64, clock: C }
impl<C: Clock + Send + 'static> Session<C> {
    fn start_with(clock: C) -> Self { Session { issued_at: clock.now_secs(), clock } }
    fn age(&self) -> u64 { self.clock.now_secs() - self.issued_at }
}
fn main() {
    let now = Cell::new(1_000);
    let s = Session::start_with(|| now.get());
    now.set(1_030);
    println!("{}", s.age());
}
```

- **A.** Prints 30
- **B.** error[E0597]: `now` does not live long enough
- **C.** error[E0277]: `Cell<u64>` cannot be shared between threads safely

<details>
<summary>Answer</summary>

**C.** error[E0277]: `Cell<u64>` cannot be shared between threads safely

Right. The closure captures `&Cell<u64>`, and `&T` is `Send` only if `T: Sync`, which `Cell` is not. That is a type-checking error, so it is reported first; the borrow of a local under a `'static` bound would be rejected afterwards too (swap in a borrowed `AtomicU64` and you get E0373, "closure may outlive the current function"). Bounds on the strategy parameter constrain your test doubles as well: here the fake clock must own shared state, for example a `move` closure over an `Arc<AtomicU64>`.

▶ Must fail with E0277: [snippets/quiz_s08_send_bound_fake_clock.rs](snippets/quiz_s08_send_bound_fake_clock.rs)

</details>

<a id="s9"></a>

## Exercises

Work in [src/exercises.rs](src/exercises.rs): the types and signatures the tests need are given, the bodies are `todo!()`. Check your work with `cargo test -p patterns-05-strategy`. The reference solution is [src/solutions.rs](src/solutions.rs), tested with `cargo test -p patterns-05-strategy --features solutions`.

### 1. Shipping as an enum strategy [Level 1]

Write `enum Shipping` with three strategies: `Flat(cents)`, `PerKg(cents)` (charged per started kilogram, so 2500 g costs 3 kg), and `FreeOver { threshold, otherwise }` (free when the subtotal is at least `threshold`, else `otherwise`). Implement `fn cost(self, subtotal: u64, grams: u64) -> u64`. Derive whatever makes it plain data.

<details>
<summary>Hint</summary>

One `match self`, one arm per variant. For "per started kilogram", `u64::div_ceil` does the rounding. Struct-like variants destructure as `Shipping::FreeOver { threshold, otherwise } => ...`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod shipping {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Shipping {
        /// Always this many cents.
        Flat(u64),
        /// This many cents per started kilogram.
        PerKg(u64),
        /// Free when the subtotal is at least `threshold`, else `otherwise` cents.
        FreeOver { threshold: u64, otherwise: u64 },
    }

    impl Shipping {
        pub fn cost(self, subtotal: u64, grams: u64) -> u64 {
            match self {
                Shipping::Flat(c) => c,
                Shipping::PerKg(c) => c * grams.div_ceil(1000),
                Shipping::FreeOver {
                    threshold,
                    otherwise,
                } => {
                    if subtotal >= threshold {
                        0
                    } else {
                        otherwise
                    }
                }
            }
        }
    }
}
```

▶ This is module `shipping` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-05-strategy --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

The strategy takes `self` by value because it is `Copy` and only 24 bytes; no borrow to think about. Adding a fourth shipping method later is a compile-time checklist via exhaustive matching.

</details>

### 2. Backoff factories with closures [Level 2]

Write three strategy factories returning `impl Fn(u32) -> u64` (attempt number to delay in ms): `fixed(ms)`, `linear(step)` (attempt 0 waits `step`, attempt 1 waits `2 * step`, ...), and a decorator `capped(inner, cap)` that wraps any backoff and limits it. Then write `delays(b, n)` returning the first `n` delays, and finally `policies()`, which stores two different policies in one `Vec`: `("fixed", fixed(50))` and `("capped", capped(linear(100), 250))`.

<details>
<summary>Hint</summary>

Each factory returns a `move` closure so it owns its configuration. `capped` is generic over `B: Fn(u32) -> u64` and moves `inner` into the closure it returns. Different closures have different types, so the `Vec` needs `Box<dyn Fn(u32) -> u64>`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod backoff {
    /// Every attempt waits `ms`.
    pub fn fixed(ms: u64) -> impl Fn(u32) -> u64 {
        move |_| ms
    }

    /// Attempt 0 waits `step`, attempt 1 waits `2 * step`, ...
    pub fn linear(step: u64) -> impl Fn(u32) -> u64 {
        move |n| step * (u64::from(n) + 1)
    }

    /// A decorator over any backoff strategy: never waits more than `cap`.
    pub fn capped<B: Fn(u32) -> u64>(inner: B, cap: u64) -> impl Fn(u32) -> u64 {
        move |n| inner(n).min(cap)
    }

    /// The delays for attempts `0..n`.
    pub fn delays(b: impl Fn(u32) -> u64, n: u32) -> Vec<u64> {
        (0..n).map(b).collect()
    }

    /// A boxed backoff strategy: one nameable type for any closure.
    pub type Backoff = Box<dyn Fn(u32) -> u64>;

    /// Two different policies in one `Vec`: `("fixed", fixed(50))` and
    /// `("capped", capped(linear(100), 250))`.
    pub fn policies() -> Vec<(&'static str, Backoff)> {
        // Different closure types: one nameable type means boxing.
        vec![
            ("fixed", Box::new(fixed(50))),
            ("capped", Box::new(capped(linear(100), 250))),
        ]
    }
}
```

▶ This is module `backoff` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-05-strategy --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

Strategies compose like functions because they are functions: `capped` is a decorator, and it stays zero-cost because everything until the `Vec` is generic. Only the collection forces boxing.

</details>

### 3. Cloneable trait-object strategies [Level 3]

You have `trait Discount { fn apply(&self, c: u64) -> u64; }` and a `struct Chain(Vec<Box<dyn Discount>>)` that applies its discounts in order. Make `Chain` derive `Clone` (in the exercise stub it starts with a hand-written `impl Clone` that you replace) without adding `Clone` as a supertrait (which section 3 showed is not dyn compatible), and without writing a `clone_box` body in every strategy.

<details>
<summary>Hint</summary>

Add a helper supertrait `DiscountClone` with `fn clone_box(&self) -> Box<dyn Discount>`, implement it once with a blanket impl for every `T: Discount + Clone + 'static`, then `impl Clone for Box<dyn Discount>` by calling `clone_box` on the inner value (`(**self).clone_box()`, to be explicit about which value you mean).

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod chain {
    /// Helper supertrait: a dyn-compatible way to clone a strategy.
    pub trait DiscountClone {
        fn clone_box(&self) -> Box<dyn Discount>;
    }

    // Written once, covers every cloneable strategy.
    impl<T: Discount + Clone + 'static> DiscountClone for T {
        fn clone_box(&self) -> Box<dyn Discount> {
            Box::new(self.clone())
        }
    }

    pub trait Discount: DiscountClone {
        fn apply(&self, c: u64) -> u64;
    }

    impl Clone for Box<dyn Discount> {
        fn clone(&self) -> Self {
            (**self).clone_box()
        }
    }

    #[derive(Clone)]
    pub struct Percent(pub u64);
    #[derive(Clone)]
    pub struct Flat(pub u64);

    impl Discount for Percent {
        fn apply(&self, c: u64) -> u64 {
            c - c * self.0 / 100
        }
    }
    impl Discount for Flat {
        fn apply(&self, c: u64) -> u64 {
            c.saturating_sub(self.0)
        }
    }

    /// Applies its discounts in order.
    #[derive(Clone)]
    pub struct Chain(pub Vec<Box<dyn Discount>>);

    impl Chain {
        pub fn apply(&self, c: u64) -> u64 {
            self.0.iter().fold(c, |acc, d| d.apply(acc))
        }
    }
}
```

▶ This is module `chain` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-05-strategy --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

`clone_box` returns `Box<dyn Discount>`, not `Self`, so it fits in a vtable and the trait stays dyn compatible. The blanket impl means strategy authors only need `#[derive(Clone)]`. The `'static` bound matches the implicit `'static` in `Box<dyn Discount>`. (The `dyn-clone` crate packages this exact pattern.)

</details>

### 4. Hybrid: built-in enum plus a custom escape hatch [Level 4]

Build `enum Rule` with built-in variants `None` and `Percent(u8)` plus `Custom { name, f }` where `f` is a user closure. Requirements: `Rule` is `Clone` (cheaply), `Debug` prints `Custom(name)` for custom rules, and `apply_parallel(rules: &[Rule], cents: u64) -> Vec<u64>` evaluates the rules in parallel with `std::thread::scope`, one thread per rule. Provide a constructor `Rule::custom(name, closure)` so users never see the boxing.

<details>
<summary>Hint</summary>

`Arc<dyn Fn(u64) -> u64 + Send + Sync>` gives cheap clones and lets `&Rule` cross threads. `#[derive(Debug)]` will not work because `dyn Fn` has no `Debug`; implement it by hand with `debug_tuple` for the built-ins. The constructor takes `impl Fn(u64) -> u64 + Send + Sync + 'static`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub mod rule {
    use std::fmt;
    use std::sync::Arc;
    use std::thread;

    #[derive(Clone)]
    pub enum Rule {
        None,
        Percent(u8),
        Custom {
            name: &'static str,
            f: Arc<dyn Fn(u64) -> u64 + Send + Sync>,
        },
    }

    impl Rule {
        /// Wraps a user closure, so users never see the `Arc`.
        pub fn custom(name: &'static str, f: impl Fn(u64) -> u64 + Send + Sync + 'static) -> Self {
            Rule::Custom {
                name,
                f: Arc::new(f),
            }
        }

        pub fn apply(&self, c: u64) -> u64 {
            match self {
                Rule::None => c,
                Rule::Percent(p) => c - c * u64::from(*p) / 100,
                Rule::Custom { f, .. } => f(c),
            }
        }
    }

    impl fmt::Debug for Rule {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Rule::None => f.write_str("None"),
                Rule::Percent(p) => f.debug_tuple("Percent").field(p).finish(),
                Rule::Custom { name, .. } => write!(f, "Custom({name})"),
            }
        }
    }

    /// Applies every rule to `cents`, one scoped thread per rule, results in
    /// rule order.
    pub fn apply_parallel(rules: &[Rule], cents: u64) -> Vec<u64> {
        thread::scope(|s| {
            let handles: Vec<_> = rules
                .iter()
                .map(|r| s.spawn(move || r.apply(cents)))
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        })
    }
}
```

▶ This is module `rule` in [src/solutions.rs](src/solutions.rs); `cargo test -p patterns-05-strategy --features solutions` runs [tests/exercises.rs](tests/exercises.rs) against it.

This is the shape to reach for when you want the enum's benefits for the common cases and openness for the rest. The built-in variants stay serializable and matchable; only `Custom` pays for an `Arc` and a dynamic call. `Send + Sync` on the trait object is what makes `&Rule` shareable across the scoped threads.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **Strategy** = the varying step of an algorithm passed in from outside. In Rust choose an encoding per strategy, not one for the whole codebase.
- **Generic** `C<S: Strategy>`: static dispatch, inlining, zero-sized strategies cost nothing; the strategy is part of the type. Add `impl<S: Strategy + ?Sized> Strategy for Box<S>` so dyn users fit too.
- **Default type params** (`C<S = Default>`) apply in type positions only. Put the plain constructor in `impl C`, like `HashMap::new`.
- **Trait objects**: runtime choice and heterogeneous collections. Need dyn compatibility (no generic methods unless `where Self: Sized`, no `Self` returns, no `Clone` supertrait). Spell out `+ Send + Sync` and remember the implicit `'static`.
- **Closures**: the default for one-method strategies. Stored and called through `&self`: `Fn`. Mutating state: `FnMut` plus `&mut self`. One shot: `FnOnce`. Unnameable: make the holder generic, use a fn pointer, or box.
- **Enums**: closed set you own; plain data with derives and serde; exhaustive matching is a checklist. `#[non_exhaustive]` for public enums; a `Custom(Arc<dyn Fn..>)` variant as an escape hatch.
- **fn pointers**: stateless, `Copy`, one word, `const`-friendly, FFI. Non-capturing closures coerce; capturing ones do not. Do not compare them.
- **std**: `sort_by`/`sort_by_key`/`binary_search_by`, `Reverse`, `Pattern` for `str` methods, `HashMap<K, V, S = RandomState>`, every iterator adapter. Template method = default trait methods (no `final`; use a free function or extension trait to lock the skeleton).

| Situation | Reach for | Why |
|---|---|---|
| Closed set, from config, compared or logged | `enum` + `match` | no allocation, derives, serde, exhaustiveness |
| Library users add their own | `trait` + generic param + `Box` forwarding impl | open and zero cost, dyn still possible |
| One function plus a little config | `F: Fn(..)`, factories returning `impl Fn` | captured config, no boilerplate |
| Runtime swap, open set, stored | `Box`/`Arc<dyn T + Send + Sync>` | one nameable type, heterogeneous |
| Stateless table, `const`, C callback | `fn(..) -> ..` | one word, `Copy`, `'static` |
| Hot loop with runtime choice | match once, call generic fn per arm | monomorphized inner loop |
| Fake clock or RNG in tests | generic with default param + blanket impl for `Fn` | no annotations in prod, closures in tests |
| Strategy needs `&mut` context | pass only the fields it needs | avoids E0502, keeps strategies pure |

**Quiz:** Last one. Two non-capturing closures in the arms of a `match`, returned as `impl Fn`. What happens?

```rust
fn pick(name: &str) -> impl Fn(u64) -> u64 {
    match name {
        "half" => |c| c / 2,
        _ => |c| c,
    }
}

fn main() {
    println!("{} {}", pick("half")(10), pick("full")(10));
}
```

- **A.** error[E0308]: `match` arms have incompatible types, because each closure has its own type
- **B.** Prints `5 10`
- **C.** error[E0562]: `impl Trait` cannot hide two different types

<details>
<summary>Answer</summary>

**B.** Prints `5 10`

Right. The arms need a common type, and two closures that capture nothing coerce to the fn pointer `fn(u64) -> u64`, which implements `Fn(u64) -> u64`, so it satisfies the single hidden type behind `impl Fn`. Make one arm capture a variable and it becomes E0308; then return `Box<dyn Fn(u64) -> u64>`, or an enum, instead.

▶ Run: `cargo run -p patterns-05-strategy --example quiz_s10_match_closures_coerce`

</details>

---

Further reading: [Strategy in the Rust Design Patterns book](https://rust-unofficial.github.io/patterns/patterns/behavioural/strategy.html) · [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) · [The Reference: dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility) · [The Book: closures](https://doc.rust-lang.org/book/ch13-01-closures.html) · [std: fn pointers](https://doc.rust-lang.org/std/primitive.fn.html) · [std: HashMap](https://doc.rust-lang.org/std/collections/struct.HashMap.html) · [std: BuildHasher](https://doc.rust-lang.org/std/hash/trait.BuildHasher.html) · [std: cmp::Reverse](https://doc.rust-lang.org/std/cmp/struct.Reverse.html) · [dyn-clone](https://docs.rs/dyn-clone/latest/dyn_clone/)

[Back to the Rust Design Patterns overview](../README.md)

[Next: State machines](../06-state/README.md)
