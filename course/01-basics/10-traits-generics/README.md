*Rust Basics · Deep dive 10 of 12*

# Traits and generics, a first look

Generics let one piece of code work with many types, and traits describe what those types must be able to do. Together they replace copy-pasted functions with one definition the compiler checks once. This deep dive is a beginner's tour: generic functions, structs and enums, defining and implementing traits, trait bounds, the standard traits you derive or write by hand, your own iterator, and `From`/`Into`. The Advanced part goes much deeper in [Traits and generics, all the way down](../../02-advanced/02-traits-generics/README.md) and [Trait objects](../../02-advanced/03-trait-objects/README.md). Every code block is backed by a file in this crate that is checked with rustc 1.97 on the 2024 edition; you can also try them in the [Rust Playground](https://play.rust-lang.org/).

**Sections:** [1 · Why generics](#s1) · [2 · Generic structs & enums](#s2) · [3 · Defining a trait](#s3) · [4 · Default methods](#s4) · [5 · Trait bounds & impl Trait](#s5) · [6 · Derive or implement](#s6) · [7 · Your own Iterator](#s7) · [8 · From and Into](#s8) · [Exercises](#ex) · [Cheat sheet](#recap)

## How to use this lesson

- Every runnable code block is an example in [`examples/`](examples/). The line under each block gives the command, for example `cargo run -p basics-10-traits-generics --example s01_largest_generic`.
- Every block that is meant to fail to compile is a file in [`snippets/`](snippets/) whose header names the error it must produce. To see the full compiler message, run `rustc --edition 2024 snippets/<name>.rs`.
- Quiz answers link to the file that proves them, so open the answer first.
- The exercises are in [`src/exercises.rs`](src/exercises.rs). Run `cargo test -p basics-10-traits-generics` until it passes. Reference solutions are in [`src/solutions.rs`](src/solutions.rs) (`cargo test -p basics-10-traits-generics --features solutions`).
- `cargo xtask check course/01-basics/10-traits-generics` checks every example, snippet and test of this lesson.

<a id="s1"></a>

## Why generics: removing duplication

Here are two functions that find the largest value in a slice. They differ only in the type they work on:

```rust
fn largest_i32(list: &[i32]) -> i32 {
    let mut largest = list[0];
    for &item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn largest_char(list: &[char]) -> char {
    let mut largest = list[0];
    for &item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s01_duplicated_largest` (its `main` prints `100` and `y`)

A generic function replaces the concrete type with a *type parameter*, conventionally a short name like `T`, declared in angle brackets after the function name. The caller's argument decides what `T` is:

```rust
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    println!("{}", largest(&[34, 50, 25, 100, 65]));   // 100   (T = i32)
    println!("{}", largest(&['y', 'm', 'a', 'q']));    // y     (T = char)
    println!("{}", largest(&[1.5, -2.0, 0.25]));       // 1.5   (T = f64)
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s01_largest_generic`

Read `<T: PartialOrd + Copy>` as "for any type `T` that can be compared with `<`/`>` and copied". The part after the colon is a **trait bound**. Each bound earns its place:

**Without any bound**, the compiler knows nothing about `T`, so it refuses `>`:

```rust
fn largest<T>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list {
        if item > largest {        // error[E0369]: binary operation `>` cannot be applied to type `T`
            largest = item;
        }
    }
    largest
}
```

▶ Must fail with E0369: [snippets/s01_largest_without_bound.rs](snippets/s01_largest_without_bound.rs)

```text
error[E0369]: binary operation `>` cannot be applied to type `T`
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
1 | fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> T {
  |             ++++++++++++++++++++++
```

The compiler checks a generic body against its bounds only, never against the types you happen to call it with. If the body compiles, it works for every type that meets the bounds.

**With `PartialOrd` but no `Copy`**, the comparison is fine, but `let mut largest = list[0];` tries to take a `T` out of a slice you only borrowed. For an `i32` that is a copy; for a `String` it would be a move, and you can't move out of something borrowed. Here is the smallest version of that problem:

```rust
fn first<T: PartialOrd>(list: &[T]) -> T {
    list[0]                        // error[E0508]: cannot move out of type `[T]`, a non-copy slice
}
```

▶ Must fail with E0508: [snippets/s01_move_out_without_copy.rs](snippets/s01_move_out_without_copy.rs)

`Copy` fixes it for simple values. Another fix works for every comparable type: return a reference into the slice instead of a copy.

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    let words = vec![String::from("pear"), String::from("fig"), String::from("plum")];
    println!("{}", largest(&words));          // plum
    println!("{}", largest(&[3, 9, 2]));       // 9
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s01_largest_ref`

Generics cost nothing at run time. The compiler generates a separate copy of `largest` for each type it is used with (`largest::<i32>`, `largest::<char>`, ...), a process called *monomorphization*, described in [Generics and monomorphization](../../02-advanced/02-traits-generics/README.md#s1).

**Quiz:** With `fn largest<T: PartialOrd + Copy>(list: &[T]) -> T` as above, which call compiles?

- **A.** `largest(&[String::from("pear"), String::from("fig")])`
- **B.** `largest(&[1u8, 2])`
- **C.** `largest(&[1, 2.5])`

<details>
<summary>Answer</summary>

**B.** `largest(&[1u8, 2])`

Right. `u8` is both `PartialOrd` and `Copy`, so it prints `2`. **A** fails with E0277, ``the trait bound `String: Copy` is not satisfied``: `String` can be compared but not copied. **C** fails before the call is even checked, because an array's elements must all have one type, and `1` and `2.5` don't (E0308).

▶ Run: `cargo run -p basics-10-traits-generics --example quiz_s01_largest_of_bytes`

▶ Must fail with E0277: [snippets/quiz_s01_largest_of_strings.rs](snippets/quiz_s01_largest_of_strings.rs)

</details>

### Pitfalls

- `list[0]` panics on an empty slice. A sturdier signature returns `Option<&T>`; the standard library's `iter().max()` does exactly that (for `Ord` types).
- Bounds are not optional decoration: every operation in the body needs a bound that provides it. The compiler's `help:` line usually names the missing trait.
- Don't reach for generics when a single concrete type will do. Generic code is harder to read; use it when you really have several types.

<a id="s2"></a>

## Generic structs, enums and their impl blocks

Structs and enums take type parameters the same way. The parameter goes after the type name and can then be used for fields:

```rust
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

// Methods for every Point<T>: `impl<T>` declares T, then `Point<T>` uses it.
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// Methods only for Point<f64>: no type parameter to declare.
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

fn main() {
    let integer = Point { x: 5, y: 10 };       // Point<i32>
    let float = Point { x: 3.0, y: 4.0 };      // Point<f64>
    let words = Point { x: "left", y: "right" }; // Point<&str>

    println!("{} {} {}", integer.x(), float.x(), words.x()); // 5 3 left
    println!("{}", float.distance_from_origin());           // 5
    println!("{words:?}");                                   // Point { x: "left", y: "right" }
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s02_generic_point`

(`Display` prints the `f64` value `3.0` as `3`; `Debug` would print `3.0`.)

Three rules come out of this example:

**1. One parameter means one type.** Both fields are `T`, so `x` and `y` must agree:

```rust
let wont_work = Point { x: 5, y: 4.0 };   // error[E0308]: mismatched types
```

▶ Must fail with E0308: [snippets/s02_point_mixed_types.rs](snippets/s02_point_mixed_types.rs)

**2. `impl<T>` declares the parameter.** In `impl<T> Point<T>`, the first `<T>` introduces a new type parameter and the second uses it. Leave the first one out and the compiler looks for a real type called `T`:

```rust
impl Point<T> {                    // error[E0425]: cannot find type `T` in this scope
    fn x(&self) -> &T {
        &self.x
    }
}
```

▶ Must fail with E0425: [snippets/s02_impl_without_type_param.rs](snippets/s02_impl_without_type_param.rs)

Its `help:` line shows the fix: `impl<T> Point<T> {`.

**3. An impl for one concrete type adds methods only to that type.** `distance_from_origin` needs `powi` and `sqrt`, which exist on `f64`, so it lives in `impl Point<f64>`. A `Point<i32>` simply doesn't have it:

```rust
let p = Point { x: 3, y: 4 };
println!("{}", p.distance_from_origin());   // error[E0599]: no method named `distance_from_origin` found
```

▶ Must fail with E0599: [snippets/s02_distance_on_integer_point.rs](snippets/s02_distance_on_integer_point.rs)

The compiler even adds ``note: the method was found for `Point<f64>` ``.

### Several type parameters, and methods with their own

Use one parameter per independent type. A method can also introduce parameters of its own, separate from the struct's:

```rust
#[derive(Debug)]
struct Pair<X, Y> {
    left: X,
    right: Y,
}

impl<X, Y> Pair<X, Y> {
    // `mixup` takes a Pair with possibly different types X2, Y2
    fn mixup<X2, Y2>(self, other: Pair<X2, Y2>) -> Pair<X, Y2> {
        Pair { left: self.left, right: other.right }
    }
}

fn main() {
    let p1 = Pair { left: 5, right: 10.4 };      // Pair<i32, f64>
    let p2 = Pair { left: "Hello", right: 'c' };  // Pair<&str, char>
    let p3 = p1.mixup(p2);                        // Pair<i32, char>
    println!("{p3:?}");                           // Pair { left: 5, right: 'c' }
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s02_two_type_params`

### Generic enums

You have used two generic enums since the first lessons. Their definitions in the standard library are just this:

```rust
pub enum Option<T> {
    Some(T),
    None,
}

pub enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

▶ Both definitions are compiled inside the next example, `s02_generic_enums`.

Your own generic enums and their `impl` blocks work exactly like generic structs:

```rust
#[derive(Debug)]
enum Either<L, R> {
    Left(L),
    Right(R),
}

impl<L, R> Either<L, R> {
    fn is_left(&self) -> bool {
        matches!(self, Either::Left(_))
    }

    fn flip(self) -> Either<R, L> {
        match self {
            Either::Left(l) => Either::Right(l),
            Either::Right(r) => Either::Left(r),
        }
    }
}

fn main() {
    let a: Either<i32, &str> = Either::Left(7);
    let b: Either<i32, &str> = Either::Right("seven");
    println!("{} {}", a.is_left(), b.is_left());   // true false
    println!("{:?}", a.flip());                     // Right(7)
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s02_generic_enums` (the example also defines the two std enums inside a module, so they don't clash with the real ones)

`flip` shows that a method's return type can rearrange the parameters: an `Either<i32, &str>` becomes an `Either<&str, i32>`.

**Quiz:** With `impl Point<f64> { fn distance_from_origin(&self) -> f64 { .. } }` as above, what does this do?

```rust
let p = Point { x: 6.0, y: 8.0 };
println!("{}", p.distance_from_origin());
```

- **A.** Prints `10`
- **B.** E0599: the compiler can't tell whether `p` is a `Point<f32>` or a `Point<f64>`
- **C.** E0282: type annotations needed

<details>
<summary>Answer</summary>

**A.** Prints `10`

Right. A float literal without a suffix is `f64` unless something forces another type, just as an integer literal defaults to `i32`. So `p` is a `Point<f64>` and the method exists. With `x: 6.0f32` you would get E0599.

▶ Run: `cargo run -p basics-10-traits-generics --example quiz_s02_float_literals_are_f64`

</details>

### Pitfalls

- `impl<T> Point<T>` and `impl Point<f64>` can coexist, but they must not define the same method name for overlapping types. A method defined in both would be ambiguous for `Point<f64>`.
- Too many type parameters make a type hard to use. If you need more than two or three, the type probably does too much.
- More on specific instantiations and inference failures (`E0282`, the turbofish `::<>`) is in [Generics and monomorphization](../../02-advanced/02-traits-generics/README.md#s1).

<a id="s3"></a>

## Defining a trait and implementing it

A **trait** names a set of methods that several types can provide. It is how Rust says "these types share a behaviour", similar to interfaces in other languages. Define one with `trait`, listing method signatures that end with `;`:

```rust
pub trait Summary {
    fn summarize(&self) -> String;
}

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

pub struct Post {
    pub username: String,
    pub content: String,
    pub reply: bool,
}

impl Summary for Post {
    fn summarize(&self) -> String {
        let kind = if self.reply { "replied" } else { "posted" };
        format!("@{} {kind}: {}", self.username, self.content)
    }
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s03_summary_trait` (its `main` builds one of each and prints `Crab wins race, by Ferris (Olympia)` and `@rustlang posted: 1.97 is out`)

`impl Summary for NewsArticle` reads "here is how `NewsArticle` does `Summary`". The method signatures must match the trait exactly, and every method without a default body (Section 4) must be there:

```rust
impl Summary for Post {}           // error[E0046]: not all trait items implemented, missing: `summarize`
```

▶ Must fail with E0046: [snippets/s03_missing_trait_method.rs](snippets/s03_missing_trait_method.rs)

### Calling a trait method needs the trait in scope

A trait's methods are only visible where the trait itself is in scope. If `Summary` lives in a module and you forget to import it, the method seems not to exist:

```rust
mod news {
    pub trait Summary {
        fn summarize(&self) -> String;
    }

    pub struct Post {
        pub username: String,
    }

    impl Summary for Post {
        fn summarize(&self) -> String {
            format!("@{}", self.username)
        }
    }
}

// use news::Summary;   // the fix

fn main() {
    let p = news::Post { username: String::from("ferris") };
    println!("{}", p.summarize());   // error[E0599]: no method named `summarize` found for struct `Post`
}
```

▶ Must fail with E0599: [snippets/s03_trait_not_in_scope.rs](snippets/s03_trait_not_in_scope.rs)

The compiler spells out the fix: ``help: trait `Summary` which provides `summarize` is implemented but not in scope; perhaps you want to import it``, followed by `use crate::news::Summary;`. Traits in the prelude (`Clone`, `Iterator`, `ToString`, ...) are always in scope, which is why you never import those. Modules and `use` are the topic of the [next lesson](../11-modules-cargo/README.md).

### Whose trait, whose type: the orphan rule

You may write `impl Trait for Type` when **the trait or the type is defined in your crate**. Both directions are useful:

```rust
use std::fmt;

pub trait Summary {
    fn summarize(&self) -> String;
}

// Your trait, someone else's type: allowed.
impl Summary for Vec<String> {
    fn summarize(&self) -> String {
        format!("{} items, first: {}", self.len(), self.first().map_or("none", |s| s.as_str()))
    }
}

pub struct Post {
    pub username: String,
    pub content: String,
}

// Someone else's trait, your type: allowed.
impl fmt::Display for Post {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@{}: {}", self.username, self.content)
    }
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s03_trait_on_foreign_type` (prints `2 items, first: write` and `@ferris: hi`)

What you can't do is implement a foreign trait for a foreign type, such as `Display` for `Vec<String>`. Both belong to the standard library:

```rust
use std::fmt;

impl fmt::Display for Vec<String> {   // error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.join(", "))
    }
}

fn main() {}
```

▶ Must fail with E0117: [snippets/s03_orphan_rule.rs](snippets/s03_orphan_rule.rs)

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
  = note: impl doesn't have any local type before any uncovered type parameters
  = note: define and implement a trait or new type instead
```

This is the **orphan rule**. Without it, two crates could both implement `Display for Vec<String>` differently, and a program using both would have no way to choose. The usual workaround is the one the note suggests: wrap the foreign type in a local one (a *newtype*).

```rust
use std::fmt;

struct List(Vec<String>);   // a local type that wraps the foreign one

impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

fn main() {
    let list = List(vec![String::from("a"), String::from("b")]);
    println!("{list}");   // [a, b]
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s03_newtype_workaround`

The exact rule (with generic parameters, `&T` and `Box<T>`) is in [The orphan rule](../../02-advanced/02-traits-generics/README.md#s5), and the newtype idea gets its own lesson in [Newtype](../../03-patterns/01-newtype/README.md).

**Quiz:** Your crate defines a trait `Checksum`. Which impl may your crate write?

- **A.** `impl std::fmt::Display for Vec<u8>`
- **B.** `impl Checksum for Vec<u8>`
- **C.** `impl Clone for String`

<details>
<summary>Answer</summary>

**B.** `impl Checksum for Vec<u8>`

Right. The trait is local, so the type may be anything, even a std type. **A** pairs a std trait with a std type, which is E0117. **C** is also foreign on both sides, and `String` already implements `Clone` anyway.

▶ Run: `cargo run -p basics-10-traits-generics --example quiz_s03_local_trait_on_vec`

</details>

### Pitfalls

- A method defined in a trait and a method of the same name in the type's own `impl` block can both exist. The type's own (inherent) method wins in `value.method()`; see [Disambiguation](../../02-advanced/02-traits-generics/README.md#s6) for how to call the other.
- Implementing a trait does not make its methods appear where the trait isn't imported. "Method not found" on a type you know implements the trait almost always means a missing `use`.

<a id="s4"></a>

## Default methods

A trait method can come with a body. Types that implement the trait get that body for free, and may replace it. A default method can call the other methods of the same trait, even the required ones that have no body yet. That lets a trait ask for a small core and build convenience on top:

```rust
pub trait Summary {
    fn summarize_author(&self) -> String;          // required

    fn summarize(&self) -> String {                 // default, may call other trait methods
        format!("(Read more from {}...)", self.summarize_author())
    }
}

pub struct Post {
    pub username: String,
    pub content: String,
}

impl Summary for Post {
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
    // summarize: uses the default
}

pub struct NewsArticle {
    pub headline: String,
    pub author: String,
}

impl Summary for NewsArticle {
    fn summarize_author(&self) -> String {
        self.author.clone()
    }

    fn summarize(&self) -> String {                 // overrides the default
        format!("{}, by {}", self.headline, self.summarize_author())
    }
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s04_default_methods` (a `Post` by `ferris` prints `(Read more from @ferris...)`; an article prints `Crab wins race, by Ada`)

When every method has a default, the impl block can be empty. It still has to be written: implementing a trait is always an explicit decision.

```rust
trait Greet {
    fn name(&self) -> String {
        String::from("stranger")
    }

    fn hello(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Visitor;
impl Greet for Visitor {}            // takes every default

struct Friend(String);
impl Greet for Friend {
    fn name(&self) -> String {
        self.0.clone()
    }
}

fn main() {
    println!("{}", Visitor.hello());                       // Hello, stranger!
    println!("{}", Friend(String::from("Ada")).hello());   // Hello, Ada!
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s04_all_defaults`

This is how the standard library's biggest traits stay easy to implement. `Iterator` has one required method, `next`, and dozens of default methods built on it (Section 7). `PartialEq` requires `eq` and gives you `ne`.

**Quiz:** What does this print?

```rust
trait Speak {
    fn word(&self) -> String {
        String::from("...")
    }

    fn twice(&self) -> String {
        format!("{0} {0}", self.word())
    }
}

struct Dog;

impl Speak for Dog {
    fn word(&self) -> String {
        String::from("woof")
    }
}

fn main() {
    println!("{}", Dog.twice());
}
```

- **A.** `... ...`
- **B.** `woof woof`
- **C.** Compile error: `twice` must be implemented because `word` was overridden

<details>
<summary>Answer</summary>

**B.** `woof woof`

Right. Inside a default method, `self.word()` calls the implementing type's `word`. For `Dog`, that is the override. A default body is written once but compiled for each type, so it always sees that type's methods.

▶ Run: `cargo run -p basics-10-traits-generics --example quiz_s04_default_calls_override`

</details>

### Pitfalls

- An override can't call the default it replaces: there is no `super`. If you need both, move the shared logic into another trait method or a free function.
- A default method can only use what the trait itself promises. It can't read fields, because a trait knows nothing about the implementing type's fields. Ask for them through a required method, as `summarize_author` does.
- A default method that calls itself, or two defaults that call each other while neither is overridden, recurse forever at run time. rustc warns (`function cannot return without recursing`) when a method calls itself unconditionally, but not when two methods call each other.

<a id="s5"></a>

## Trait bounds and impl Trait

A trait becomes really useful when a function accepts *any* type that implements it. There are three ways to write that, all with the same meaning for a single parameter:

```rust
use std::fmt::{Debug, Display};

// 1. impl Trait in argument position: short, reads like "anything that is a Summary"
pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

// 2. A named type parameter with an inline bound: same meaning as 1
pub fn notify_generic<T: Summary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}

// 3. A where clause: same meaning again, easier to read when bounds pile up
pub fn notify_where<T>(item: &T)
where
    T: Summary,
{
    println!("Breaking news! {}", item.summarize());
}

// Several bounds with +, inline and in a where clause
fn show_twice<T: Display + Clone>(value: &T) -> String {
    let copy = value.clone();
    format!("{value} {copy}")
}

fn describe<T, U>(t: &T, u: &U) -> String
where
    T: Display + Clone,
    U: Clone + Debug,
{
    format!("{t} and {u:?}")
}

fn main() {
    let post = Post { username: String::from("ferris") };
    notify(&post);                               // Breaking news! @ferris
    notify_generic(&post);                       // Breaking news! @ferris
    notify_where(&post);                         // Breaking news! @ferris
    println!("{}", show_twice(&7));              // 7 7
    println!("{}", describe(&"hi", &vec![1, 2])); // hi and [1, 2]
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s05_three_ways` (with `Summary` and a `Post` whose `summarize` returns `@` and the user name)

Which to choose:

| Form | Use it when |
|---|---|
| `item: &impl Summary` | one or two simple parameters; the caller never needs to name the type |
| `<T: Summary>(item: &T)` | the type must be named: used twice, in the return type, or chosen with `::<T>` |
| `where T: Summary + Clone, U: Debug` | several parameters or long bounds; keeps the signature line readable |

`+` combines bounds in every form: `&(impl Summary + Display)`, `<T: Summary + Display>`, or `where T: Summary + Display`. The parentheses are needed in the `impl` form when a `&` comes first.

Passing a type that doesn't meet the bound is caught at the call:

```rust
notify(&5);                    // error[E0277]: the trait bound `{integer}: Summary` is not satisfied
```

▶ Must fail with E0277: [snippets/s05_bound_not_satisfied.rs](snippets/s05_bound_not_satisfied.rs)

E0277 is the error you will see most with generics. It names the type, the missing trait, and the line that introduced the bound (``note: required by a bound in `notify` ``). [Reading E0277](../../02-advanced/02-traits-generics/README.md#s2) walks through the longer versions.

### Returning impl Trait

`impl Trait` also works in the return position. The function picks one concrete type, and the caller only learns "some type that implements this trait":

```rust
// The caller only knows "some type that implements Summary".
fn make_post() -> impl Summary {
    Post { username: String::from("ferris"), content: String::from("hello") }
}

// Most useful for iterators, whose real type names are long.
fn evens(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|n| n % 2 == 0)
}

fn main() {
    println!("{}", make_post().summarize());         // @ferris: hello
    let v: Vec<u32> = evens(10).collect();
    println!("{v:?}");                               // [0, 2, 4, 6, 8]
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s05_return_impl_trait` (with the `Summary` trait and a `Post` that implements it)

The real type of `evens(10)` is a `Filter` around a `Range<u32>` and a closure. Closures have types you can't even write down, so without `impl Iterator` this function could not be written at all. (The `|n| n % 2 == 0` is a closure, a small inline function; [Closures and iterators](../../02-advanced/04-closures-iterators/README.md) covers them.)

It is still **one** type, chosen by the function body. Returning a `Post` on one branch and a `NewsArticle` on another fails:

```rust
fn make(switch: bool) -> impl Summary {
    if switch {
        Post
    } else {
        NewsArticle                // error[E0308]: `if` and `else` have incompatible types
    }
}
```

▶ Must fail with E0308: [snippets/s05_return_two_types.rs](snippets/s05_return_two_types.rs)

The compiler's help points to the way out, which is the last part of this section.

### Bounds on impl blocks: conditional methods

A bound can sit on an `impl` block too. Then its methods exist only for the type arguments that meet it:

```rust
use std::fmt::Display;

struct Labeled<T> {
    label: String,
    value: T,
}

impl<T> Labeled<T> {                     // for every T
    fn new(label: &str, value: T) -> Self {
        Labeled { label: label.to_string(), value }
    }
}

impl<T: Display> Labeled<T> {            // only when T: Display
    fn show(&self) -> String {
        format!("{}: {}", self.label, self.value)
    }
}

fn main() {
    let price = Labeled::new("price", 9.5);
    println!("{}", price.show());        // price: 9.5

    let list = Labeled::new("list", vec![1, 2]);   // fine: `new` has no bound
    println!("{} {:?}", list.label, list.value);    // list [1, 2]
    // list.show();                     // error[E0599]: Vec<i32> is not Display
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s05_conditional_methods`

▶ The commented-out call fails with E0599: [snippets/s05_conditional_method_missing.rs](snippets/s05_conditional_method_missing.rs) (``the method `show` exists for struct `Labeled<Vec<{integer}>>`, but its trait bounds were not satisfied``)

The standard library uses the same idea on whole traits. It contains `impl<T: Display + ?Sized> ToString for T`, a *blanket implementation*: every type that implements `Display` gets `to_string()` without writing anything. That is why implementing `Display` for `Post` in Section 3 also gave it `post.to_string()`. Blanket impls are covered in [Blanket impls and coherence](../../02-advanced/02-traits-generics/README.md#s5).

### A first look at Box\<dyn Trait\>

Everything so far was *static*: the compiler knows the concrete type at each call and generates code for it. Sometimes you want a collection that holds several different types that share a trait, such as a feed of posts and articles. A `Vec<T>` can only hold one `T`. The answer is a **trait object**, written `dyn Summary` and usually kept in a `Box`:

```rust
fn make(switch: bool) -> Box<dyn Summary> {
    if switch {
        Box::new(Post { username: String::from("ferris") })
    } else {
        Box::new(NewsArticle { headline: String::from("Crab wins race") })
    }
}

fn main() {
    let feed: Vec<Box<dyn Summary>> = vec![
        Box::new(Post { username: String::from("rustlang") }),
        Box::new(NewsArticle { headline: String::from("1.97 released") }),
        make(true),
        make(false),
    ];
    for item in &feed {
        println!("{}", item.summarize());
    }
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s05_box_dyn_teaser` (with the trait and both types; it prints `@rustlang`, `1.97 released`, `@ferris`, `Crab wins race`)

`Box<dyn Summary>` means "a pointer to some value whose type implements `Summary`, decided at run time". Each call goes through a small table of function pointers (a *vtable*). That costs an indirect call, and not every trait can be used this way. When to choose it over generics, and the rules, are in [Trait objects](../../02-advanced/03-trait-objects/README.md), starting with [impl Trait or Box\<dyn Trait\>](../../02-advanced/03-trait-objects/README.md#s5). Smart pointers like `Box` are in [Smart pointers](../../02-advanced/05-smart-pointers/README.md).

**Quiz:** `Post` and `NewsArticle` both implement `Summary`. What happens here?

```rust
fn both<T: Summary>(a: &T, b: &T) -> String {
    format!("{} + {}", a.summarize(), b.summarize())
}

println!("{}", both(&Post, &NewsArticle));
```

- **A.** Prints `post + article`
- **B.** E0308: mismatched types
- **C.** E0277: `NewsArticle` doesn't satisfy `T: Summary`

<details>
<summary>Answer</summary>

**B.** E0308: mismatched types

Right. There is only one `T`. The first argument fixes `T = Post`, so the second must be a `&Post` too: ``expected `&Post`, found `&NewsArticle` ``. Two `impl Summary` parameters are two separate hidden type parameters, so `fn both(a: &impl Summary, b: &impl Summary)` accepts the call and prints `post + article`.

▶ Must fail with E0308: [snippets/quiz_s05_one_type_param_two_types.rs](snippets/quiz_s05_one_type_param_two_types.rs)

▶ Run: `cargo run -p basics-10-traits-generics --example quiz_s05_two_impl_trait_args`

</details>

### Pitfalls

- A function with `impl Trait` arguments can't be called with an explicit turbofish (`notify::<Post>(..)`). Use a named parameter if callers need that.
- `-> impl Trait` hides the type from callers on purpose. They can only use the trait's methods, not the concrete type's other methods or fields.
- Reach for `Box<dyn Trait>` when you really need several types at once. For a single type, generics or `impl Trait` are simpler and faster.

<a id="s6"></a>

## Derive or implement: the common std traits

Most standard traits that describe "ordinary value" behaviour can be generated with `#[derive(..)]`; the basics of derive are in [Derives and Debug formatting](../07-structs-enums/README.md#s3). Here is the full set on one type, plus a hand-written `Display`:

```rust
use std::collections::HashSet;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

// Display can't be derived: you decide what users see.
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

fn main() {
    let a = Version { major: 1, minor: 2, patch: 3 };
    let b = a;                                         // Copy: `a` is still usable
    let c = Version { major: 1, minor: 10, patch: 0 };

    println!("{a:?}");                                 // Version { major: 1, minor: 2, patch: 3 }
    println!("{a}");                                   // 1.2.3
    println!("{} {}", a == b, a < c);                  // true true (minor 2 < 10)
    println!("{}", Version::default());                // 0.0.0

    let mut all = vec![c, a, Version::default()];
    all.sort();                                        // Ord
    let names: Vec<String> = all.iter().map(|v| v.to_string()).collect();
    println!("{}", names.join(" < "));                 // 0.0.0 < 1.2.3 < 1.10.0

    let unique: HashSet<Version> = [a, b, c].into_iter().collect();   // Hash + Eq
    println!("{}", unique.len());                      // 2
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s06_derive_all`

Note that `1.10.0` sorts after `1.2.3`, because the derived order compares numbers, not text. Comparing the strings `"1.10.0"` and `"1.2.3"` would get it wrong.

### What each derive needs and does

A derive generates the obvious field-by-field implementation, so **every field must implement the same trait**. Some traits also need another trait on the type itself.

| Trait | Gives you | Derive requires | Derived behaviour |
|---|---|---|---|
| `Debug` | `{:?}`, `{:#?}` | every field `Debug` | type name, then fields |
| `Display` | `{}`, `to_string()` | no derive: write it | (yours) |
| `Clone` | `.clone()` | every field `Clone` | clones each field |
| `Copy` | implicit copies | `Clone`, every field `Copy` | bitwise copy; no `String`, `Vec`, `Box` fields |
| `PartialEq` | `==`, `!=` | every field `PartialEq` | all fields equal; for enums, same variant first |
| `Eq` | "equality is total" | `PartialEq`, every field `Eq` | no methods; rules out `f32`/`f64` fields |
| `PartialOrd` | `<`, `>`, `partial_cmp` | `PartialEq`, every field `PartialOrd` | fields compared top to bottom; enum variants in declaration order |
| `Ord` | `cmp`, `sort()`, `max()` | `Eq`, `PartialOrd`, every field `Ord` | same order as `PartialOrd` |
| `Hash` | `HashMap`/`HashSet` keys | every field `Hash` | hashes each field |
| `Default` | `T::default()` | every field `Default` | each field's default; enums need a `#[default]` variant |

Three of those requirements, as the compiler reports them:

- `#[derive(Display)]`: ``error: cannot find derive macro `Display` in this scope`` (no error code). ▶ [snippets/s06_derive_display.rs](snippets/s06_derive_display.rs)
- `#[derive(PartialEq, PartialOrd, Ord)]` without `Eq`: ``error[E0277]: the trait bound `Version: Eq` is not satisfied``. ▶ [snippets/s06_derive_ord_without_eq.rs](snippets/s06_derive_ord_without_eq.rs)
- `#[derive(PartialEq, Hash)]` on a struct with an `f64` field: ``error[E0277]: the trait bound `f64: Hash` is not satisfied``. ▶ [snippets/s06_derive_hash_with_f64.rs](snippets/s06_derive_hash_with_f64.rs)

Floats are the usual troublemaker: `NaN != NaN`, so `f64` is `PartialEq` and `PartialOrd` but neither `Eq`, `Ord` nor `Hash`. A struct with a float field can still derive the partial traits:

```rust
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum Size {
    Small,
    Medium,
    Large,
}

#[derive(Debug, PartialEq, PartialOrd)]
struct Reading {
    sensor: u8,
    value: f64,                    // f64 is PartialOrd, so PartialOrd derives; Ord would not
}

fn main() {
    println!("{}", Size::Small < Size::Large);                      // true: earlier variant is smaller
    println!("{:?}", [Size::Large, Size::Small, Size::Medium].iter().max()); // Some(Large)

    let r1 = Reading { sensor: 1, value: 99.0 };
    let r2 = Reading { sensor: 2, value: 0.5 };
    println!("{}", r1 < r2);                                         // true: sensor is compared first

    let nan = Reading { sensor: 1, value: f64::NAN };
    println!("{:?}", r1.partial_cmp(&nan));                          // None: NaN can't be ordered
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s06_derived_order`

### Writing them by hand

Write an impl yourself when the field-by-field meaning is wrong for your type. Two common cases: equality that should look at only some fields, and an order that isn't the declaration order.

```rust
use std::cmp::Ordering;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};

// Two books are the same book when the ISBN matches, whatever the title says.
#[derive(Debug, Clone)]
struct Book {
    isbn: u64,
    title: String,
}

impl PartialEq for Book {
    fn eq(&self, other: &Self) -> bool {
        self.isbn == other.isbn
    }
}

impl Eq for Book {}                      // no methods: a promise that eq is a full equivalence

impl Hash for Book {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.isbn.hash(state);           // hash exactly the fields that eq compares
    }
}

// Tasks sort by priority, highest first.
#[derive(Debug, PartialEq, Eq)]
struct Task {
    priority: u8,
    name: String,
}

impl Ord for Task {
    fn cmp(&self, other: &Self) -> Ordering {
        other.priority.cmp(&self.priority)      // reversed: high first
            .then(self.name.cmp(&other.name))   // tie-break by name
    }
}

impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))                        // always agree with Ord
    }
}

fn main() {
    let a = Book { isbn: 42, title: String::from("Rust") };
    let b = Book { isbn: 42, title: String::from("The Rust Book") };
    println!("{}", a == b);                         // true
    let shelf: HashSet<Book> = [a, b].into_iter().collect();
    println!("{}", shelf.len());                    // 1
    for book in &shelf {
        println!("kept: {}", book.title);           // kept: Rust (the first one inserted stays)
    }

    let mut tasks = vec![
        Task { priority: 1, name: String::from("lunch") },
        Task { priority: 9, name: String::from("deploy") },
        Task { priority: 9, name: String::from("backup") },
    ];
    tasks.sort();
    for t in &tasks {
        println!("{} {}", t.priority, t.name);
    }
    // 9 backup
    // 9 deploy
    // 1 lunch
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s06_by_hand`

The rules that keep hand-written impls honest (the compiler can't check them, but `HashMap`, `sort` and friends rely on them):

- **`Hash` must agree with `Eq`**: if `a == b`, then `a` and `b` must hash the same. Hash exactly the fields `eq` compares. Deriving `Hash` while hand-writing `PartialEq` breaks this easily.
- **`PartialOrd` must agree with `Ord`**: when you write `Ord`, implement `partial_cmp` as `Some(self.cmp(other))`.
- **`Ord` must agree with `Eq`**: `cmp` returns `Equal` exactly when `==` is true. `Task` derives `PartialEq` over both fields and compares both fields in `cmp`, so they agree.

Operator traits (`Add`, `Mul`, `Neg`, ...), `AsRef` and the rest of the comparison family are in [Operator and conversion traits](../../02-advanced/02-traits-generics/README.md#s7).

**Quiz:** What does this print?

```rust
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Score {
    name: String,
    points: u32,
}

let scores = vec![
    Score { name: String::from("ada"), points: 90 },
    Score { name: String::from("bob"), points: 10 },
];
let best = scores.iter().max().unwrap();
println!("{}", best.name);
```

- **A.** `ada`, because 90 is the most points
- **B.** `bob`, because `"bob"` > `"ada"`
- **C.** Compile error: `max` needs to be told which field to compare

<details>
<summary>Answer</summary>

**B.** `bob`, because `"bob"` > `"ada"`

Right. Derived `Ord` compares fields in declaration order, and `name` comes first. Points only matter when the names are equal. To rank by points, use `scores.iter().max_by_key(|s| s.points)`, swap the field order, or write `Ord` by hand.

▶ Run: `cargo run -p basics-10-traits-generics --example quiz_s06_derived_ord_field_order`

</details>

### Pitfalls

- Reordering fields of a type that derives `PartialOrd`/`Ord` silently changes its sort order. Put a comment on such types, or write the impl by hand.
- `derive(Clone)` on `struct Wrapper<T>` only implements `Clone` when `T: Clone`. Usually that is what you want; when it isn't, write the impl by hand.
- Don't derive `Copy` just because you can. It is part of your type's public API: removing it later breaks every caller that relied on implicit copies.

<a id="s7"></a>

## Implementing Iterator for your own type

`Iterator` is a trait like any other, with one required method:

```rust
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
    // ...dozens of default methods: map, filter, zip, sum, count, max, collect, ...
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s07_iterator_definition` (it puts this copy in a module and implements it for a tiny type)

`type Item;` is an **associated type**: each implementation states the one type it yields. `next` returns `Some(item)` while there are items and `None` when it is done. Here is a counter that yields 1 to 5:

```rust
struct Counter {
    count: u32,
}

impl Counter {
    fn new() -> Counter {
        Counter { count: 0 }
    }
}

impl Iterator for Counter {
    type Item = u32;                       // what next() yields

    fn next(&mut self) -> Option<Self::Item> {
        if self.count < 5 {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

fn main() {
    let mut c = Counter::new();
    println!("{:?} {:?}", c.next(), c.next());     // Some(1) Some(2)

    for n in Counter::new() {                       // for loops call next() for you
        print!("{n} ");
    }
    println!();                                     // 1 2 3 4 5

    let v: Vec<u32> = Counter::new().collect();
    println!("{v:?}");                              // [1, 2, 3, 4, 5]
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s07_counter_iterator`

`next` takes `&mut self` because producing an item changes the iterator's state. The associated type is required just like the method:

```rust
impl Iterator for Counter {        // error[E0046]: not all trait items implemented, missing: `Item`
    fn next(&mut self) -> Option<u32> {
        self.count += 1;
        Some(self.count)
    }
}
```

▶ Must fail with E0046: [snippets/s07_missing_item_type.rs](snippets/s07_missing_item_type.rs)

### Every adapter for free

Because the other methods of `Iterator` are default methods built on `next` (Section 4), writing `next` once gives `Counter` all of them:

```rust
fn main() {
    let sum: u32 = Counter::new()
        .zip(Counter::new().skip(1))    // (1, 2), (2, 3), (3, 4), (4, 5)
        .map(|(a, b)| a * b)            // 2, 6, 12, 20
        .filter(|x| x % 3 == 0)         // 6, 12
        .sum();
    println!("{sum}");                                      // 18

    println!("{:?}", Counter::new().max());                  // Some(5)
    println!("{}", Counter::new().count());                  // 5
    let evens: Vec<u32> = Counter::new().filter(|n| n % 2 == 0).collect();
    println!("{evens:?}");                                   // [2, 4]
    println!("{:?}", Counter::new().position(|n| n == 4));   // Some(3)
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s07_free_adapters` (with the same `Counter`)

This is the payoff of traits with default methods: a small required core, and a large shared library on top that works for every implementor, including types written long after the library. Iterators in depth (laziness, `IntoIterator` for your own collections, `iter::from_fn`) are in [Closures and iterators](../../02-advanced/04-closures-iterators/README.md#s6) and [Implementing your own iterators](../../02-advanced/04-closures-iterators/README.md#s7). Why `Item` is an associated type and not a parameter `Iterator<T>` is explained in [Associated types versus generic parameters](../../02-advanced/02-traits-generics/README.md#s3).

**Quiz:** With the same `impl Iterator for Counter`, what does this print?

```rust
let v: Vec<u32> = Counter { count: 2 }.skip(1).collect();
println!("{v:?}");
```

- **A.** `[3, 4, 5]`
- **B.** `[4, 5]`
- **C.** `[2, 3, 4, 5]`

<details>
<summary>Answer</summary>

**B.** `[4, 5]`

Right. Starting from `count: 2`, `next` yields 3, 4 and 5, then `None`. `skip(1)` drops the first of those, the 3.

▶ Run: `cargo run -p basics-10-traits-generics --example quiz_s07_skip_then_collect`

</details>

### Pitfalls

- Once `next` has returned `None`, callers usually stop. Most iterators keep returning `None` after that, but the trait doesn't promise it; `.fuse()` adds the promise when you need it.
- Keep `next` cheap and free of surprises: adapters call it many times. Do heavy setup in the constructor.
- If your type is a collection rather than a cursor, implement `IntoIterator` for it (or return an existing iterator from an `iter()` method) instead of making the collection itself an `Iterator`.

<a id="s8"></a>

## From and Into: conversions as traits

Conversions between types are traits too. `From<T>` says "I can be built from a `T`". Implement it once, and the standard library gives you the mirror trait `Into` through a blanket impl (`impl<T, U: From<T>> Into<U> for T`):

```rust
#[derive(Debug)]
struct Celsius(f64);

#[derive(Debug)]
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    let boiling = Fahrenheit::from(Celsius(100.0));
    println!("{boiling:?}");                       // Fahrenheit(212.0)

    // Into comes for free: std has `impl<T, U: From<T>> Into<U> for T`.
    let freezing: Fahrenheit = Celsius(0.0).into();
    println!("{freezing:?}");                      // Fahrenheit(32.0)
    println!("{}", boiling.0 - freezing.0);        // 180

    // The same pair of traits all over std:
    let s = String::from("hi");
    let t: String = "hi".into();
    let wide = i64::from(7i32);                    // lossless widening
    let n: u32 = b'A'.into();                      // u8 -> u32
    let v: Vec<u8> = "abc".into();
    println!("{s} {t} {wide} {n} {v:?}");          // hi hi 7 65 [97, 98, 99]
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s08_from_into`

Always implement `From`, never `Into` directly: you get both for the price of one. `.into()` needs to know its target type, so it appears where the type is already fixed: a `let` with a type, a function argument, a return value.

### impl Into\<T\> in a signature

A parameter of type `impl Into<String>` accepts a `&str`, a `String`, or anything else that converts into a `String`:

```rust
struct User {
    name: String,
}

impl User {
    fn new(name: impl Into<String>) -> User {
        User { name: name.into() }
    }
}

fn main() {
    let a = User::new("ada");                  // &str
    let b = User::new(String::from("grace"));  // String, moved in without a copy
    println!("{} {}", a.name, b.name);         // ada grace
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s08_impl_into_param`

You have also met `From` already without seeing it: the `?` operator calls `From::from` on the error, which is how a `ParseIntError` turns into your own error type. See [Custom errors and From](../08-errors/README.md#custom).

### From means "cannot fail, loses nothing"

The standard library implements `From` only for conversions that always succeed without losing information. `i32` to `i64` is fine; `i64` to `i32` is not, because large values don't fit:

```rust
let big: i64 = 5;
let small: i32 = big.into();   // error[E0277]: the trait bound `i32: From<i64>` is not satisfied
```

▶ Must fail with E0277: [snippets/s08_lossy_into.rs](snippets/s08_lossy_into.rs)

For conversions that can fail there is `TryFrom` (and its mirror `TryInto`), which return a `Result`:

```rust
fn main() {
    let ok = u8::try_from(200i32);
    let too_big = u8::try_from(300i32);
    println!("{ok:?}");                              // Ok(200)
    println!("{too_big:?}");                         // Err(TryFromIntError(PosOverflow))

    let small: Result<i32, _> = 5i64.try_into();     // TryInto, the mirror of TryFrom
    println!("{small:?}");                           // Ok(5)
}
```

▶ Run: `cargo run -p basics-10-traits-generics --example s08_try_from`

Prefer `TryFrom` over an `as` cast when a value might not fit: `300i32 as u8` silently gives `44`. More on `TryFrom`, `AsRef` and `Borrow` is in [From, Into and TryFrom](../../02-advanced/02-traits-generics/README.md#s7).

**Quiz:** Which line compiles?

- **A.** `let a: u64 = 7u32.into();`
- **B.** `let b: u8 = 300u16.into();`
- **C.** `let c: f64 = 1i64.into();`

<details>
<summary>Answer</summary>

**A.** `let a: u64 = 7u32.into();`

Right. Every `u32` fits in a `u64`, so `From<u32> for u64` exists. **B** fails (E0277, ``the trait bound `u8: From<u16>` is not satisfied``) because most `u16` values don't fit in a `u8`; the type decides, not the value `300`. **C** fails too (E0277, ``the trait bound `f64: From<i64>` is not satisfied``): an `f64` has 53 bits of precision, so large `i64` values would be rounded.

▶ Run: `cargo run -p basics-10-traits-generics --example quiz_s08_widening_into`

▶ Must fail with E0277: [snippets/quiz_s08_u16_into_u8.rs](snippets/quiz_s08_u16_into_u8.rs) and [snippets/quiz_s08_i64_into_f64.rs](snippets/quiz_s08_i64_into_f64.rs)

</details>

### Pitfalls

- `let x = y.into();` with no type anywhere fails with "type annotations needed": `Into` can't guess the target. Annotate the `let`, or call `Target::from(y)` instead.
- Implement `From` only for obvious, lossless conversions. If a reader would ask "how?", give it a named method (`Celsius::to_fahrenheit`) instead.
- The orphan rule applies to conversions too: `impl From<Celsius> for f64` is allowed, because your type appears as the trait's parameter, but an impl where the trait and every type are foreign, such as `impl From<u64> for Vec<u8>`, is E0117.

<a id="ex"></a>

## Exercises

Each exercise is a `todo!()` stub in [`src/exercises.rs`](src/exercises.rs). Try it first, then open the hint, then the solution. Check your work with:

```sh
cargo test -p basics-10-traits-generics
```

The reference solutions are in [`src/solutions.rs`](src/solutions.rs); `cargo test -p basics-10-traits-generics --features solutions` runs the same tests against them.

### 1. Shapes with a default describe [Warm-up]

A `Shape` trait requires `fn name(&self) -> String` and `fn area(&self) -> f64`. Give it a default method `describe` that returns `"<name> with area <area>"` with two decimals, then implement it for `Rect { w, h }` (`"rectangle"`), `Circle { r }` (`"circle"`) and `Square { side }` (`"square"`). `Square` overrides `describe` to return `"square of side 2"`. So `Rect { w: 3.0, h: 4.0 }.describe()` is `"rectangle with area 12.00"` and `Circle { r: 1.0 }.describe()` is `"circle with area 3.14"`.

<details>
<summary>Hint</summary>

The default body calls `self.name()` and `self.area()`; `{:.2}` formats a float with two decimals. `std::f64::consts::PI` is π. Only `Square`'s impl block mentions `describe`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub trait Shape {
    fn name(&self) -> String;
    fn area(&self) -> f64;

    fn describe(&self) -> String {
        format!("{} with area {:.2}", self.name(), self.area())
    }
}

impl Shape for Rect {
    fn name(&self) -> String {
        String::from("rectangle")
    }
    fn area(&self) -> f64 {
        self.w * self.h
    }
}

impl Shape for Circle {
    fn name(&self) -> String {
        String::from("circle")
    }
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
}

impl Shape for Square {
    fn name(&self) -> String {
        String::from("square")
    }
    fn area(&self) -> f64 {
        self.side * self.side
    }
    fn describe(&self) -> String {
        format!("square of side {}", self.side)
    }
}
```

Tested in [src/solutions.rs](src/solutions.rs), which also defines the three structs with `pub f64` fields. One test sums areas through a generic `fn total<S: Shape>(shapes: &[S]) -> f64`, so your impls must work behind a bound too.

</details>

### 2. Display for Money [Easy]

`struct Money { cents: i64 }`. Implement `Display` so that `1234` cents prints `$12.34`, `-5` prints `-$0.05` and `0` prints `$0.00`. It must not panic for any `i64`, including `i64::MIN`.

<details>
<summary>Hint</summary>

Split into a sign and an absolute value, then print `abs / 100` and `abs % 100` with `{:02}` so `5` becomes `05`. `i64::MIN.abs()` overflows (there is no positive `9223372036854775808` in an `i64`) and panics in debug builds; `unsigned_abs()` returns a `u64` and can't overflow.

</details>

<details>
<summary>Show solution</summary>

```rust
impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.cents < 0 { "-" } else { "" };
        let abs = self.cents.unsigned_abs(); // no overflow, even for i64::MIN
        write!(f, "{sign}${}.{:02}", abs / 100, abs % 100)
    }
}
```

Tested in [src/solutions.rs](src/solutions.rs), including `i64::MIN`, which prints `-$92233720368547758.08`. Implementing `Display` also gives `Money` a `to_string()` method through the blanket impl from Section 5; the tests use it.

</details>

### 3. A generic Pair with a conditional method [Medium]

`struct Pair<T> { x: T, y: T }`. Write `new` and `swap(self) -> Pair<T>` for every `T`. Then add `cmp_display(&self) -> String` only for types that can be compared and displayed. It returns `"largest member is x = 7"` when `x >= y`, otherwise `"largest member is y = 9"`. A `Pair<Vec<i32>>` must still have `new` and `swap`.

<details>
<summary>Hint</summary>

Use two impl blocks: `impl<T> Pair<T>` and `impl<T: PartialOrd + fmt::Display> Pair<T>`, as with `Labeled` in Section 5. `swap` takes `self` by value, so it can move both fields into the new pair without `Clone`.

</details>

<details>
<summary>Show solution</summary>

```rust
impl<T> Pair<T> {
    pub fn new(x: T, y: T) -> Self {
        Pair { x, y }
    }

    pub fn swap(self) -> Pair<T> {
        Pair {
            x: self.y,
            y: self.x,
        }
    }
}

impl<T: PartialOrd + fmt::Display> Pair<T> {
    pub fn cmp_display(&self) -> String {
        if self.x >= self.y {
            format!("largest member is x = {}", self.x)
        } else {
            format!("largest member is y = {}", self.y)
        }
    }
}
```

Tested in [src/solutions.rs](src/solutions.rs) with integers, floats, `&str` and `Vec<i32>`.

</details>

### 4. A Collatz iterator [Medium-hard]

Implement `Iterator` for `Collatz`, which yields the Collatz sequence: from `n`, the next term is `n / 2` when `n` is even and `3 * n + 1` when it is odd. It yields the start value, every term after it, and finally `1`, then `None`. `Collatz::new(6)` yields `6, 3, 10, 5, 16, 8, 4, 2, 1`; `Collatz::new(0)` yields nothing. If the next term would overflow `u64`, the sequence ends after the current term. The struct has one private field, `next: Option<u64>`, the term to yield next.

<details>
<summary>Hint</summary>

In `next`, take the current term with `let current = self.next?;` (that returns `None` when the sequence is over), compute the following term into `self.next`, then return `Some(current)`. `checked_mul` and `checked_add` return `None` on overflow, which is exactly the value `self.next` should get then. Once it works, try `Collatz::new(27).count()` and `.max()`: you wrote no code for them.

</details>

<details>
<summary>Show solution</summary>

```rust
impl Collatz {
    pub fn new(start: u64) -> Self {
        Collatz {
            next: if start == 0 { None } else { Some(start) },
        }
    }
}

impl Iterator for Collatz {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let current = self.next?;
        self.next = if current == 1 {
            None
        } else if current % 2 == 0 {
            Some(current / 2)
        } else {
            current.checked_mul(3).and_then(|n| n.checked_add(1))
        };
        Some(current)
    }
}
```

Tested in [src/solutions.rs](src/solutions.rs). The sequence from 27 has 112 terms and peaks at 9232, and `Collatz::new(u64::MAX)` yields just `u64::MAX`, because `3 * u64::MAX + 1` overflows.

</details>

### 5. max_by_key, generically [Hard]

Write `fn max_by_key<T, K, F>(items: &[T], key: F) -> Option<&T>` where `K: Ord` and `F: Fn(&T) -> K`. It calls `key` on each item and returns the item with the largest key, or `None` for an empty slice. On a tie it returns the **first** such item. `max_by_key(&["hi", "hello", "world"], |s| s.len())` is `Some(&"hello")`.

<details>
<summary>Hint</summary>

`F: Fn(&T) -> K` is a trait bound like any other: it says "`key` can be called with a `&T` and returns a `K`". Keep the best item so far together with its key in an `Option<(&T, K)>`, so each key is computed once. Replace it only when the new key is strictly greater (`>`, not `>=`); that keeps the first maximum. (The standard library's `Iterator::max_by_key` keeps the *last* maximum instead.)

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn max_by_key<T, K, F>(items: &[T], key: F) -> Option<&T>
where
    K: Ord,
    F: Fn(&T) -> K,
{
    let mut best: Option<(&T, K)> = None;
    for item in items {
        let k = key(item);
        let better = match &best {
            None => true,
            Some((_, best_k)) => k > *best_k, // `>`, not `>=`: the first maximum stays
        };
        if better {
            best = Some((item, k));
        }
    }
    best.map(|(item, _)| item)
}
```

Tested in [src/solutions.rs](src/solutions.rs) with words, structs, negative keys and an owned `String` key. `K: Ord` rules out `f64` keys, for the same reason `Ord` can't be derived for floats (Section 6). The return type borrows from `items`; lifetime elision connects the two, see [Lifetimes](../../02-advanced/01-lifetimes/README.md).

</details>

<a id="recap"></a>

## Cheat sheet

| You want | Write |
|---|---|
| one function for many types | `fn largest<T: PartialOrd + Copy>(list: &[T]) -> T` |
| a generic struct / enum | `struct Point<T> { x: T, y: T }`, `enum Either<L, R> { .. }` |
| methods for every `T` | `impl<T> Point<T> { .. }` |
| methods for one instantiation | `impl Point<f64> { .. }` |
| methods only when `T` qualifies | `impl<T: Display> Labeled<T> { .. }` |
| a shared behaviour | `trait Summary { fn summarize(&self) -> String; }` |
| implement it | `impl Summary for Post { fn summarize(&self) -> String { .. } }` |
| a default body | write the body in the trait; types may override it |
| accept any implementor | `item: &impl Summary`, `<T: Summary>(item: &T)`, or `where T: Summary` |
| several bounds | `T: Summary + Display` |
| return one hidden type | `-> impl Summary`, `-> impl Iterator<Item = u32>` |
| mix types in one collection | `Vec<Box<dyn Summary>>` (see [Trait objects](../../02-advanced/03-trait-objects/README.md)) |
| value-like behaviour | `#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]` |
| user-facing text | `impl fmt::Display for T` (no derive) |
| custom equality / order | hand-written `PartialEq` + `Hash` (agreeing), `Ord` + `partial_cmp = Some(self.cmp(other))` |
| your own iterator | `impl Iterator for T { type Item = ..; fn next(&mut self) -> Option<Self::Item> }` |
| a lossless conversion | `impl From<A> for B`; get `a.into()` for free |
| a fallible conversion | `TryFrom` / `try_into()` |
| a foreign trait on a foreign type | not allowed (E0117): wrap it in a newtype |

| Error | Usually means |
|---|---|
| E0369 | an operator on `T` without the bound that provides it (`PartialOrd`, `Add`, ...) |
| E0277 | a type doesn't implement a required trait (call site, derive, or `.into()`) |
| E0599 | method not found: wrong instantiation, unmet impl bound, or trait not in scope |
| E0046 | an impl is missing a required method or associated type |
| E0117 | orphan rule: neither the trait nor the type is yours |
| E0308 | one `T` (or one `impl Trait` return) used for two different types |

Further reading: [The Book, chapter 10](https://doc.rust-lang.org/book/ch10-00-generics.html) (generics, traits) and [chapter 18.2](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) (trait objects), [the Reference on traits](https://doc.rust-lang.org/reference/items/traits.html) and [on implementations](https://doc.rust-lang.org/reference/items/implementations.html), [std::iter::Iterator](https://doc.rust-lang.org/std/iter/trait.Iterator.html), [std::convert::From](https://doc.rust-lang.org/std/convert/trait.From.html), and [Rust by Example: Traits](https://doc.rust-lang.org/rust-by-example/trait.html).

---

[Back to the Rust Basics overview](../README.md) · [Next: Modules, crates and Cargo](../11-modules-cargo/README.md)
