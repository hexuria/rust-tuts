# Primer: Structs, enums and pattern matching

*This primer gives you a way to think about structs and enums as "and" and "or" types, the reasons Rust builds its data modelling on them, and the APIs the exercises use that the lesson only shows in passing. The lesson itself follows.*

## The big picture

So far your programs have used built-in types: integers, `String`, `Vec`, tuples. Real programs need types that mean something in their domain: a temperature, a traffic light, a parsed command, an order. Rust gives you two tools for that, and almost every type you will ever define is built from them:

- a **struct** groups several values that exist *together* (an order has items **and** a payment id),
- an **enum** says a value is *exactly one of* several alternatives, each with its own data (an order is a cart **or** paid **or** shipped **or** cancelled).

Pattern matching is the third piece. Construction syntax builds a value from parts; a pattern takes a value apart again and asks "which alternative is this, and what is inside?". `match` checks that you answered for every alternative.

Methods (`impl` blocks) attach behaviour to these types. There are no classes and no inheritance: data lives in the type definition, behaviour lives in `impl` blocks, and sharing behaviour between types is the job of traits (lesson 10).

## Mental model

Count the possible values of a type. A struct **multiplies**, an enum **adds**:

```text
struct Pair { on: bool, light: Light }   2 x 3 = 6 possible values
enum Light { Red, Green, Yellow }        1 + 1 + 1 = 3 possible values
Option<Light>                            3 + 1 = 4 possible values (None, or one of 3)
```

That is why structs are called **product types** and enums **sum types**. The counting is not trivia: the lesson section "Modelling state with enums: make illegal states unrepresentable" is about making the count match reality. A struct with three `bool` flags has 8 states even if only 4 make sense; an enum with 4 variants has exactly 4.

In memory, an enum is a tag that says which variant is live, plus enough room for the largest variant:

```text
enum Order (exercise 4)
┌─────┬─────────────────────────────────────────────┐
│ tag │ Cart     { items }                           │
│     │ Paid     { items, payment_id }               │  only one of these
│     │ Shipped  { items, tracking }                 │  rows is ever present
│     │ Cancelled                                    │
└─────┴─────────────────────────────────────────────┘
```

You cannot read the tag or a variant's fields directly. The only way in is a pattern (`match`, `if let`, `let else`), which checks the tag and hands you the fields in one step. So "read `tracking` from a cart" is not a run-time bug you have to remember to avoid: there is no syntax for it.

## Why Rust does it this way

Most mainstream languages have product types (C structs, Java and Python classes, Go structs) but no real sum types:

- **C** has `enum` (just named integers) and `union` (overlapping storage with no tag). People build tagged unions by hand, and nothing stops code from reading the wrong member.
- **Java** before records and sealed classes modelled alternatives with class hierarchies or `null` fields; **Go** uses interfaces or constants with `iota`. Either way, the compiler cannot tell you that a `switch` forgot a case.
- **TypeScript** discriminated unions and **Haskell, OCaml or Swift** enums are the close relatives. Rust took its enums and `match` from the ML family of languages.

What Rust gains: illegal combinations do not type-check, `match` must be exhaustive (E0004 lists what you missed), and adding a variant later makes the compiler point at every `match` that needs updating, unless a `_` arm swallows it. What it costs: you write the cases out instead of reaching for a `null` field, and a new variant can mean touching many functions. Rust also has no inheritance, so "a `Paid` order is a kind of `Order`" is expressed with a variant, not a subclass.

## Before the exercises

The exercises give you the type definitions and ask for the methods. These are the pieces they rely on that the lesson does not spell out.

**`pub` everywhere, and why.** The tests live in `tests/exercises.rs`, which is compiled as a separate crate. It can only see items marked `pub`. That is why the types read `pub struct Celsius(pub f64);`: the second `pub` makes the tuple field `.0` visible, so the tests can build `Celsius(100.0)` and read `back.0`. Lesson 11 covers visibility; for now, keep every `pub` the stubs already have.

