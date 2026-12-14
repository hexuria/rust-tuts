# Primer: Traits and generics, all the way down

*This primer gives you the mental model behind traits and generics, where Rust's design comes from, and the formatting, iterator and ownership details the exercises rely on. The lesson then covers monomorphization, bounds, coherence, method resolution and the advanced features in depth.*

## The big picture

Generic code answers one question: how do I write something once and use it with many types, without giving up type checking or speed?

Rust's answer has two halves that only make sense together:

- **Generics** are parameters for types (and constants). `fn largest<T>(xs: &[T]) -> T` is a family of functions, one for every `T`.
- **Traits** say what a type can do. A bound such as `T: PartialOrd + Copy` narrows that family to the types that can be compared and copied, and it is the only thing the body is allowed to assume about `T`.

Traits do more than constrain generics. The same mechanism provides operator overloading (`Add`), conversions (`From`, `TryFrom`), formatting (`Display`), iteration (`Iterator`), copying semantics (`Copy`, `Clone`), thread safety (`Send`, `Sync`) and default values (`Default`). Learning traits well means learning how most of the standard library fits together. The lesson walks through that machinery; this primer is about how to think while you use it.

## Mental model

### Three roles: definer, implementer, user

Every trait involves three parties, and each sees something different:

```text
definer         trait Shape { fn area(&self) -> f64; fn describe(&self) -> String { .. } }
                "here is a contract, and a default for part of it"

implementer     impl Shape for Circle { fn area(&self) -> f64 { .. } }
                "Circle meets the contract": a proof, checked once

user            fn total_area<A: Shape, B: Shape>(a: &A, b: &B) -> f64
                "give me anything with a proof": a requirement
```

A **bound is a requirement** and an **impl is a proof**. Inside `total_area`, the compiler knows nothing about `A` except that a proof of `A: Shape` will be supplied. At each call site it looks the proof up. This is why a generic function that compiles works for every type that satisfies its bounds, and why the error for a missing proof (E0277, usually "the trait bound ... is not satisfied") is reported at the call site, not inside the function.

### A global table of proofs

You can picture all the impls in a program as one table, keyed by trait and type:

```text
              Display    Add<Vec2>    Default    Shape
i32             yes        -            yes        -
String          yes        -            yes        -
Vec2            -          yes          yes        -
Circle          -          -            -          yes
&T (T:Shape)    -          -            -          yes   <- a blanket impl fills a whole row family
```

