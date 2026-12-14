# Primer: Strategy

*This primer gives you the background for the Strategy lesson: what the pattern is for, a map of the five ways Rust can express it, the trade-offs behind them, and the language features and std APIs the exercises use without the lesson teaching them. The lesson follows.*

## The big picture

Many algorithms have one part that varies while the rest stays fixed. A checkout computes a total the same way every time, except for the discount rule. A retry loop always retries, but how long it waits between attempts depends on a policy. Sorting always sorts, but the order depends on a comparison. The Strategy pattern pulls the varying part out, gives it a name and an interface, and lets the caller choose which one to plug in.

In the classic object-oriented form (the "Gang of Four" book, 1994), a strategy is an interface with one method and several classes implementing it, and the context holds a reference to one of them. Rust can do exactly that with traits and `dyn`, but it has four other encodings as well: generics, closures, enums and function pointers. They differ in *when* the strategy is chosen (compile time or run time), *who* can add new ones (anyone, or only you), and *what it costs* (inlined code, a vtable call, an allocation). Choosing among them is most of what this lesson is about.

You already use strategies all the time: `sort_by` takes a comparator, `Iterator::map` takes a closure, `HashMap` takes a hasher type parameter, `str::split` takes a pattern. The lesson's section "Strategy in std" walks through them.

## Mental model

Place each encoding on two axes:

```text
                         chosen at compile time           chosen at run time
                       +------------------------------+---------------------------------+
  open set             | generic  T: Discount         | Box<dyn Discount>, Arc<dyn ..>  |
  (callers can add     | closure  F: Fn(u64) -> u64,  | Box<dyn Fn(u64) -> u64>         |
   their own)          |          impl Fn(..)         | fn(u64) -> u64  (no captures)   |
                       +------------------------------+---------------------------------+
  closed set           | marker type  Rounding = Up   | enum Shipping { Flat, PerKg,    |
  (you own the list)   | (no value at all)            |   FreeOver } + match            |
                       +------------------------------+---------------------------------+
```

The left column is static dispatch: the compiler generates a copy of the context for each strategy type (monomorphization) and can inline the call. The right column is dynamic dispatch or data: one compiled context, and the strategy is looked up when the code runs, through a vtable, a function pointer or a `match`.

A useful second picture is what a strategy value *is* in memory:

```text
  marker type, capture-free closure 0 bytes, the type is the strategy
  struct or closure with data       its fields or captures, inline
  fn pointer                        one pointer to code
  Box<dyn Trait>                    data pointer + vtable pointer, data on the heap
  enum                              room for the largest variant, plus a tag if needed
```

The lesson's section "Sizes, and what each one costs to call" measures these.

## Why Rust does it this way

In Java or C#, every strategy is an object behind an interface reference, so every call is a virtual call and every strategy is a heap allocation; the JIT may optimize later. In Python and JavaScript, functions are values, so a strategy is usually just a function, with no types to check. C uses function pointers (`qsort` takes one). C++ offers both templates (static) and virtual functions (dynamic), which is the closest match to Rust.

Rust makes the choice explicit and leaves it to you. Generics give zero-cost, inlinable strategies at the price of compile time, code size, and a type parameter that spreads to everything holding the context. Trait objects give one type for many strategies at the price of an indirect call, usually an allocation, and the dyn compatibility rules (no generic methods, no `Self` returns, no `Clone` supertrait). Enums give an exhaustive `match` and plain data you can derive `Debug`, `PartialEq` and serde for, at the price of a closed set. Closures give inline, capture-anything strategies whose types cannot be written down. No single encoding wins, which is why the lesson ends with "Choosing an encoding".

## Before the exercises

**Integer arithmetic on money and weights.** All amounts are `u64` cents, so every division truncates toward zero. Exercise 1 charges "per started kilogram", which is rounding *up*: `u64::div_ceil` (stable since Rust 1.73) does it without the classic `(g + 999) / 1000` trick. Exercise 3's percentage discount `c - c * p / 100` rounds the *discount* down, which is not the same as rounding the *price* down. And subtraction on unsigned integers can overflow: in a debug build (and therefore in `cargo test`) that panics, in a release build it wraps unless overflow checks are enabled. `saturating_sub` stops at zero instead, which is what a flat discount larger than the price should do.

```rust
let grams: u64 = 2_500;
println!("{}", grams / 1000); // 2: integer division truncates
println!("{}", grams.div_ceil(1000)); // 3: rounds up
println!("{}", 0_u64.div_ceil(1000)); // 0

let c: u64 = 15;
println!("{}", c - c * 10 / 100); // 14: the discount (1.5) rounds down
println!("{}", c * (100 - 10) / 100); // 13: the price (13.5) rounds down
println!("{}", 100_u64.saturating_sub(250)); // 0 instead of an overflow panic
println!("{:?}", 100_u64.checked_sub(250)); // None
println!("{}", u64::from(7_u32) * 2); // 14: lossless widening, no `as`
```