**Floating-point equality.** `Celsius` derives `PartialEq`, so `assert_eq!` compares the `f64` inside exactly. The test values (100, 0, -40 degrees) happen to convert without rounding, so exact comparison works there. Most values do not round-trip exactly, which is why `ex1_round_trip` compares with a tolerance instead:

```rust
let c = 0.1_f64;
let f = c * 9.0 / 5.0 + 32.0;
let back = (f - 32.0) * 5.0 / 9.0;
println!("{f}");                         // 32.18
println!("{back}");                      // 0.09999999999999984
println!("{}", back == c);               // false
println!("{}", (back - c).abs() < 1e-9); // true
```

▶ Run: `cargo run -p basics-07-structs-enums --example p01_float_round_trip`

This is also why the types derive `PartialEq` and `PartialOrd` but not `Eq`, `Ord` or `Hash`: `f64` has `NaN`, which is not equal to itself (the lesson section "Derives, Debug formatting and the newtype pattern" shows the error you get).

**`Debug` output is part of the contract.** The tests format values with `{:?}`. For a derived `Debug`, a unit variant prints its name (`Red`) and a tuple struct prints like a call (`Fahrenheit(212.0)`; a whole-number `f64` keeps its `.0`). `ex2_four_steps_from_red` builds the string `"Red(30) Green(25) Yellow(5) Red(30)"` this way, so you get it for free from the derive.

**Splitting text into words.** Exercise 3 needs words, not characters. `str::split_whitespace` splits on any run of whitespace and drops leading and trailing whitespace, which `split(' ')` does not. `collect()` turns the resulting iterator into a `Vec<&str>` (the type annotation tells it which collection to build), and `as_slice()` turns the `Vec` into a `&[&str]` so you can use slice patterns on it. `join(" ")` goes the other way and glues a slice of `&str` back into one `String`.

```rust
let line = "  take   old    map ";
let parts: Vec<&str> = line.split(' ').collect();
println!("{}", parts.len());   // 11: empty strings between the spaces
let words: Vec<&str> = line.split_whitespace().collect();
println!("{words:?}");         // ["take", "old", "map"]
match words.as_slice() {
    ["drop", ..] => println!("dropping"),
    [verb, rest @ ..] => println!("{verb}: {}", rest.join("+")), // take: old+map
    [] => println!("nothing"),
}
```

▶ Run: `cargo run -p basics-07-structs-enums --example p02_split_and_slice_patterns`

A string literal in a slice pattern compares by value, so `["drop", ..]` matches when the first word is `"drop"`. Because the slice holds `&str` and you match through a reference, a binding like `verb` gets type `&&str`. Printing and comparing see through the extra `&`; to match it against literals again, dereference once (`match *verb { ... }`), as the solution's comment explains. `rest @ ..` binds the remaining elements as a sub-slice, which may be empty.

**`Result` as a two-way return.** Exercise 4 returns `Result<Order, Order>`. `Result<T, E>` is an enum from the standard library with two variants, `Ok(T)` for success and `Err(E)` for failure. Lesson 8 is all about it; here you only need to build it and know what the tests call on it. Using the same type on both sides is a deliberate trick: a rejected transition hands the unchanged order back instead of losing it.

```rust
fn halve(n: u32) -> Result<u32, u32> {
    if n % 2 == 0 { Ok(n / 2) } else { Err(n) } // Err hands the input back
}

fn main() {
    println!("{:?}", halve(10));       // Ok(5)
    println!("{:?}", halve(7));        // Err(7)
    println!("{}", halve(7).is_err()); // true
    let n = halve(10).unwrap();        // Ok: take the value out (Err would panic)
    match halve(n) {
        Ok(half) => println!("half is {half}"),
        Err(odd) => println!("{odd} is odd"), // 5 is odd
    }
}
```

▶ Run: `cargo run -p basics-07-structs-enums --example p03_result_basics`