**Coherence** means each cell holds at most one impl, in the whole program, including every crate you depend on. The **orphan rule** decides who may fill a cell: you may write an impl only if your crate defines the trait or the type (roughly; the lesson's section "The orphan rule" gives the exact rule). Two independent crates can therefore never both fill the same cell, and adding a dependency can never make an existing call ambiguous.

### Generic type, many types

`RequestBuilder<NoUrl>` and `RequestBuilder<HasUrl>` share a definition but are different types, as different as `Vec<u8>` and `Vec<String>`. An `impl RequestBuilder<HasUrl>` block adds methods to one of them only; `impl<S> RequestBuilder<S>` adds them to all. Exercise 3 turns that into a compile-time state machine, and exercise 4 does the same with a constant: `Stack<T, 2>` and `Stack<T, 3>` are different types too.

## Why Rust does it this way

**Type classes, not inheritance.** Rust traits descend from Haskell's type classes rather than from Java-style interfaces with class inheritance. You can implement your own trait for a type you did not write (`impl Shape for i32` would be legal in your crate), add behaviour to existing types after the fact, and implement a trait for all types meeting a bound at once. There is no subclassing; sharing behaviour comes from default methods and generic functions instead.

**Checked before instantiation.** C++ templates are checked mostly after substitution, so a mistake shows up as an error deep inside the template, at the call site of some distant user (C++20 concepts let you state requirements up front, but they are optional). Rust checks the generic body once, against its bounds. The cost is that you must write the bounds; the benefit is that errors appear where the contract is broken.

**Monomorphization, not erasure.** Java checks generics at compile time, then erases them: at run time a `List<Integer>` is a list of objects, primitives must be boxed, and code cannot ask what `T` is. Go (since 1.18) compiles generic functions per "shape" of type, passing a dictionary for the rest. Rust generates specialised code for each set of type arguments, so `Vec<u8>` stores bytes inline and `sum_all::<i32>` compiles to a plain integer loop. The price is compile time and binary size, discussed in the lesson's section "The cost side". When you want one copy of the code and dispatch at run time instead, you choose `dyn Trait` explicitly (next lesson).

**Coherence over flexibility.** Some languages let any module add any instance, then resolve conflicts by import order or priority. Rust gives that up so that the meaning of `a + b` or `x.to_string()` never depends on which crates happen to be linked. The orphan rule is the price; the newtype pattern is the usual way around it.

## Before the exercises

**Formatting floats.** The tests compare strings, so formatting details matter. `{}` prints the shortest text that reads back as the same `f64`, which drops a trailing `.0`; `{:?}` keeps it; `{:.2}` rounds to two decimals and pads with zeros:

```rust
let (w, h, w2, h2) = (2.0_f64, 3.0_f64, 1.5_f64, 4.0_f64);
// {} prints the shortest text that reads back as the same f64: no ".0".
println!("{w}x{h} | {w2}x{h2}"); // 2x3 | 1.5x4
// {:?} always shows that it is a float.
println!("{w:?} | {w2:?}"); // 2.0 | 1.5
// {:.2} rounds to two decimals and pads with zeros.
let pi = std::f64::consts::PI;
println!("{:.2} | {:.2} | {:.2}", pi, pi * 4.0, 4.0); // 3.14 | 12.57 | 4.00
```

▶ Run: `cargo run -p advanced-02-traits-generics --example p01_float_formatting`

That is why a 2 by 3 rectangle describes itself as `"2x3 rect"` while a square of side 2 has `"area 4.00"`. Areas involving `PI` are compared with a tolerance (`(a - b).abs() < 1e-12`), never with `==`.

**A default method calls required methods through `self`.** `describe` has a body in the trait, and that body may call `self.name()` and `self.area()` because every implementor must provide them. The test file defines its own `Square` and gets `describe` for free, which shows that a default method works for types the trait's author never saw.

**`fold`, and why `sum()` is not enough.** `Iterator::fold(start, f)` threads an accumulator through every item: the start value, then `f(acc, item)` for each one. With `T::default()` as the start and `+` as the step, it adds up anything that is `Add<Output = T> + Default`. You might reach for `.sum()` instead, but `Iterator::sum` needs a different trait, `std::iter::Sum`, which the standard numeric types implement and your own types do not get automatically:

```rust
use std::iter::Sum;
use std::ops::Add;

#[derive(Debug, Clone, Copy, Default)]
struct Money(u32);

impl Add for Money {
    type Output = Money;
    fn add(self, o: Money) -> Money {
        Money(self.0 + o.0)
    }
}

// Iterator::sum needs this separate trait; Add alone is not enough.
impl Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money::default(), |acc, m| acc + m)
    }
}

fn main() {
    // fold: start value, then combine each item into the accumulator.
    let n = (1..=4).fold(0, |acc, x| acc + x);
    println!("{n}"); // 10

    let wallet = vec![Money(2), Money(5)];
    let by_fold = wallet.iter().copied().fold(Money::default(), |acc, m| acc + m);
    let by_sum: Money = wallet.into_iter().sum();
    println!("{by_fold:?}"); // Money(7)
    println!("{by_sum:?}"); // Money(7)
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example p02_fold_and_sum`

Without the `impl Sum`, the call fails:

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy, Default)]
struct Money(u32);

impl Add for Money {
    type Output = Money;
    fn add(self, o: Money) -> Money {
        Money(self.0 + o.0)
    }
}

fn main() {
    let total: Money = vec![Money(2), Money(5)].into_iter().sum();
    // error[E0277]: a value of type `Money` cannot be made by summing an iterator over elements of type `Money`
    println!("{total:?}");
}
```

▶ Must fail with E0277: [snippets/p03_sum_needs_sum_impl.rs](snippets/p03_sum_needs_sum_impl.rs)

`sum_all` takes `I: IntoIterator`, not `Iterator`, so callers can pass a `Vec`, an array, a range such as `1..=4u64` or `std::iter::empty::<i32>()`. Call `items.into_iter()` once at the top. `AddAssign` can reuse `Add` with `*self = *self + o;`, which works because `Vec2` is `Copy`.

**Changing the state means building a new value.** A type-state transition consumes `self` and returns a value of a *different* type, so you move the fields across one by one. Struct update syntax (`..self`) does not help, because it requires the source to have the same type as the struct you are building:

```rust
use std::marker::PhantomData;

struct Draft;
struct Ready;

struct Doc<State> {
    title: Option<String>,
    body: Vec<String>,
    _state: PhantomData<State>,
}

impl Doc<Draft> {
    fn title(self, t: &str) -> Doc<Ready> {
        Doc { title: Some(t.to_string()), ..self } // error[E0308]: mismatched types (expected `Doc<Ready>`, found `Doc<Draft>`)
    }
}