▶ Run: `cargo run -p patterns-05-strategy --example p01_integer_rounding`

`u64::from(n)` for a `u32` attempt number appears in the solutions: `From` is implemented only for conversions that cannot lose information, so it documents that this one is safe, where `n as u64` would compile even for a lossy cast.

**Plain-data enums and `self` by value.** `Shipping` derives `Debug, Clone, Copy, PartialEq, Eq`, so the test can compare two strategies with `assert_ne!` (which needs `PartialEq` and `Debug`), and `cost(self, ..)` can take the strategy by value without moving anything the caller still needs. `Eq` adds no methods; it promises that equality is reflexive, which floats cannot promise.

**Returning a closure needs `move`.** A factory such as `fixed(ms)` returns `impl Fn(u32) -> u64`. Without `move`, the closure would borrow the parameter `ms`, which dies when the function returns:

```rust
fn fixed(ms: u64) -> impl Fn(u32) -> u64 {
    |_| ms
}

fn main() {
    let f = fixed(50);
    println!("{}", f(0));
}
```

▶ Must fail with E0373: [snippets/p02_returned_closure_needs_move.rs](snippets/p02_returned_closure_needs_move.rs)

`impl Fn` in return position is static dispatch: the function returns one concrete closure type that the caller just cannot name. Every closure expression has its own type, so `fixed` and `linear` return *different* types even though both are written `impl Fn(u32) -> u64`. That is why Exercise 2's `policies` must box them to put them in one `Vec`. The `Box::new(fixed(50))` there becomes a `Box<dyn Fn(u32) -> u64>` because the function's declared return type tells the compiler what to coerce to.

**A closure is a value you can pass on.** `delays(b, n)` can be written as `(0..n).map(b).collect()`: `map` takes any `FnMut(u32) -> u64`, and every `Fn` is also an `FnMut`, so the strategy itself is the argument. A decorator like `capped(inner, cap)` moves `inner` into the closure it returns and calls `inner(n)` from inside; calling an `Fn` needs only a shared reference, so the outer closure can still be `Fn`. The test calls `p(2)` where `p` is a `&Box<dyn Fn(u32) -> u64>`: references to callables and boxes of callables are callable themselves.