**Consuming methods and `clone()` in the tests.** `pay`, `ship` and `cancel` take `self` by value, so each call uses up the order. That is why the tests write `shipped.clone().ship("T2")` when they still need `shipped` afterwards for the comparison. Inside such a method, `match self` owns the value, so a pattern like `Order::Cart { items }` moves the `Vec` out with no copying. `Light::next(self)` also takes `self`, but `Light` is `Copy`, so the caller's value is copied, not used up.

**Small conversions.** `"rusty key".into()` and `payment_id.to_string()` both turn a `&str` into a `String`. In `tracking(&self) -> Option<&str>`, the field binds as `&String` and `Some(tracking)` still type-checks, because deref coercion turns `&String` into `&str` where the expected type is known (lesson 6, section "Slices, deref coercion and auto-ref in method calls").

**Test idioms.** `for (input, dir) in [("go n", Direction::North), ...]` iterates an array of tuples by value and destructures each one. `assert_eq!(a, b, "input {input:?}")` adds a message that is printed only when the assertion fails, so you can see which input broke.

## Words to know

- **product type**: a type that holds several values at once (struct, tuple).
- **sum type** (tagged union): a type that holds exactly one of several alternatives (enum).
- **variant**: one alternative of an enum; it can be unit-like, tuple-like or struct-like.
- **discriminant** (tag): the hidden value that records which variant is live.
- **pattern**: a shape that a value is tested against, which can also bind parts of it to names.
- **exhaustive**: covering every possible value; `match` must be.
- **refutable / irrefutable**: a pattern that can fail to match (`Some(x)`) versus one that always matches (`(a, b)`, `x`).
- **guard**: an `if` condition after a pattern; guarded arms do not count towards exhaustiveness.
- **receiver**: the `self`, `&self` or `&mut self` parameter of a method.
- **associated function**: a function in an `impl` block with no receiver, called as `Type::name()`.
- **newtype**: a tuple struct with one field, used to give a value its own type (`Celsius(f64)`).
- **derive**: `#[derive(...)]`, which asks the compiler to write standard trait impls for you.

## Common misconceptions

- **"Rust enums are C enums."** Only fieldless enums behave like named integers, and only they can be cast with `as`. In general a variant carries data, and you get at it with a pattern.
- **"`match` falls through like `switch`."** It never does. The first matching arm runs and the `match` is done; there is no `break`.
- **"A variant is a type."** `Order::Paid` is a constructor, not a type you can name in a signature. The lesson's quiz in "Enums with data, and enum methods" shows the error.
- **"A literal pattern matches a `String`."** Literal patterns have type `&str`, so matching a `String` directly is a type error. Match on `s.as_str()` instead:

  ```rust
  fn main() {
      let s = String::from("go");
      match s {
          "go" => println!("going"), // error[E0308]: mismatched types
          _ => println!("staying"),
      }
  }
  ```

  ▶ Must fail with E0308: [snippets/p04_string_vs_literal_pattern.rs](snippets/p04_string_vs_literal_pattern.rs)
- **"A name in a pattern compares against that variable."** A plain identifier always binds a new name and matches anything. Compare with a guard or a `const`; the lesson's quiz in "match: exhaustiveness, bindings, guards and @" shows the surprise.
- **"All methods go in one `impl` block next to the struct."** A type can have any number of `impl` blocks, and the struct definition holds no methods at all.
- **"`_` is a harmless shortcut."** On your own enums it turns "you forgot the new variant" from a compile error into silent behaviour. The traffic light exercise forbids it for that reason.

## Where to go next

- [The Book: Using Structs to Structure Related Data](https://doc.rust-lang.org/book/ch05-00-structs.html)
- [The Book: Enums and Pattern Matching](https://doc.rust-lang.org/book/ch06-00-enums.html)
- [The Book: Patterns and Matching](https://doc.rust-lang.org/book/ch19-00-patterns.html)
- [The Reference: Patterns](https://doc.rust-lang.org/reference/patterns.html)
- [std: `Result`](https://doc.rust-lang.org/std/result/enum.Result.html)