fn main() {
    let d = Doc::<Draft> { title: None, body: Vec::new(), _state: PhantomData };
    let d = d.title("notes");
    println!("{:?} {}", d.title, d.body.len());
}
```

▶ Must fail with E0308: [snippets/p04_struct_update_keeps_type.rs](snippets/p04_struct_update_keeps_type.rs)

Write `Doc { title: .., body: self.body, _state: PhantomData }` instead. The reference solution stores the URL as an `Option<String>` and calls `expect` in `build`, because only the `HasUrl` state can reach it. A variant without that `expect` keeps the URL in the state itself (`HasUrl(String)` instead of a marker); both are common. `ex3_state_costs_nothing` checks that `PhantomData` is a **zero-sized type**, so the state adds no bytes.

**Moving values in and out of slots.** Exercise 4 stores `[Option<T>; N]`, where each `None` is an empty slot. The lesson's section "Const generics" explains why `[None; N]` needs `Option<T>: Copy` and the hint's `[const { None }; N]` does not. Three `Option` methods do the rest: `take()` moves the value out and leaves `None`, `as_ref()` turns `&Option<T>` into `Option<&T>` for `peek`, and `checked_sub(1)` returns `None` instead of underflowing when the stack is empty. The test `ex4_never_drops_or_leaks_values` uses `Rc::strong_count` as a counter of live copies, so it notices if your stack drops a rejected value or forgets one:

```rust
use std::rc::Rc;

fn main() {
    let tracker = Rc::new(());
    let mut slot: Option<Rc<()>> = Some(Rc::clone(&tracker));
    println!("{}", Rc::strong_count(&tracker)); // 2

    // take() moves the value out and leaves None behind; no clone, no drop yet.
    let taken = slot.take();
    drop(taken); // now the clone is gone
    println!("{}", Rc::strong_count(&tracker)); // 1

    // as_ref turns &Option<T> into Option<&T>, so you can look without moving.
    let peek: Option<&Rc<()>> = slot.as_ref();
    println!("{} {}", Rc::strong_count(&tracker), peek.is_none()); // 1 true
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example p05_rc_counts_drops`

`push` returns `Result<(), T>` so that a full stack hands the value back in `Err` instead of dropping it; the test reads it with `unwrap_err()`.

**Why the stubs have `Default` and `is_empty`.** The repository runs Clippy with warnings as errors. Its `new_without_default` lint asks for a `Default` impl next to a public `new()` that takes no arguments, and `len_without_is_empty` asks for `is_empty` next to a public `len`. Keep both.

## Words to know

- **type parameter**: a placeholder for a type, `T` in `fn f<T>`; a **const parameter** is the same for a value, `N` in `<const N: usize>`.
- **bound**: a requirement on a parameter, `T: Display`; written inline or in a `where` clause.
- **impl**: the proof that a type implements a trait; a **blanket impl** proves it for every type meeting a bound.
- **required method / provided method**: a trait method without a body, which implementors must write, and one with a default body, which they may override.
- **associated type / associated const**: a type or value chosen by each impl, such as `Add::Output` or `Stack::CAPACITY`.
- **monomorphization**: generating a separate copy of generic code for each set of concrete arguments.
- **coherence**: at most one impl per trait and type in a whole program.
- **orphan rule**: you may implement a trait for a type only if your crate defines one of them (with refinements for generic types).
- **marker type**: a type with no data used only to tag another type, such as `NoUrl`; a **zero-sized type** occupies no memory.
- **type state**: encoding a value's state in its type, so that invalid calls do not compile.

## Common misconceptions

- **"Generics are like `dyn Trait`, just written differently."** Generics are resolved at compile time and produce one copy per type; `dyn Trait` is one copy with a run-time lookup. They differ in speed, code size and what you can do with them (a `Vec<T>` holds one type; a `Vec<Box<dyn Shape>>` can mix them).
- **"`fn f(a: &impl Shape, b: &impl Shape)` requires the same type twice."** Each `impl Trait` argument is its own hidden parameter, so the two may differ. A single `T` used twice forces them to be equal; `total_area` uses two parameters on purpose.
- **"Implementing `Add` gives me `+=` and `sum()`."** `+=` is `AddAssign` and `sum()` is `Sum`; each is a separate trait.
- **"Traits are interfaces, so I can inherit fields or override non-trait methods."** Traits carry only methods, associated types and constants. There is no field inheritance and no subclassing.
- **"A trait bound on the struct saves writing it on every impl."** Bounds on a struct definition must be repeated on every impl block that uses it, and they spread to every user. Put bounds where they are needed, usually on impls and functions.
- **"Two marker types make two copies of the data."** `RequestBuilder<NoUrl>` and `RequestBuilder<HasUrl>` have the same layout; `PhantomData` is zero-sized.

## Where to go next

- The Book, chapter 10: [Generic types, traits, and lifetimes](https://doc.rust-lang.org/book/ch10-00-generics.html)
- The Reference: [Traits](https://doc.rust-lang.org/reference/items/traits.html), [Implementations](https://doc.rust-lang.org/reference/items/implementations.html) and [Generic parameters](https://doc.rust-lang.org/reference/items/generics.html)
- std docs: [`std::ops`](https://doc.rust-lang.org/std/ops/index.html), [`std::iter::Sum`](https://doc.rust-lang.org/std/iter/trait.Sum.html) and [`std::marker::PhantomData`](https://doc.rust-lang.org/std/marker/struct.PhantomData.html)
