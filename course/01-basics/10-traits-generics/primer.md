# Primer: Traits and generics, a first look

*This primer gives you a mental model for type parameters, bounds and impls, the reasons Rust chose traits over classes and interfaces, and the closures, formatting rules and iterator details the exercises rely on without the lesson teaching them. The lesson itself follows.*

## The big picture

Up to now every function you wrote worked on one concrete type. `largest` for `i32` and `largest` for `char` were two functions with the same body. Generics remove that duplication: you write the code once with a **type parameter** `T`, and the compiler fills in the real type at each use.

That raises a question: what may the body do with a `T` it knows nothing about? The answer is **traits**. A trait names a set of methods (`area`, `fmt`, `next`, `cmp`), and a **bound** like `T: PartialOrd` says "only types that implement this trait may be used here". Inside the function you may use exactly what the bounds promise, and nothing else.

Traits are also how Rust shares behaviour between types. There is no inheritance: `Rect` and `Circle` do not have a common base class; they each implement the `Shape` trait. Almost every standard feature you have used so far is a trait underneath: `{}` is `Display`, `{:?}` is `Debug`, `==` is `PartialEq`, `for` loops use `Iterator`, `?` uses `From`.

## Mental model

Read a generic signature as a form with blanks, plus requirements for what may go in each blank:

```text
fn max_by_key<T, K, F>(items: &[T], key: F) -> Option<&T>
              ^  ^  ^                                   the blanks (type parameters)
where
    K: Ord,                                             requirement on blank K
    F: Fn(&T) -> K,                                     requirement on blank F
```

An `impl` is a proof that a type meets a requirement. `impl Shape for Rect` proves `Rect: Shape`; `#[derive(PartialEq)]` asks the compiler to write the proof for you. At each call site the compiler fills the blanks, checks it has a proof for every requirement, and then generates a copy of the function for that combination of types:

```text
total::<Rect>(&rects)       ─┐
total::<Circle>(&circles)   ─┼─▶ one compiled copy per type actually used
total::<Square>(&squares)   ─┘   (monomorphization: as fast as hand-written code)
```

The checking happens once, against the signature. If the body uses something the bounds do not promise, the generic function itself fails to compile, even if no one calls it yet. That is the main difference from C++ templates.

## Why Rust does it this way

- **Java and C#** have interfaces, but a class must list them when it is written, so you cannot make an existing type (say, `String`) implement your new interface. Java's generics are erased at run time and work only with boxed objects. Rust lets you implement your trait for types you did not write (within the orphan rule, lesson section "Whose trait, whose type: the orphan rule"), and generic code works directly on unboxed values.
- **C++ templates** are also monomorphized, but before C++20 concepts they were checked only when instantiated, which produced famously long errors deep inside library code. A Rust bound is checked where it is written, so the error points at your call.
- **Go** interfaces are satisfied implicitly by any type with the right methods, and Go added generics in 1.18. Rust requires an explicit `impl`, so implementing a trait is a deliberate statement of meaning, not an accident of method names.
- **Python** relies on duck typing: anything with an `area` method works, and a missing method is a run-time `AttributeError`. In Rust that is a compile error.

The costs of monomorphization are compile time and binary size, since each instantiation is a separate copy. When you need one compiled function that handles many types at run time, Rust offers trait objects (`dyn Trait`), which the lesson previews in "A first look at Box\<dyn Trait\>".

## Before the exercises

**Glob imports bring traits into scope.** The tests call `Rect { w: 3.0, h: 4.0 }.area()`. That only works where the `Shape` trait is in scope (lesson section "Calling a trait method needs the trait in scope"). The tests start with `use basics_10_traits_generics::exercises::*;`, and a glob import brings in traits too, so the methods are visible.

**Closures and the `Fn` bound.** Exercise 5 takes `key: F` with `F: Fn(&T) -> K`. A **closure** is an anonymous function written `|args| body`; it can use variables from the place where it is written. Every closure has its own unique type that you cannot write down, so a function that accepts "any closure of this shape" has to be generic over it, and the `Fn(...) -> ...` bound describes the shape: what it takes and what it returns. Inside the function you call it like any function, `key(item)`.

```rust
fn apply_twice<F>(f: F, x: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    f(f(x)) // a bound like this lets you call `f` like a function
}

fn main() {
    let offset = 10;
    let add = |n| n + offset;                  // captures `offset` from the scope
    println!("{}", apply_twice(add, 1));       // 21
    println!("{}", apply_twice(|n| n * n, 3)); // 81
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example p01_closures_and_fn_bounds`

There are three such traits. `Fn` closures can be called many times through a shared reference; `FnMut` closures may change what they captured, so calling them needs `mut`; `FnOnce` closures may consume what they captured and can be called only once. `max_by_key` calls `key` once per item and does not need to mutate it, so `Fn` is the natural bound. The advanced part of the course covers closures in depth.

**Bounds bring their supertraits with them.** With only `K: Ord`, the body can still write `k > *best_k`. That is because `Ord` is declared as `trait Ord: Eq + PartialOrd`: anything that is `Ord` must also be `PartialOrd`, which is the trait behind `<` and `>`. A bound on a trait gives you its supertraits' methods too.

**Format specifiers.** Exercises 1 and 2 are graded on exact strings, so the details of `format!` matter:

```rust
let side = 2.0_f64;
println!("{side}");                      // 2: Display drops a zero fraction
println!("{side:?}");                    // 2.0: Debug keeps it
println!("{:.2}", std::f64::consts::PI); // 3.14: two decimals, rounded
println!("{:.2}", 12.566_f64);           // 12.57
println!("{:02}", 5);                    // 05: width 2, padded with zeros
let sign = "-";
println!("{sign}${}.{:02}", 0, 5);       // -$0.05: `$` is an ordinary character
```

