# Primer: Closures and iterators, from the inside

*This primer explains why closures and iterators look the way they do in Rust, gives you a picture of both, and fills in the small tools the exercises rely on without introducing. The lesson follows and takes both apart in detail.*

## The big picture

Closures and iterators solve one problem together: writing a loop as a description of *what* should happen to each item, instead of spelling out the indexing and the bookkeeping every time. `items.iter().filter(|x| ...).map(|x| ...).sum()` reads like a pipeline, and in Rust it also compiles like a hand-written loop.

A **closure** is a function that remembers some of the variables around it. You need one whenever you hand behaviour to someone else (a predicate to `filter`, a handler to an event bus, a task to a thread) and that behaviour depends on local data.

An **iterator** is anything that can hand out the next item on request. Every collection can produce one, many algorithms consume one, and adapters sit in between, transforming one iterator into another.

The two meet constantly: almost every adapter takes a closure. That is why they share a lesson.

## Mental model

**For every closure, ask three questions.**

```text
  let mut seen = Vec::new();
  let pred = |&x: &i32| { seen.push(x); x > 6 };

  1. What does it capture?          seen
  2. How?                           by &mut (the body mutates it)
  3. What may the caller do?        call it many times, one at a time: FnMut
```

The first two decide what the closure *is* (a struct holding `&mut Vec<i32>`). The third decides which `Fn` traits it implements and so where it can be passed. Lesson sections 2 and 3 work through each question; when an error confuses you, answering the three questions in order usually explains it.

**Picture an iterator chain as an onion that is peeled from the outside.**

```text
  fib().take_while(..).filter(..).sum()

  sum ──next()──> Filter ──next()──> TakeWhile ──next()──> Fib
      <─Some(2)──        <─Some(2)──           <─Some(2)──
```

Building the chain only wraps structs inside structs; nothing is computed. The consumer at the outside (`sum`, `collect`, a `for` loop) asks for one item, the request travels inward, and one item travels back out through every layer. Then it asks again. When any layer answers `None`, the whole chain is done. That single picture explains laziness, why `take_while` can stop an infinite iterator, and why there are no temporary vectors between stages.

## Why Rust does it this way

In JavaScript, Python or Java, a lambda captures variables by reference and the garbage collector keeps them alive as long as the lambda exists. Rust has no garbage collector, so something has to decide whether a closure borrows its captures (and therefore must not outlive them) or owns them. The compiler makes that choice from the closure body, the borrow checker verifies it, and `move` lets you override it. That is the price of closures that never allocate and never leak.

For iteration, the languages differ in two ways: eager or lazy, and static or dynamic calls.

| | Laziness | How each step is called |
|---|---|---|
| JavaScript `arr.map().filter()` | eager: builds a new array per step | dynamic |
| Python generators | lazy, pull-based | dynamic |
| Java streams | lazy | through interfaces, left to the JIT |
| C++20 ranges | lazy | templates, static |
| Rust iterators | lazy, pull-based | generics, static |

Rust picks lazy plus static. Every closure has its own type and every adapter is a generic struct, so the compiler sees the whole chain as one concrete type and can inline it into a plain loop (lesson section 8, "Why iterator chains are fast"). The cost is long type names in error messages, and closures you cannot name without `impl Trait` or a `Box<dyn Fn>`.

## Before the exercises

The exercises and tests use these pieces without teaching them.

**Integer overflow, and the method families that handle it.** Exercise 3 says `Fib` "must end instead of panicking on overflow". In a debug build (which is what `cargo test` and `cargo run` use by default), arithmetic that overflows panics. In a release build it wraps silently, unless the profile turns `overflow-checks` on. When overflow is a real possibility, pick the behaviour explicitly with one of four method families, available on every integer type:

```rust
let big = u8::MAX; // 255
println!("{:?}", big.checked_add(1)); // None
println!("{}", big.wrapping_add(1)); // 0
println!("{}", big.saturating_add(1)); // 255
println!("{:?}", big.overflowing_add(1)); // (0, true)
println!("{:?}", 200u8.checked_add(55)); // Some(255)
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example p01_overflow_families`

```rust
// black_box hides the value, so the compiler cannot reject the overflow up front
let x = std::hint::black_box(u8::MAX);
let y = x + 1; // debug build: panics with "attempt to add with overflow"
println!("{y}");
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example p02_overflow_panics`

`checked_add` returns an `Option`, so inside `next` (which returns `Option<u64>`) the `?` operator turns "would overflow" into "this iterator is finished".

**Closure parameters are patterns, and they receive references.** Many adapters lend each item instead of handing it over: `filter`, `take_while` and `skip_while` pass `&Self::Item`, and `iter()` over a slice already yields `&T`. A closure parameter is a pattern, just like in `let`, so `|&x| x > 6` destructures the reference and binds `x` to the value (this works when the item is `Copy`). `|_| true` ignores the argument.

Arithmetic operators are implemented for references to numbers, so `|n| n % 2 == 0` works when `n` is a `&u64`. Comparison operators are not mixed that way: `&u64 < u64` is a type error. That is why the solution writes `take_while(|&n| n < limit)`:

```rust
fn main() {
    let limit = 10u64;
    // take_while hands the closure a &u64, and &u64 < u64 does not type-check
    let v: Vec<u64> = (0..20u64).take_while(|n| n < limit).collect();
    println!("{v:?}");
}
```

▶ Must fail with E0308: [snippets/p03_take_while_compare_ref.rs](snippets/p03_take_while_compare_ref.rs)

rustc's help suggests `*n < limit`, which works too. Method calls are different again: `|w| w.len() > 1` works on a `&&str` because method calls auto-dereference.