**Supertrait plus blanket impl, and why `(**self)`.** Exercise 3's hint builds `Clone for Box<dyn Discount>` from a helper supertrait. Inside `fn clone(&self)`, `self` is a `&Box<dyn Discount>`: one `*` gives the `Box`, two give the `dyn Discount` inside, and `(**self).clone_box()` calls the strategy's own `clone_box` through the vtable. Writing `self.clone_box()` happens to work in the exercise, but it leaves the choice to method lookup, which tries the box before what it points to. If the crate also made the box itself a strategy with `impl Discount for Box<dyn Discount>` (a forwarding impl like the one in the lesson's section 2), the blanket impl would apply to the box itself, `self.clone_box()` would pick it, and `clone` would call itself until the stack overflows, with no compiler warning.

**`Arc<dyn Fn + Send + Sync>` as a field.** Exercise 4 stores a user closure in an enum variant. `Arc::new(f)` creates an `Arc<F>` for the concrete closure type, which coerces to `Arc<dyn Fn(u64) -> u64 + Send + Sync>` where the field's type is expected. A trait object type without a lifetime means `+ 'static` (lesson section "dyn compatibility: the rules that bite strategies"), so the constructor's parameter needs `'static` too. `Rule` can derive `Clone` even though `dyn Fn` is not `Clone`, because cloning an `Arc` only bumps a reference count; both clones then share one closure, which is what the test `ex4_clone_shares_the_closure` checks. You call the closure like a function, `f(c)`, through the `Arc`.

**Writing `Debug` by hand.** `#[derive(Debug)]` fails on `Rule` because `dyn Fn` has no `Debug`. The `Formatter` offers three tools: `write_str` for fixed text, `write!` for formatted text, and builders such as `debug_tuple` that produce the same shape as a derive and honour the pretty `{:#?}` form. A `..` in a pattern skips the remaining fields.

```rust
use std::fmt;
use std::sync::Arc;

enum Rule {
    None,
    Percent(u8),
    Custom { name: &'static str, f: Arc<dyn Fn(u64) -> u64> },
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

fn main() {
    let rules = vec![Rule::None, Rule::Percent(20), Rule::Custom { name: "bulk", f: Arc::new(|c| c / 2) }];
    println!("{rules:?}"); // [None, Percent(20), Custom(bulk)]
    println!("{:#?}", rules[1]); // pretty form: one field per line
    if let Rule::Custom { f, .. } = &rules[2] {
        println!("{}", f(10)); // 5: call through the Arc like a function
    }
}
```

▶ Run: `cargo run -p patterns-05-strategy --example p03_hand_written_debug`

`{:?}` on a `Vec` prints each element with its own `Debug` impl, which is how the test gets `"[None, Percent(20), Custom(bulk)]"`.

**Scoped threads, atomics, and compile-time trait checks.** `std::thread::scope` (stable since Rust 1.63) lets threads borrow local data, because every thread spawned on the scope is joined before `scope` returns. `s.spawn` returns a handle; `join()` returns a `Result` that is `Err` if the thread panicked. The `move` keyword moves *references* into each thread here, which is cheap and fine since references are `Copy`. Sharing `&Rule` with a thread requires `Rule: Sync`, which is why the trait object is `dyn Fn(..) + Send + Sync`.

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn assert_send_sync<T: Send + Sync>() {} // compiles only if T qualifies

fn main() {
    assert_send_sync::<Vec<u64>>();
    let prices = vec![100_u64, 250, 400];
    let calls = AtomicUsize::new(0);
    let counter = &calls; // a reference, so `move` copies it into each thread
    let doubled: Vec<u64> = thread::scope(|s| {
        let handles: Vec<_> = prices
            .iter()
            .map(|p| {
                s.spawn(move || {
                    counter.fetch_add(1, Ordering::SeqCst);
                    p * 2
                })
            })
            .collect(); // start every thread first...
        handles.into_iter().map(|h| h.join().unwrap()).collect() // ...then wait for each
    });
    println!("{doubled:?}"); // [200, 500, 800]
    println!("{}", calls.load(Ordering::SeqCst)); // 3
}
```

▶ Run: `cargo run -p patterns-05-strategy --example p04_scoped_threads`

Three details to take from it. The `.collect()` between spawning and joining matters: iterators are lazy, so a single chain `.map(spawn).map(join)` would start one thread, wait for it, then start the next, and the "parallel" code would run sequentially. The test's `assert_traits::<rule::Rule>()` is the same empty generic function trick: the call compiles only if the bounds hold, so it checks a property at compile time and does nothing at run time. And the test counts calls with an `AtomicUsize` because a `Fn` closure cannot mutate what it captures, and `Cell` is not `Sync`; `fetch_add` works through a shared reference. `Ordering::SeqCst` is the strongest and simplest ordering, a safe default for a counter in a test. The test wraps its counter in an `Arc` rather than borrowing it, because `Rule::custom` requires a `'static` closure.

## Words to know

- **strategy**: the interchangeable part of an algorithm, passed in by the caller.
- **context**: the code or type that uses a strategy (the checkout, the retry loop).
- **static dispatch**: the call target is known at compile time; generic code is monomorphized per type and can be inlined.
- **dynamic dispatch**: the call target is looked up at run time, through a vtable or function pointer.
- **trait object**: a `dyn Trait` value behind a pointer (`&dyn`, `Box<dyn>`, `Arc<dyn>`), carrying a vtable.
- **dyn compatible**: a trait that can be used as `dyn Trait` (formerly "object safe").
- **supertrait**: a trait another trait requires (`trait Discount: DiscountClone`).
- **blanket impl**: one impl for every type meeting a bound (`impl<T: Discount + Clone + 'static> DiscountClone for T`).
- **capture**: a variable from the surrounding scope used inside a closure, by reference or, with `move`, by value.
- **fn item / fn pointer**: a named function's own zero-sized type, versus the one-word `fn(..) -> ..` type it coerces to.
- **scoped thread**: a thread that may borrow local data because it is joined before the scope ends.

## Common misconceptions

- **"A strategy needs a trait."** A closure, an enum or a function pointer is often simpler. Traits pay off when a strategy has several methods or associated types.
- **"`impl Fn` in a return type is dynamic."** It is one concrete type chosen by the function; only `dyn` is dynamic.
- **"Two closures with the same signature have the same type."** Every closure has its own type. To mix them, box them, or use `fn` pointers if they capture nothing.
- **"`dyn Trait` means `Box`."** `&dyn Trait` and `Arc<dyn Trait>` work too; `Box` is only the owned, unshared choice.
- **"Adding `Clone` as a supertrait makes `Box<dyn Trait>` cloneable."** It makes the trait not dyn compatible. Use the `clone_box` helper supertrait.
- **"`Box<dyn Fn()>` can go to another thread."** Only `Box<dyn Fn() + Send>`. Auto traits are never inferred for trait objects.
- **"Spawning inside `map` and joining in the same chain runs in parallel."** Laziness makes it sequential. Collect the handles first.

## Where to go next

- [The Book: Closures](https://doc.rust-lang.org/book/ch13-01-closures.html), for captures, `move` and the three `Fn` traits.
- [The Book: trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html), for `dyn Trait` and vtables.
- [The Reference: Traits](https://doc.rust-lang.org/reference/items/traits.html), including the dyn compatibility rules.
- [std::thread::scope](https://doc.rust-lang.org/std/thread/fn.scope.html).