▶ Run: `cargo run -p basics-10-traits-generics --example p02_format_specs`

So `format!("{}", self.side)` gives `"square of side 2"` for a side of `2.0` and `"square of side 1.5"` for `1.5`, exactly what the tests expect, while `{:.2}` gives the fixed two decimals that `describe` needs (`"circle with area 3.14"`). `std::f64::consts::PI` is the standard constant for pi; writing `3.14` yourself would fail the circle tests and trips a Clippy lint.

**Implementing `Display` gives you `to_string`.** The `Money` tests call `.to_string()` and use `{m}` inside `format!`. Both come from your one `fmt` method, through the standard library's blanket impl of `ToString` for every type that implements `Display` (lesson section "Trait bounds and impl Trait"). Inside `fmt`, `write!(f, ...)` takes the same format string syntax as `format!`.

**Writing an iterator as a small state machine.** `Collatz` stores `next: Option<u64>`: the term to yield on the following call, or `None` when the sequence is over. Each call to `next` reads that state, computes the state for the call after, and returns the current term. Two details:

- `let current = self.next?;` works because `Option<u64>` is `Copy`, so `?` copies the value out of `self`. With a non-`Copy` field such as `Option<String>` the same line is E0507 ("cannot move out of `self.next` which is behind a mutable reference"), and you would reach for `self.next.take()`.
- The general `Iterator` contract allows an iterator to return `Some` again after a `None`. The test `ex4_stays_finished` asks for more: once finished, `next` must keep returning `None`. Storing `None` in the state does that naturally.

`checked_mul` and `checked_add` return `None` instead of overflowing, and `and_then` chains two such steps (lesson 8's combinators), which is how "the iterator ends if the next term would overflow `u64`" turns into one expression. Because `Collatz` implements `Iterator`, the tests can call `collect`, `count`, `max` and `filter` on it without you writing any of them (lesson section "Every adapter for free").

**`&'static str` in a test struct.** The `City` struct in the exercise 5 tests has a field `name: &'static str`. `'static` means the reference is valid for the whole program, which string literals are. It lets a struct hold a literal without a lifetime parameter.

## Words to know

- **type parameter**: a placeholder type in a definition, like the `T` in `Pair<T>`.
- **trait**: a named set of method signatures (and optional default bodies) that types can implement.
- **bound**: a requirement on a type parameter, written `T: Trait`, `impl Trait` or in a `where` clause.
- **supertrait**: a trait that another trait requires; `Ord` requires `Eq` and `PartialOrd`.
- **default method**: a trait method with a body that implementors get unless they override it.
- **associated type**: a type named inside a trait and chosen by each impl, like `Iterator`'s `Item`.
- **blanket impl**: an impl for every type that meets a bound, such as the standard `ToString` impl for every `T: Display`.
- **monomorphization**: generating a separate copy of generic code for each concrete type used.
- **orphan rule**: you may implement a trait for a type only if your crate defines the trait or the type.
- **closure**: an anonymous function that can capture variables; it implements `Fn`, `FnMut` or `FnOnce`.
- **trait object** (`dyn Trait`): a value whose concrete type is chosen at run time, used behind a pointer.

## Common misconceptions

- **"A trait is an interface, so `&[S]` with `S: Shape` holds any shapes."** A type parameter stands for *one* type per call. A slice of `S` holds only `Rect`s, or only `Circle`s:

  ```rust
  trait Shape { fn area(&self) -> f64; }
  struct Sq(f64);
  struct Circ(f64);
  impl Shape for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
  impl Shape for Circ { fn area(&self) -> f64 { 3.0 * self.0 * self.0 } }

  fn total<S: Shape>(shapes: &[S]) -> f64 {
      shapes.iter().map(|s| s.area()).sum()
  }

  fn main() {
      let t = total(&[Sq(1.0), Circ(1.0)]); // error[E0308]: mismatched types
      println!("{t}");
  }
  ```

  ▶ Must fail with E0308: [snippets/p03_generic_slice_one_type.rs](snippets/p03_generic_slice_one_type.rs)

  For a mixed collection you need trait objects, such as `Vec<Box<dyn Shape>>`.
- **"Generics are slow because they are flexible."** Generic code is compiled per type and runs as fast as code written for that type. The run-time cost belongs to `dyn Trait`, and it is small.
- **"Bounds are optional hints."** Without a bound, the body cannot call any method or operator on `T` at all, not even `>` or `{}`.
- **"Traits are inheritance."** A default method can call other methods of the same trait, but there are no fields, no `super` calls and no overriding of another type's behaviour. Shared data goes in a struct field, not a base class.
- **"`impl Trait` in an argument and in a return mean the same thing."** In an argument, the *caller* picks the type. In a return, the *function* picks one hidden type, and every path must return that same type.
- **"`Iterator::max_by_key` would solve exercise 5."** It keeps the *last* of several equal maxima; the exercise wants the first (the README hint points this out).

## Where to go next

- [The Book: Generic Types, Traits, and Lifetimes](https://doc.rust-lang.org/book/ch10-00-generics.html)
- [The Book: Closures](https://doc.rust-lang.org/book/ch13-01-closures.html)
- [The Reference: Traits](https://doc.rust-lang.org/reference/items/traits.html)
- [std: `std::fmt` (format string syntax)](https://doc.rust-lang.org/std/fmt/index.html)
- [std: the `Iterator` trait](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