**`Iterator::nth`.** `nth(k)` consumes `k + 1` items and returns the last of them, so `nth(0)` is the same as `next()`. If the iterator runs out first, it returns `None` and the items it pulled are gone.

```rust
let mut it = 10..20;
println!("{:?}", it.nth(0)); // Some(10): nth(0) is next()
println!("{:?}", it.nth(2)); // Some(13): 11 and 12 are skipped
println!("{:?}", it.nth(100)); // None, and the range is now used up
println!("{:?}", it.next()); // None
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example p04_nth`

Adapters you build on top of `nth` inherit a bonus: iterators like ranges and slice iterators override `nth` to jump ahead in constant time instead of calling `next` in a loop.

**Extension traits.** Exercise 4 adds a method to every iterator, including ones from std that you cannot edit. The recipe is a trait with a provided method plus a blanket impl:

```rust
use std::fmt::Display;

// An extension trait: a provided method plus a blanket impl
trait Joined: Iterator + Sized {
    fn joined(self, sep: &str) -> String
    where
        Self::Item: Display,
    {
        assert!(!sep.is_empty(), "sep must not be empty"); // runs at the call
        let parts: Vec<String> = self.map(|x| x.to_string()).collect();
        parts.join(sep)
    }
}

impl<I: Iterator> Joined for I {}

fn main() {
    println!("{}", (1..4).joined(", ")); // 1, 2, 3
    println!("{}", "abc".chars().joined("-")); // a-b-c
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example p05_extension_trait`

Three details matter. First, the method takes `self` by value, and a trait's `Self` might be unsized (think `dyn Iterator`), so the trait needs `Sized` as a supertrait. Without it, rustc reports E0277 three times, once for the parameter, once for the return type and once for the body:

```rust
struct Wrap<I>(I);

// Without `+ Sized`, Self might be unsized, and Wrap<Self> needs a sized field
trait WrapExt: Iterator {
    fn wrap(self) -> Wrap<Self> {
        Wrap(self)
    }
}

fn main() {}
```

▶ Must fail with E0277: [snippets/p06_extension_needs_sized.rs](snippets/p06_extension_needs_sized.rs)

Second, trait methods are only visible where the trait is in scope. The tests see `every_nth` because `use super::*` imports `MyIterExt`; without the import, rustc reports E0599 with the help "items from traits can only be used if the trait is in scope". Third, the empty `impl<I: Iterator> MyIterExt for I {}` is the whole implementation: every iterator gets the provided method.

**Validating eagerly.** `every_nth(0)` must panic, and the test is `let _ = (0..3).every_nth(0);`. `let _ =` evaluates the expression and drops the result at once; nothing ever calls `next`. A check inside `next` would therefore never run. Put argument checks in the method that builds the adapter, as `step_by` does. `assert!(cond, "message")` panics with that message, and the test's `#[should_panic(expected = "n must be at least 1")]` passes when the panic message contains the expected text.

**Small things in the tests.** `assert_eq!(counted(5, 3), [5, 6, 7])` compares a `Vec` with an array, which std allows for any `Vec<T>` and `[U; N]` when `T: PartialEq<U>`. `Vec::<u32>::new()` and `std::iter::empty::<i32>()` use a turbofish because an empty value gives inference nothing to work with. `all.windows(2).all(|w| w[0] <= w[1])` checks that a slice is sorted; `all` stops at the first `false`. In the exercise 2 stub, `move || todo!()` compiles because `todo!()` has type `!`, which coerces to any type, here `u32`.

## Words to know

- **Closure**: an anonymous function value that may capture variables from its surroundings.
- **Capture**: a variable (or, since edition 2021, a field path) that a closure stores, by `&`, `&mut` or by value.
- **Environment**: the set of captures, laid out as the fields of the closure's hidden struct.
- **`Fn`, `FnMut`, `FnOnce`**: the traits describing how often and how a closure may be called.
- **`move` closure**: a closure that takes every capture by value.
- **Iterator**: a type with `fn next(&mut self) -> Option<Self::Item>`.
- **Adapter**: a method that wraps one iterator in another (`map`, `filter`, `take_while`); lazy.
- **Consumer**: a method that drives an iterator to produce a result (`sum`, `collect`, `count`, `nth`).
- **Lazy**: no work happens until a consumer asks for an item.
- **Fused**: returns `None` forever once it has returned `None`.
- **Extension trait**: a trait that exists to add methods to types you do not own, through a blanket impl.

## Common misconceptions

- **"A closure is just a function pointer."** Only a closure with no captures can become one. A capturing closure is a struct with data in it.
- **"`move` makes a closure `FnOnce`."** `move` controls how captures are taken; which `Fn` traits it implements depends on what the body does with them.
- **"`FnMut` means the closure is mutable, so `Fn` is stricter."** As a bound, `FnMut` is the more *permissive* choice for the caller: every `Fn` closure is also `FnMut`.
- **"Building an iterator chain does the work."** It only builds nested structs. Without a consumer nothing runs, and the compiler warns.
- **"Iterators are slower than loops."** Chains of generic adapters usually compile to the same code as a hand-written loop, often without bounds checks.
- **"Integer overflow always panics in Rust."** Only when overflow checks are on, which is the default for debug builds. Release builds wrap unless you ask otherwise.

## Where to go next

- [The Book: Closures](https://doc.rust-lang.org/book/ch13-01-closures.html)
- [The Book: Processing a series of items with iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html)
- [Reference: Closure expressions](https://doc.rust-lang.org/reference/expressions/closure-expr.html)
- [std::iter module](https://doc.rust-lang.org/std/iter/index.html)
- [Reference: Integer overflow](https://doc.rust-lang.org/reference/behavior-not-considered-unsafe.html)
