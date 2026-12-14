*Advanced Rust · Deep dive 2 of 12*

# Traits and generics, all the way down

How the compiler turns generic code into concrete code, the exact rules that decide which impls may exist and which method a call resolves to, and the advanced tools (const generics, GATs, marker traits, PhantomData) built on top. Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

### How to use this lesson

This lesson is a Cargo crate (package `advanced-02-traits-generics`). Every code block is real code:

- runnable blocks are in [`examples/`](examples/), named by section (`s01a_...`, `s01b_...` in reading order). Each block is followed by its command, for example `cargo run -p advanced-02-traits-generics --example s01a_largest_monomorphized`;
- blocks that must not compile (error demos, many quizzes) are in [`snippets/`](snippets/), each with the error code rustc must report, and blocks whose point is a warning are there too. Compile one yourself with `rustc --edition 2024 snippets/<name>.rs`. Where the text quotes an error without showing the code, a linked snippet has it;
- the exercises of section 9 are in [`src/exercises.rs`](src/exercises.rs): fill in the `todo!()`s and run `cargo test -p advanced-02-traits-generics`. Reference solutions are in [`src/solutions.rs`](src/solutions.rs) (`cargo test -p advanced-02-traits-generics --features solutions`).

`cargo xtask check course/02-advanced/02-traits-generics` runs every example, checks every snippet's error or warning, and runs the tests against the solutions.

**Sections:** [1 · Monomorphization](#s1) · [2 · Trait bounds](#s2) · [3 · Associated items](#s3) · [4 · Supertraits](#s4) · [5 · Coherence](#s5) · [6 · Disambiguation](#s6) · [7 · Operators and conversions](#s7) · [8 · Advanced generics](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## Generics and monomorphization

A generic function is not compiled once. It is type-checked once, against its bounds, and then the compiler generates a separate copy of the machine code for every distinct set of concrete type arguments it is used with. This is called monomorphization, and it is why generic Rust code runs as fast as hand-written specialized code: each copy is optimized (and inlined) for its exact types.

```rust
fn largest<T: PartialOrd + Copy>(xs: &[T]) -> T {
    let mut best = xs[0];
    for &x in xs {
        if x > best {
            best = x;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 2])); // 9
    println!("{}", largest(&[1.5, 0.2])); // 1.5
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s01a_largest_monomorphized`

Build that with `-C opt-level=0` and list the symbols with `nm -C` (here the crate was named `s1_symbols`), and the binary contains two functions, one per instantiation:

```text
0000000000015090 t s1_symbols::largest::<f64>
0000000000015150 t s1_symbols::largest::<i32>
```

The body is checked only against the bounds you wrote (`PartialOrd + Copy`), never against the concrete types at the call sites. So a generic function that compiles is guaranteed to work for every type that satisfies its bounds, unlike classic C++ templates, which are only fully checked after substitution.

### The cost side

Every instantiation is more code to generate, optimize and link. A generic function used with twenty types becomes twenty functions. The usual mitigation is a thin generic shell around a non-generic core, so only the conversion is duplicated:

```rust
use std::path::Path;

pub fn file_len<P: AsRef<Path>>(path: P) -> usize {
    fn inner(path: &Path) -> usize {
        // imagine a large body here; it is compiled exactly once
        path.as_os_str().len()
    }
    inner(path.as_ref())
}

fn main() {
    println!("{}", file_len("a/b.txt") + file_len(String::from("c")));
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s01b_thin_generic_shell`

The opposite trade, one copy of the code and a runtime indirection, is dynamic dispatch with `dyn Trait`, covered in [the next deep dive](../03-trait-objects/README.md).

### Turbofish and inference failures

Type arguments are normally inferred. When they cannot be, you supply them with the turbofish `::<>`, on a function, a method, or a type path:

```rust
let n = "42".parse::<u64>().unwrap();
let w = Vec::<u8>::with_capacity(4);
let total = [1, 2, 3].iter().sum::<i32>();
println!("{n} {} {total}", w.capacity() >= 4); // 42 true 6
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s01c_turbofish`

Inference works over the whole function body, so a later use can fix an earlier type. If nothing ever does, you get one of three related errors, and the code tells you what kind of ambiguity it was:

```rust
let v = Vec::new(); // nothing ever says what goes in it
```

▶ Must fail with E0282: [snippets/s01d_infer_e0282_unconstrained.rs](snippets/s01d_infer_e0282_unconstrained.rs)

```text
error[E0282]: type annotations needed for `Vec<_>`
```

```rust
let v = (1..4).map(|x| x * 2).collect();
println!("{:?}", v);
```

▶ Must fail with E0283: [snippets/s01e_infer_e0283_ambiguous_impl.rs](snippets/s01e_infer_e0283_ambiguous_impl.rs)

```text
error[E0283]: type annotations needed
  = note: the type must implement `FromIterator<i32>`
```

```rust
let n = "42".parse().unwrap();
println!("{n}");
```

▶ Must fail with E0284: [snippets/s01f_infer_e0284_assoc_type.rs](snippets/s01f_infer_e0284_assoc_type.rs)

```text
error[E0284]: type annotations needed
  = note: cannot satisfy `<_ as FromStr>::Err == _`
```

E0282 means a type variable was never constrained at all. E0283 means a trait bound has more than one possible implementing type (many collections implement `FromIterator<i32>`). E0284 is the same kind of ambiguity reached through an associated type, here `FromStr::Err`. The fix is always the same: annotate the binding or use a turbofish.

### Generic structs and impls for specific instantiations

An `impl<T>` block declares `T` and applies to every `Point<T>`. An impl block naming a concrete type, with no parameter list, applies only to that instantiation:

```rust
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Point { x, y }
    }
    fn x(&self) -> &T {
        &self.x
    }
}

impl Point<f64> {
    fn dist(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

fn main() {
    let p = Point::new(3.0, 4.0);
    println!("{} {}", p.x(), p.dist()); // 3 5
    let q = Point::new(1, 2);
    println!("{}", q.x()); // 1
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s01g_impl_for_one_instantiation`

Calling `q.dist()` on the integer point fails, and the compiler even tells you where the method does exist:

```text
error[E0599]: no method named `dist` found for struct `Point<{integer}>` in the current scope
   = note: the method was found for `Point<f64>`
```

▶ Must fail with E0599: [snippets/s01g_dist_on_integer_point.rs](snippets/s01g_dist_on_integer_point.rs)

`{integer}` is how rustc prints an integer type variable that has not been fixed yet (it would fall back to `i32`). You will see `{float}` the same way.

**Quiz:** What happens?

```rust
fn id<T>(x: T) -> T { x }

fn main() {
    let f = id;
    let a = f(1);
    let b = f("one");
    println!("{a} {b}");
}
```

▶ Must fail with E0308: [snippets/s01h_quiz_generic_fn_value.rs](snippets/s01h_quiz_generic_fn_value.rs)

- **A.** It prints `1 one`: `f` is generic just like `id`.
- **B.** E0308 mismatched types on `f("one")`: expected integer, found `&str`.
- **C.** E0282 on `let f = id;` because `T` cannot be inferred.

<details>
<summary>Answer</summary>

**B.** E0308 mismatched types on `f("one")`: expected integer, found `&str`.

Right. A value cannot be generic. `let f = id;` names one instantiation `id::<?T>`, a function item of a single type, and the first call fixes `?T` to an integer. Calling `id(1)` and `id("one")` directly works, because each path expression gets its own fresh type variable.

</details>

**Quiz:** What happens?

```rust
fn main() {
    let v = Vec::new();
    println!("{}", v.len());
}
```

▶ Must fail with E0282: [snippets/s01i_quiz_unconstrained_vec.rs](snippets/s01i_quiz_unconstrained_vec.rs)

- **A.** E0282 type annotations needed for `Vec<_>`.
- **B.** It prints `0`: `len` does not depend on the element type.
- **C.** It prints `0`: the element type defaults to `()`.

<details>
<summary>Answer</summary>

**A.** E0282 type annotations needed for `Vec<_>`.

Right. Every type variable must be resolved by the end of type checking, whether or not the code depends on it, because codegen needs a concrete `Vec<T>` to monomorphize. There is no default for unconstrained type parameters (only integer and float literals fall back, to `i32` and `f64`).

</details>

### Pitfalls

- Each instantiation costs compile time and binary size. Heavy generic APIs in a library multiply that cost in every downstream crate, because generic code is instantiated in the crate that uses it.
- A binding holding a generic function is not generic; it holds one instantiation.
- An inherent `impl Point<f64>` adds methods to one instantiation only, and the error for other instantiations is E0599, not a trait error.
- Read `{integer}` and `{float}` in errors as "a literal whose type was not decided yet".

<a id="s2"></a>

## Trait bounds and where clauses

A bound restricts which types may instantiate a parameter, and in exchange lets the body use the trait's items. Inline bounds and a `where` clause mean exactly the same thing:

```rust
use std::fmt::{Debug, Display};

fn report_inline<T: Display + Clone, U: Debug>(t: &T, u: &U) -> String {
    format!("{t} {u:?}")
}

fn report_where<T, U>(t: &T, u: &U) -> String
where
    T: Display + Clone,
    U: Debug,
{
    format!("{t} {u:?}")
}

fn main() {
    println!("{}", report_inline(&1, &vec![2])); // 1 [2]
    println!("{}", report_where(&"a", &Some(3))); // a Some(3)
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s02a_inline_vs_where`

A `where` clause is more than formatting. It is the only place you can bound something that is not a bare type parameter: an associated type (`I::Item: Display`) or an arbitrary type that mentions a parameter (`Vec<T>: Debug`).

### Bounds on impls versus bounds on methods

Bounds on an `impl` block apply to every method in it. Bounds in a method's own `where` clause apply to that method only. Both give you conditional method availability: the method exists for some instantiations and not others.

```rust
use std::fmt::Display;

struct Wrapper<T>(T);

impl<T> Wrapper<T> {
    fn get(&self) -> &T {
        &self.0
    }
}

impl<T: Display> Wrapper<T> {
    fn show(&self) -> String {
        format!("[{}]", self.0)
    }
}

impl<T> Wrapper<T> {
    fn twice(&self) -> (T, T)
    where
        T: Clone,
    {
        (self.0.clone(), self.0.clone())
    }
}

fn main() {
    let w = Wrapper(5);
    println!("{} {:?}", w.show(), w.twice()); // [5] (5, 5)
    let v = Wrapper(vec![1, 2]);
    println!("{:?} {:?}", v.get(), v.twice()); // [1, 2] ([1, 2], [1, 2])
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s02b_conditional_methods`

Do not put bounds on the struct definition itself unless the fields need them. A bound on `struct Set<T: Hash + Eq>` has to be repeated on every impl, even ones that never hash:

```rust
use std::hash::Hash;

struct Set<T: Hash + Eq> {
    items: Vec<T>,
}

impl<T> Set<T> {
    fn len(&self) -> usize {
        self.items.len()
    }
}

fn main() {}
```

▶ Must fail with E0277: [snippets/s02c_struct_bounds_repeat.rs](snippets/s02c_struct_bounds_repeat.rs)

```text
error[E0277]: the trait bound `T: Hash` is not satisfied
error[E0277]: the trait bound `T: Eq` is not satisfied
```

rustc reports four errors here: each missing bound once for the impl header and once more for `&self` in `len`, because both mention `Set<T>`, and the type is only well-formed when its bounds hold.

The API guidelines put it as "data structures do not duplicate derived trait bounds" (C-STRUCT-BOUNDS): bound the impls and functions that need the capability, and leave the type open.

### Reading E0277

For your own trait, the unsatisfied-bound error has a fixed shape:

```rust
trait Speak {
    fn speak(&self) -> String;
}

fn talk<T: Speak>(t: T) -> String {
    t.speak()
}

fn main() {
    talk(5);
}
```

▶ Must fail with E0277: [snippets/s02d_e0277_shape.rs](snippets/s02d_e0277_shape.rs)

```text
error[E0277]: the trait bound `{integer}: Speak` is not satisfied
   |
10 |     talk(5);
   |     ---- ^ the trait `Speak` is not implemented for `{integer}`
   |     |
   |     required by a bound introduced by this call
...
note: required by a bound in `talk`
```

Read it in two halves: the label names the type that failed (`{integer}`), and the "required by a bound in" note names the bound that created the obligation (`T: Speak` on `talk`). When the requirement passes through other impls, extra "required for X to implement Y" notes appear in between, tracing the chain from the failing type back to that bound.

Some std traits replace the headline with a friendlier one. The same mistake with `Display` reads differently:

```text
error[E0277]: `Vec<{integer}>` doesn't implement `std::fmt::Display`
```

▶ Must fail with E0277: [snippets/s02e_display_headline.rs](snippets/s02e_display_headline.rs)

That comes from an `on_unimplemented` attribute, and you can do the same for your own traits with the stable `#[diagnostic::on_unimplemented]`:

```rust
#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot speak",
    label = "this value has no voice",
    note = "implement `Speak` for `{Self}`"
)]
trait Speak {
    fn speak(&self) -> String;
}

fn talk<T: Speak>(t: T) -> String {
    t.speak()
}

fn main() {
    talk(5u8); // error[E0277]: `u8` cannot speak
}
```

▶ Must fail with E0277: [snippets/s02e_on_unimplemented.rs](snippets/s02e_on_unimplemented.rs)

### impl Trait in argument position

`fn show(x: impl Display)` is sugar for an anonymous type parameter: `fn show<X: Display>(x: X)` where `X` has no name. Two consequences follow. Each `impl Trait` is a separate parameter, and since the parameter is anonymous the caller cannot name it with a turbofish:

```rust
use std::fmt::Display;

fn show(x: impl Display) -> String {
    x.to_string()
}

fn main() {
    println!("{}", show::<i32>(5));
}
```

▶ Must fail with E0107: [snippets/s02f_impl_trait_no_turbofish.rs](snippets/s02f_impl_trait_no_turbofish.rs)

```text
error[E0107]: function takes 0 generic arguments but 1 generic argument was supplied
  = note: `impl Trait` cannot be explicitly specified as a generic argument
```

Explicit parameters declared next to it can still be turbofished; the anonymous ones are simply skipped:

```rust
use std::fmt::Display;

fn tag<T: Display>(label: T, x: impl Display) -> String {
    format!("{label}={x}")
}

fn main() {
    println!("{}", tag::<&str>("n", 5)); // n=5
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s02g_turbofish_named_param`

This is why library authors often prefer a named parameter for public functions: callers sometimes need the turbofish to drive inference.

**Quiz:** Using the `Wrapper` from above (with `show` in an `impl<T: Display>` block), what does this do?

```rust
let v = Wrapper(vec![1, 2]);
println!("{}", v.show());
```

▶ Must fail with E0599: [snippets/s02h_quiz_bound_on_impl_block.rs](snippets/s02h_quiz_bound_on_impl_block.rs)

- **A.** E0277 at `Wrapper(vec![1, 2])`: the struct requires `Display`.
- **B.** It prints `[[1, 2]]` using `Debug` as a fallback.
- **C.** E0599 at the call: the method `show` exists for struct `Wrapper<Vec<{integer}>>`, but its trait bounds were not satisfied.

<details>
<summary>Answer</summary>

**C.** E0599 at the call: the method `show` exists for struct `Wrapper<Vec<{integer}>>`, but its trait bounds were not satisfied.

Right. Constructing the wrapper is fine, since the struct has no bounds. Method lookup finds `show` but its impl block requires `Vec<{integer}>: Display`, so rustc reports E0599 and adds a note pointing at the unsatisfied bound on the impl.

</details>

**Quiz:** What happens?

```rust
use std::fmt::Display;

fn pair(a: impl Display, b: impl Display) -> String {
    format!("{a}/{b}")
}

fn main() {
    println!("{}", pair(1, "x"));
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s02i_quiz_two_impl_trait_args`

- **A.** It prints `1/x`.
- **B.** E0308: both arguments must have the same type.

<details>
<summary>Answer</summary>

**A.** It prints `1/x`.

Right. Each `impl Display` desugars to its own anonymous type parameter, so `a` and `b` may differ. Written as `fn pair<T: Display>(a: T, b: T)`, the same call is E0308, because both arguments then share one `T`.

▶ Must fail with E0308: [snippets/s02i_one_type_param_e0308.rs](snippets/s02i_one_type_param_e0308.rs)

</details>

### Pitfalls

- Bounds on a struct definition must be repeated on every impl and every function that mentions the type. Bound the impls instead.
- `impl Trait` arguments cannot be turbofished. Switching a public function from a named parameter to `impl Trait` can break callers who used `::<>`.
- Bounds on associated types or on compound types (`Vec<T>: Debug`) need a `where` clause.
- In E0277 output, look for "required by a bound in" to find which bound produced the obligation.

<a id="s3"></a>

## Associated types versus generic parameters

A trait can be parameterized in two ways. A generic parameter (`From<T>`) is an input: the implementing type can implement the trait many times, once per `T`. An associated type (`Iterator::Item`) is an output: it is determined by the implementing type, so there is exactly one impl per type and one answer.

```rust
struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            None
        } else {
            self.0 -= 1;
            Some(self.0 + 1)
        }
    }
}

struct Celsius(f64);

impl From<i32> for Celsius {
    fn from(v: i32) -> Self {
        Celsius(v as f64)
    }
}

impl From<f64> for Celsius {
    fn from(v: f64) -> Self {
        Celsius(v)
    }
}

fn main() {
    let total: u32 = Countdown(3).sum();
    let a: Celsius = 20.into();
    let b = Celsius::from(21.5);
    println!("{total} {} {}", a.0, b.0); // 6 20 21.5
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s03a_assoc_type_vs_param`

The choice is about who decides. If, for a given implementing type, there is only one sensible answer, use an associated type: callers never have to annotate it, and generic code can name it as `I::Item`. If the caller should pick, or one type naturally relates to many others, use a parameter. `Add<Rhs>` uses both: the right-hand side is an input (you can add a vector or a scalar), and `Output` is determined once `Self` and `Rhs` are known.

### Constraining associated types

Generic code constrains an associated type in three ways: an equality constraint in the bound, a `where` clause on the projection, or an associated type bound inside the angle brackets (stable since Rust 1.79):

```rust
use std::fmt::Display;

fn sum_u32<I: Iterator<Item = u32>>(it: I) -> u32 {
    it.sum()
}

fn join_where<I>(it: I) -> String
where
    I: IntoIterator,
    I::Item: Display,
{
    it.into_iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

fn join_inline<I: IntoIterator<Item: Display>>(it: I) -> String {
    it.into_iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

fn main() {
    println!("{}", sum_u32([1u32, 2, 3].into_iter())); // 6
    println!("{} {}", join_where(vec![1, 2]), join_inline(["a", "b"])); // 1,2 a,b
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s03b_constraining_assoc_types`

### Associated consts

Traits can also carry constants, with or without a default. Generic code reads them through the type parameter:

```rust
trait Shape {
    const SIDES: u32;
    const NAME: &'static str = "polygon";
}

struct Tri;
struct Square;

impl Shape for Tri {
    const SIDES: u32 = 3;
    const NAME: &'static str = "triangle";
}

impl Shape for Square {
    const SIDES: u32 = 4;
}

fn sides<S: Shape>() -> String {
    format!("{} has {} sides", S::NAME, S::SIDES)
}

fn main() {
    println!("{}", sides::<Tri>()); // triangle has 3 sides
    println!("{}", sides::<Square>()); // polygon has 4 sides
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s03c_assoc_consts`

One limit on stable Rust: a constant that depends on a type parameter cannot be used as an array length inside generic code.

```rust
trait Shape {
    const SIDES: usize;
}

fn corners<S: Shape>() -> [u8; S::SIDES] {
    [0; S::SIDES]
}
```

▶ Must fail to compile: [snippets/s03d_const_as_array_len.rs](snippets/s03d_const_as_array_len.rs)

```text
error: generic parameters may not be used in const operations
  = note: type parameters may not be used in const expressions
...
error: constant expression depends on a generic parameter
```

**Quiz:** You want `Countdown` to yield numbers in one context and strings in another. What happens?

```rust
struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> { None }
}

impl Iterator for Countdown {
    type Item = String;
    fn next(&mut self) -> Option<String> { None }
}

fn main() {}
```

▶ Must fail with E0119: [snippets/s03e_quiz_two_iterator_impls.rs](snippets/s03e_quiz_two_iterator_impls.rs)

- **A.** It compiles; callers pick one with a bound like `Iterator<Item = String>`.
- **B.** E0119 conflicting implementations of trait `Iterator` for type `Countdown`.

<details>
<summary>Answer</summary>

**B.** E0119 conflicting implementations of trait `Iterator` for type `Countdown`.

Right. The associated type is not part of the impl's identity: the impl is keyed by trait and `Self` only, so the second impl overlaps the first. That is exactly what makes `Item` an output. If you want both, use two adapter types, or a trait with a parameter.

</details>

**Quiz:** What happens?

```rust
fn main() {
    let x: u64 = 5.into();
    println!("{x}");
}
```

▶ Must fail with E0277: [snippets/s03f_quiz_u64_from_literal.rs](snippets/s03f_quiz_u64_from_literal.rs)

- **A.** It prints `5`.
- **B.** E0283: the literal's type is ambiguous.
- **C.** E0277: the trait bound `u64: From<i32>` is not satisfied.

<details>
<summary>Answer</summary>

**C.** E0277: the trait bound `u64: From<i32>` is not satisfied.

Right. `u64` implements `From<u8>`, `From<u16>` and `From<u32>` (plus `bool` and `char`), so the literal's type is ambiguous, and inference does not pick among impls. An ambiguous integer literal falls back to `i32`, and there is no lossless `i32` to `u64` conversion, so the bound fails. Write `5u32.into()` or just `5`.

</details>

### Pitfalls

- Choosing an associated type locks you into one impl per type. Changing it to a parameter later is a breaking change, and so is the reverse.
- Many `From` impls on one target make `.into()` on literals fragile: integer fallback to `i32` picks the impl, not your intent.
- `T::CONST` works in expressions but not as an array length in generic code on stable Rust.
- A trait with an associated type that generic code never constrains forces every caller to write the constraint; consider whether a parameter fits better.

<a id="s4"></a>

## Default methods, supertraits and sealed traits

A trait method with a body is a provided (default) method. Implementors get it for free and may override it. Defaults may call required methods, which is how a small required surface can support a large API (all of `Iterator`'s adapters rest on `next`).

```rust
trait Greet {
    fn name(&self) -> String;
    fn greet(&self) -> String {
        format!("Hello, {}", self.name())
    }
}

struct En;
struct Fr;

impl Greet for En {
    fn name(&self) -> String {
        "Ann".into()
    }
}

impl Greet for Fr {
    fn name(&self) -> String {
        "Luc".into()
    }
    fn greet(&self) -> String {
        format!("Bonjour, {}", self.name())
    }
}

fn main() {
    println!("{}", En.greet()); // Hello, Ann
    println!("{}", Fr.greet()); // Bonjour, Luc
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s04a_default_methods`

There is no `super` call for defaults: once an impl overrides a method, the default body is unreachable from that impl. If an override wants to extend the default, move the default body into a free function (or a separate provided method) that both can call.

### Supertraits

`trait Named: Display` declares that every implementor of `Named` must also implement `Display`. It is sugar for `trait Named where Self: Display`. Unlike ordinary `where` clauses, bounds on `Self` are implied wherever `Named` is used: default methods can use `Display`, and so can generic code that only asked for `T: Named`.

```rust
use std::fmt::{self, Display};

trait Named: Display {
    fn shout(&self) -> String {
        format!("{}!", self.to_string().to_uppercase())
    }
}

struct City(&'static str);

impl Display for City {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Named for City {}

fn announce<T: Named>(t: &T) -> String {
    format!("{t} -> {}", t.shout()) // `{t}` uses Display, implied by Named
}

fn main() {
    println!("{}", announce(&City("Oslo"))); // Oslo -> OSLO!
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s04b_supertrait_implied`

A supertrait is a requirement, not inheritance. The two traits keep separate impls, a type cannot override a supertrait's method through the subtrait, and if both traits have a method with the same name you get the ambiguity covered in [section 6](#s6).

### Sealed traits

Sometimes a public trait should be usable but not implementable outside your crate, so you can add methods later without a breaking change. The idiom is a public trait with a supertrait that lives in a private module:

```rust
mod private {
    pub trait Sealed {}
}

pub trait Format: private::Sealed {
    fn ext(&self) -> &'static str;
}

pub struct Json;
pub struct Toml;

impl private::Sealed for Json {}
impl private::Sealed for Toml {}

impl Format for Json {
    fn ext(&self) -> &'static str {
        "json"
    }
}

impl Format for Toml {
    fn ext(&self) -> &'static str {
        "toml"
    }
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s04c_sealed_trait_lib`

`Sealed` is declared `pub` (so it may appear in a public trait's bounds) but its module is private, so other crates cannot name it. They can still call `ext` and write `F: Format` bounds:

```rust
use sealed_lib::{Format, Json};

fn ext_of<F: Format>(f: &F) -> &'static str {
    f.ext()
}

fn main() {
    println!("{}", ext_of(&Json)); // json
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s04d_sealed_downstream_use`

A snippet cannot depend on a second crate, so the example and the next snippet put the library in a module `sealed_lib` instead: outside that module, `sealed_lib::private` is just as inaccessible as it is from another crate. With a real second crate the output is the one shown below (checked with `rustc --extern`); in the single-crate snippet the headline prints the bound as `Yaml: Sealed`, and the note is the same.

Trying to implement it from a downstream crate fails, and rustc recognizes the pattern by name:

```rust
use sealed_lib::Format;

struct Yaml;

impl Format for Yaml {
    fn ext(&self) -> &'static str {
        "yaml"
    }
}

fn main() {}
```

▶ Must fail with E0277: [snippets/s04e_sealed_downstream_impl.rs](snippets/s04e_sealed_downstream_impl.rs)

```text
error[E0277]: the trait bound `Yaml: sealed_lib::private::Sealed` is not satisfied
  = note: `Format` is a "sealed trait", because to implement it you also need to implement `sealed_lib::private::Sealed`, which is not accessible; this is usually done to force you to use one of the provided types that already implement it
```

Writing `impl sealed_lib::private::Sealed for Yaml {}` instead gives E0603, module `private` is private. The API guidelines describe this as C-SEALED.

▶ Must fail with E0603: [snippets/s04e_sealed_private_module.rs](snippets/s04e_sealed_private_module.rs)

**Quiz:** With `trait Named: Display` as above, and no `Display` impl for `City`, what happens?

```rust
use std::fmt::Display;

trait Named: Display {
    fn shout(&self) -> String {
        format!("{}!", self)
    }
}

struct City(&'static str);

impl Named for City {}

fn main() {}
```

▶ Must fail with E0277: [snippets/s04f_quiz_missing_supertrait.rs](snippets/s04f_quiz_missing_supertrait.rs)

- **A.** E0277 at `impl Named for City`: `City` doesn't implement `std::fmt::Display`.
- **B.** It compiles; the error appears only if someone calls `shout`.
- **C.** It compiles; `shout` falls back to `Debug` formatting.

<details>
<summary>Answer</summary>

**A.** E0277 at `impl Named for City`: `City` doesn't implement `std::fmt::Display`.

Right. The supertrait is checked when the impl is written, whether or not any method is ever called, and the note says "required by a bound in `Named`". That is what lets every user of `Named` rely on `Display` without re-checking.

</details>

**Quiz:** An override tries to reuse the default body by calling the trait method explicitly. What happens?

```rust
trait Greet {
    fn greet(&self) -> String {
        "hello".to_string()
    }
}

struct Loud;

impl Greet for Loud {
    fn greet(&self) -> String {
        <Self as Greet>::greet(self).to_uppercase()
    }
}

fn main() {
    println!("{}", Loud.greet());
}
```

▶ Compiles with a warning: [snippets/s04g_quiz_recursing_override.rs](snippets/s04g_quiz_recursing_override.rs)

- **A.** It prints `HELLO`: the qualified path selects the default body.
- **B.** It compiles with the warning "function cannot return without recursing", then overflows the stack at runtime.

<details>
<summary>Answer</summary>

**B.** It compiles with the warning "function cannot return without recursing", then overflows the stack at runtime.

Right. `<Self as Greet>::greet` names the method of `Loud`'s impl, which is the override itself, so it recurses forever. The `unconditional_recursion` lint catches it at compile time; at runtime the thread aborts with "has overflowed its stack". Put the default body in a helper function to share it.

</details>

### Pitfalls

- Overriding a default hides it completely; there is no `super::method()`. Share code through a helper.
- Adding a required method to a public trait is a breaking change; adding a provided method usually is not (unless it collides with a method name downstream). Sealing removes the first worry.
- A supertrait is checked at every impl. Adding a supertrait to a published trait breaks implementors that lack it.
- Declare the sealing trait itself `pub` inside the private module. With `pub(crate) trait Sealed`, rustc warns that trait `Sealed` is more private than the item `Format` (the `private_bounds` lint, [snippets/s04h_private_bounds_lint.rs](snippets/s04h_private_bounds_lint.rs)).

<a id="s5"></a>

## Blanket impls and coherence

A blanket impl implements a trait for every type that satisfies a bound. The standard library's best known one gives every `Display` type a `to_string` method:

<!-- not checked: the declaration of std's blanket impl as the docs show it, not a complete item -->
```rust
impl<T> ToString for T
where T: std::fmt::Display, T: ?Sized;
```

```rust
use std::fmt;

struct Celsius(f64);

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} C", self.0)
    }
}

fn main() {
    println!("{}", Celsius(21.5).to_string()); // 21.5 C
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s05b_blanket_to_string`

### Coherence: at most one impl

Rust guarantees that for any trait and any type there is at most one applicable impl, across the whole program. That property, coherence, is what lets the compiler pick an impl without any ranking or specialization rules. It is enforced by two checks: the overlap check (no two impls in scope may apply to the same type) and the orphan rule (which crates are allowed to write an impl at all). Because of the blanket impl above, writing your own `ToString` for a `Display` type is an overlap:

```rust
use std::fmt;

struct Celsius(f64);

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} C", self.0)
    }
}

impl ToString for Celsius {
    fn to_string(&self) -> String {
        format!("{} degrees", self.0)
    }
}

fn main() {}
```

▶ Must fail with E0119: [snippets/s05c_to_string_overlap.rs](snippets/s05c_to_string_overlap.rs)

```text
error[E0119]: conflicting implementations of trait `ToString` for type `Celsius`
   = note: conflicting implementation in crate `alloc`:
           - impl<T> ToString for T
             where T: std::fmt::Display, T: ?Sized;
```

The lesson generalizes: implement the trait at the bottom of a blanket chain (`Display`, `From`) and let the blanket impl provide the other one (`ToString`, `Into`).

### The orphan rule

You may implement a trait for a type only if your crate defines the trait or the type. Precisely, for `impl ForeignTrait<T1, ..., Tn> for T0`, at least one of `T0..Tn` must be a local type, and no uncovered type parameter (a bare `T` not wrapped in some type) may appear before the first local type. Implementing a std trait for a std type breaks it:

```rust
use std::fmt;

impl fmt::Display for Vec<i32> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} items", self.len())
    }
}

fn main() {}
```

▶ Must fail with E0117: [snippets/s05d_orphan_rule.rs](snippets/s05d_orphan_rule.rs)

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
  = note: impl doesn't have any local type before any uncovered type parameters
  = note: define and implement a trait or new type instead
```

The rule exists so that two unrelated crates can never both write the same impl, and so that an upstream crate adding an impl cannot break you in ways you could not foresee. The standard workaround is the one the error suggests, a newtype:

```rust
use std::fmt;

struct List(Vec<i32>);

impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} items", self.0.len())
    }
}

fn main() {
    let l = List(vec![1, 2, 3]);
    println!("{l}, first = {}", l.0[0]); // 3 items, first = 1
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s05e_newtype_display`

A newtype hides the inner type's API. Implementing `Deref` to forward it is tempting, but the API guidelines reserve `Deref` for smart pointers (C-DEREF); prefer forwarding the methods you need, or exposing the inner value explicitly.

### Local positions and fundamental types

The local type does not have to be the self type. It may be a trait parameter, and a few special wrappers marked `#[fundamental]` (`&T`, `&mut T`, `Box<T>`, `Pin<T>`) are transparent: `&Local` and `Box<Local>` count as local. Ordinary generic types such as `Vec` do not.

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Local(i32);

// Box is fundamental, so Box<Local> counts as local
impl Add for Box<Local> {
    type Output = Box<Local>;
    fn add(self, rhs: Box<Local>) -> Box<Local> {
        Box::new(Local(self.0 + rhs.0))
    }
}

// & is fundamental too
impl Add for &Local {
    type Output = Local;
    fn add(self, rhs: &Local) -> Local {
        Local(self.0 + rhs.0)
    }
}

fn main() {
    let b = Box::new(Local(1)) + Box::new(Local(2));
    let r = &Local(3) + &Local(4);
    println!("{:?} {:?}", b, r); // Local(3) Local(7)
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s05f_fundamental_types`

The same impl for `Vec<Local>` is E0117, with the label "`Vec` is not defined in the current crate".

▶ Must fail with E0117: [snippets/s05f_vec_local_not_local.rs](snippets/s05f_vec_local_not_local.rs)

### Why negative reasoning is limited

The overlap check must also consider impls that do not exist yet. Suppose you write a blanket impl over `T: Display` and also a specific impl for `Vec<i32>`. Today `Vec<i32>` is not `Display`, but the standard library could add that impl in a minor release, and your crate would break. So rustc rejects it now:

```rust
use std::fmt::Display;

trait Describe {
    fn describe(&self) -> String;
}

impl<T: Display> Describe for T {
    fn describe(&self) -> String {
        format!("<{self}>")
    }
}

impl Describe for Vec<i32> {
    fn describe(&self) -> String {
        format!("{} ints", self.len())
    }
}

fn main() {}
```

▶ Must fail with E0119: [snippets/s05g_negative_reasoning_overlap.rs](snippets/s05g_negative_reasoning_overlap.rs)

```text
error[E0119]: conflicting implementations of trait `Describe` for type `Vec<i32>`
   = note: upstream crates may add a new impl of trait `std::fmt::Display` for type `std::vec::Vec<i32>` in future versions
```

For a type you own, the reasoning flips: only your crate could ever write `impl Display for Ints` (the orphan rule forbids anyone else), so the compiler may assume it does not exist, and the specific impl is accepted:

```rust
use std::fmt::Display;

trait Describe {
    fn describe(&self) -> String;
}

impl<T: Display> Describe for T {
    fn describe(&self) -> String {
        format!("<{self}>")
    }
}

struct Ints(Vec<i32>);

impl Describe for Ints {
    fn describe(&self) -> String {
        format!("{} ints", self.0.len())
    }
}

fn main() {
    println!("{} {}", 5.describe(), Ints(vec![1, 2]).describe()); // <5> 2 ints
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s05h_local_type_no_overlap`

The flip side for library authors: adding a blanket impl to an existing trait, or implementing a foreign trait for a type in a way that overlaps with a downstream blanket impl, can break other crates. The Cargo book's SemVer compatibility chapter goes through which trait and impl changes are breaking.

**Quiz:** You want `Celsius` (which implements `Display`) to print differently with `to_string()`, so you write `impl ToString for Celsius`. What does rustc say?

```rust
impl ToString for Celsius {
    fn to_string(&self) -> String {
        format!("{} degrees", self.0)
    }
}
```

▶ Must fail with E0119: [snippets/s05i_quiz_impl_to_string.rs](snippets/s05i_quiz_impl_to_string.rs)

- **A.** It compiles; the more specific impl wins over the blanket one.
- **B.** E0117: `ToString` is a foreign trait.
- **C.** E0119 conflicting implementations of trait `ToString` for type `Celsius`.

<details>
<summary>Answer</summary>

**C.** E0119 conflicting implementations of trait `ToString` for type `Celsius`.

Right. The orphan rule is satisfied (`Celsius` is local), but the overlap check sees that `impl<T: Display + ?Sized> ToString for T` in `alloc` already covers `Celsius`. Stable Rust has no specialization, so "more specific wins" does not exist. Change the `Display` impl, or add your own method.

</details>

**Quiz:** `Local` is a struct in your crate. Does this impl compile?

```rust
struct Local(i32);

impl From<Local> for Vec<i32> {
    fn from(l: Local) -> Vec<i32> {
        vec![l.0]
    }
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s05j_quiz_local_as_trait_param`

- **A.** Yes: `Local` appears as the trait's type parameter, which is enough.
- **B.** No, E0117: both `From` and `Vec` are foreign.

<details>
<summary>Answer</summary>

**A.** Yes: `Local` appears as the trait's type parameter, which is enough.

Right. The orphan rule looks at every type in the impl header, `T0 = Vec<i32>` and `T1 = Local`. `T1` is local and no uncovered type parameter comes before it, so the impl is allowed, and `let v: Vec<i32> = Local(5).into();` then works through the blanket `Into`.

</details>

### Pitfalls

- Implement `Display`, never `ToString`; implement `From`, rarely `Into`.
- A blanket impl in your crate forbids specific impls for foreign types that upstream could later make match the bound.
- `Vec<Local>` is not local; `Box<Local>` and `&Local` are.
- Adding blanket impls to a published trait is a breaking change for downstream implementors.

<a id="s6"></a>

## Disambiguation and method resolution

Nothing stops two traits from declaring methods with the same name, or a type from having an inherent method with that name too. The rules for which one a call means are precise.

```rust
trait Pilot {
    fn fly(&self) -> &'static str;
}

trait Wizard {
    fn fly(&self) -> &'static str;
}

struct Human;

impl Pilot for Human {
    fn fly(&self) -> &'static str {
        "captain speaking"
    }
}

impl Wizard for Human {
    fn fly(&self) -> &'static str {
        "up!"
    }
}

impl Human {
    fn fly(&self) -> &'static str {
        "waving arms"
    }
}

fn main() {
    let h = Human;
    println!("{}", Pilot::fly(&h)); // captain speaking
    println!("{}", <Human as Wizard>::fly(&h)); // up!
    println!("{}", Human::fly(&h)); // waving arms
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s06a_fully_qualified_calls`

`Trait::method(receiver)` picks the trait and lets the receiver's type pick the impl. `<Type as Trait>::method`, fully qualified syntax, names both. Without the inherent method, a plain `h.fly()` is ambiguous:

```text
error[E0034]: multiple applicable items in scope
help: disambiguate the method for candidate #1
help: disambiguate the method for candidate #2
```

▶ Must fail with E0034: [snippets/s06a_ambiguous_method_e0034.rs](snippets/s06a_ambiguous_method_e0034.rs)

### Associated functions without self

With no receiver, `Trait::function()` has nothing to infer the implementing type from:

```rust
trait Animal {
    fn baby_name() -> String;
}

struct Dog;

impl Animal for Dog {
    fn baby_name() -> String {
        "puppy".to_string()
    }
}

fn main() {
    println!("{}", Animal::baby_name());
}
```

▶ Must fail with E0790: [snippets/s06b_assoc_fn_e0790.rs](snippets/s06b_assoc_fn_e0790.rs)

```text
error[E0790]: cannot call associated function on trait without specifying the corresponding `impl` type
help: use the fully-qualified path to the only available implementation
```

Note that `Dog::baby_name()` would call an inherent function of that name if one existed, ahead of the trait's, so `<Dog as Animal>::baby_name()` is the only unambiguous spelling. Inference can also fill in the type when the return type mentions `Self`, which is why `Default::default()` works with an annotated binding.

### The method lookup algorithm

For `receiver.method()`, the Reference specifies the search. First build a list of candidate receiver types by repeatedly dereferencing the receiver's type (`T`, `*T`, `**T`, ...), then, at the end, trying an unsized coercion (arrays become slices). Then, for each candidate `U` in order, try `U`, then `&U`, then `&mut U`. At each of those steps, inherent methods are checked before trait methods, and the first match wins.

That ordering explains surprising picks. Here a trait is implemented both for `Thing` and for `&Thing`:

```rust
trait Describe {
    fn describe(&self) -> String;
}

struct Thing;

impl Describe for Thing {
    fn describe(&self) -> String {
        "Thing".into()
    }
}

impl Describe for &Thing {
    fn describe(&self) -> String {
        "&Thing".into()
    }
}

fn main() {
    let t = Thing;
    let r = &t;
    println!("{}", t.describe()); // Thing
    println!("{}", r.describe()); // Thing
    println!("{}", (&r).describe()); // &Thing
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s06c_lookup_order_ref_impl`

For `r.describe()`, the first candidate is `&Thing` by value, and `Thing`'s method has receiver type `&Thing`, so it matches before the autoref step that would reach the `&Thing` impl (whose receiver is `&&Thing`).

### The trait must be in scope

Trait methods are only candidates if the trait is in scope. The error is E0599 with a helpful suggestion:

```rust
let mut buf: Vec<u8> = Vec::new();
buf.write_all(b"hi").unwrap();
```

▶ Must fail with E0599: [snippets/s06d_trait_not_in_scope.rs](snippets/s06d_trait_not_in_scope.rs)

```text
error[E0599]: no method named `write_all` found for struct `Vec<u8>` in the current scope
help: trait `Write` which provides `write_all` is implemented but not in scope; perhaps you want to import it
```

The prelude decides what is always in scope. The 2021 edition added `TryFrom`, `TryInto` and `FromIterator`; the 2024 edition added `Future` and `IntoFuture`. A new prelude trait can introduce a method-name ambiguity, which is why prelude changes ride on editions.

**Quiz:** With all three `fly` methods above (two trait methods and one inherent), what does `h.fly()` print?

```rust
let h = Human;
println!("{}", h.fly());
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s06e_quiz_inherent_wins`

- **A.** Nothing: E0034 multiple applicable items in scope.
- **B.** `waving arms`
- **C.** `captain speaking`, because `Pilot` was implemented first.

<details>
<summary>Answer</summary>

**B.** `waving arms`

Right. At the first matching step (receiver `&Human` by autoref), inherent methods are checked before trait methods, so the inherent one wins and the ambiguity never arises. Declaration order of impls plays no role.

</details>

**Quiz:** `Config` does not implement `Clone`. What is `c`?

```rust
struct Config {
    name: String,
}

fn main() {
    let cfg = Config { name: "a".into() };
    let r: &Config = &cfg;
    let c = r.clone();
    println!("{}", c.name);
}
```

▶ Compiles with a warning: [snippets/s06f_quiz_clone_on_ref.rs](snippets/s06f_quiz_clone_on_ref.rs)

- **A.** Nothing: E0599, no method named `clone` found.
- **B.** A new `Config`: references clone their target.
- **C.** A copy of the reference, `&Config`; it compiles with a warning that the call does nothing.

<details>
<summary>Answer</summary>

**C.** A copy of the reference, `&Config`; it compiles with a warning that the call does nothing.

Right. At the first step, `&Config` by value, `Config::clone` would need `Config: Clone`, which fails. At the autoref step, `impl<T: ?Sized> Clone for &T` matches, so `c` is a copied reference. The `noop_method_call` lint warns "call to `.clone()` on a reference in this situation does nothing". Derive `Clone` and the same line returns an owned `Config`.

</details>

### Pitfalls

- Adding an inherent method with the same name as a trait method silently changes what existing `x.method()` calls resolve to.
- A missing `Clone` bound in generic code turns `x.clone()` on a `&T` into a reference copy; watch for the `noop_method_call` warning.
- `Trait::assoc_fn()` without a receiver needs `<Type as Trait>::` (E0790) unless the return type pins it down.
- If a method "does not exist" but the docs show it, the trait is not imported.

<a id="s7"></a>

## Operator and conversion traits

Operators are trait method calls. `a + b` is `Add::add(a, b)`, and the trait shows the two kinds of parameterization from section 3 side by side:

```rust
pub trait Add<Rhs = Self> {
    type Output;
    fn add(self, rhs: Rhs) -> Self::Output;
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s07a_add_trait_definition`

`Rhs = Self` is a default type parameter: `impl Add for V2` means `impl Add<V2> for V2`. You can implement it again with another right-hand side, and even with a foreign type on the left, because the orphan rule only needs a local type somewhere in the header:

```rust
use std::ops::{Add, AddAssign, Mul};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct V2 {
    x: f64,
    y: f64,
}

impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        V2 { x: self.x + o.x, y: self.y + o.y }
    }
}

impl Mul<f64> for V2 {
    type Output = V2;
    fn mul(self, k: f64) -> V2 {
        V2 { x: self.x * k, y: self.y * k }
    }
}

impl Mul<V2> for f64 {
    type Output = V2;
    fn mul(self, v: V2) -> V2 {
        v * self
    }
}

impl AddAssign for V2 {
    fn add_assign(&mut self, o: V2) {
        self.x += o.x;
        self.y += o.y;
    }
}

fn main() {
    let a = V2 { x: 1.0, y: 2.0 };
    let mut b = a + a * 2.0;
    b += 0.5 * a;
    println!("{:?} {:?}", b, V2::default());
    // V2 { x: 3.5, y: 7.0 } V2 { x: 0.0, y: 0.0 }
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s07b_vector_operators`

`+=` is a separate trait (`AddAssign`, taking `&mut self`); implementing `Add` does not give it to you.

### Operators on references

Operator methods take `self` by value. That is free for `Copy` types, but for a heap-backed type it moves the operands. Implement the operator for references instead (the lifetimes in the header can be elided):

```rust
use std::ops::Add;

#[derive(Debug, Clone, PartialEq)]
struct Matrix {
    data: Vec<f64>,
}

impl Add<&Matrix> for &Matrix {
    type Output = Matrix;
    fn add(self, o: &Matrix) -> Matrix {
        Matrix {
            data: self.data.iter().zip(&o.data).map(|(a, b)| a + b).collect(),
        }
    }
}

fn main() {
    let m = Matrix { data: vec![1.0, 2.0] };
    let n = &m + &m;
    println!("{:?} {:?}", m, n);
    // Matrix { data: [1.0, 2.0] } Matrix { data: [2.0, 4.0] }
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s07c_ops_on_references`

The standard numeric types implement all four combinations (`T + T`, `T + &T`, `&T + T`, `&T + &T`), which is why `iter().map(|x| x + 1)` works on `&i32`.

### From, Into and TryFrom

The standard library contains `impl<T, U> Into<U> for T where U: From<T>`. So you implement `From`, and `Into` follows; accept `impl Into<X>` (or `T: Into<X>`) in APIs for flexible arguments. The reverse does not hold, as the quiz below shows. `TryFrom` is the fallible version, with an associated `Error` type, and the same blanket gives `TryInto`. The `?` operator also uses `From`, to convert error types.

```rust
#[derive(Debug)]
struct Even(u32);

impl TryFrom<u32> for Even {
    type Error = String;
    fn try_from(v: u32) -> Result<Self, Self::Error> {
        if v % 2 == 0 { Ok(Even(v)) } else { Err(format!("{v} is odd")) }
    }
}

struct Email(String);

impl From<&str> for Email {
    fn from(s: &str) -> Self {
        Email(s.to_lowercase())
    }
}

fn send(to: impl Into<Email>) -> String {
    let e: Email = to.into();
    e.0
}

fn main() {
    let ok: Result<Even, _> = 4u32.try_into();
    let bad = Even::try_from(7);
    println!("{:?} {:?}", ok.map(|e| e.0), bad); // Ok(4) Err("7 is odd")
    println!("{}", send("Bob@Example.com")); // bob@example.com
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s07d_try_from_into`

### AsRef versus Borrow

Both convert `&Owned` into `&Borrowed`, and the signatures look alike. The difference is the contract. `AsRef` is a cheap reference conversion, nothing more; use it for flexible arguments such as `P: AsRef<Path>`. `Borrow` additionally promises that `Eq`, `Ord` and `Hash` give the same results for the borrowed and owned forms. That promise is why `HashMap<String, V>::get` accepts a `&str`: it hashes the `str`, and `String: Borrow<str>` guarantees the hash matches.

```rust
use std::collections::HashMap;

fn byte_len<S: AsRef<str>>(s: S) -> usize {
    s.as_ref().len()
}

let mut m: HashMap<String, i32> = HashMap::new();
m.insert("k".to_string(), 1);
println!("{:?} {}", m.get("k"), byte_len("abc") + byte_len(String::from("hi"))); // Some(1) 5
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s07e_asref_borrow`

### Default, and the comparison family

`#[derive(Default)]` works on structs whose fields are all `Default`, and on enums when one unit variant is marked `#[default]`:

```rust
#[derive(Debug, Default)]
enum Level {
    Low,
    #[default]
    Medium,
    High,
}

#[derive(Debug, Default)]
struct Settings {
    retries: u8,
    name: String,
    level: Level,
}

fn main() {
    let s = Settings::default();
    println!("{:?}", s); // Settings { retries: 0, name: "", level: Medium }
    let medium = matches!(s.level, Level::Medium);
    println!("{} {} {medium} {:?}", s.retries, s.name.len(), [Level::Low, Level::High]);
    // 0 0 true [Low, High]
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s07f_derive_default`

`PartialEq` and `PartialOrd` allow incomparable values; `Eq` and `Ord` are marker-like promises of a total relation. Floats have `NaN`, so `f64` is neither `Eq` nor `Ord`:

```rust
let mut v = vec![2.5, 1.0, 3.0];
v.sort();
```

▶ Must fail with E0277: [snippets/s07g_floats_not_ord.rs](snippets/s07g_floats_not_ord.rs)

```text
error[E0277]: the trait bound `{float}: Ord` is not satisfied
```

```rust
let mut v = vec![2.5, 1.0, -0.0, 3.0];
v.sort_by(f64::total_cmp);
println!("{:?}", v); // [-0.0, 1.0, 2.5, 3.0]
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s07h_total_cmp`

The same reason makes `#[derive(PartialEq, Eq)]` on a struct with an `f64` field fail with "the trait bound `f64: Eq` is not satisfied" ([snippets/s07h_derive_eq_with_f64.rs](snippets/s07h_derive_eq_with_f64.rs)). Finally, `Hash` must agree with `Eq`: if `a == b` then `hash(a) == hash(b)`. If you hand-write `PartialEq` (say, case-insensitive) you must hand-write `Hash` to match. Breaking that rule is a logic error: the standard library documents the resulting behavior as unspecified (a `HashMap` may miss keys), though never undefined behavior.

**Quiz:** `Money` implements `Add` by value and derives `Clone` but not `Copy`. What happens?

```rust
use std::ops::Add;

#[derive(Debug, Clone, PartialEq)]
struct Money {
    cents: i64,
}

impl Add for Money {
    type Output = Money;
    fn add(self, o: Money) -> Money {
        Money { cents: self.cents + o.cents }
    }
}

fn main() {
    let a = Money { cents: 100 };
    let b = Money { cents: 250 };
    let c = a + b;
    println!("{:?} {:?}", c, a);
}
```

▶ Must fail with E0382: [snippets/s07i_quiz_operator_moves.rs](snippets/s07i_quiz_operator_moves.rs)

- **A.** E0382 borrow of moved value: `a`.
- **B.** It prints both; operators borrow their operands.

<details>
<summary>Answer</summary>

**A.** E0382 borrow of moved value: `a`.

Right. `a + b` is `Add::add(a, b)`, which takes `self` by value, so `a` moves; rustc even notes "calling this operator moves the left-hand side". Fix it with `Copy` (for small plain data), with `a.clone() + b`, or with an `impl Add for &Money`.

</details>

**Quiz:** Someone implemented `Into` directly instead of `From`. What happens on the last line?

```rust
struct Celsius(f64);
struct Fahrenheit(f64);

impl Into<Fahrenheit> for Celsius {
    fn into(self) -> Fahrenheit {
        Fahrenheit(self.0 * 9.0 / 5.0 + 32.0)
    }
}

fn main() {
    let f: Fahrenheit = Celsius(100.0).into(); // fine
    let g = Fahrenheit::from(Celsius(0.0));
    println!("{} {}", f.0, g.0);
}
```

▶ Must fail with E0308: [snippets/s07j_quiz_into_not_from.rs](snippets/s07j_quiz_into_not_from.rs)

- **A.** It works: the blanket impl connects `Into` and `From` both ways.
- **B.** E0308 mismatched types: expected `Fahrenheit`, found `Celsius`.
- **C.** E0277: the trait bound `Fahrenheit: From<Celsius>` is not satisfied.

<details>
<summary>Answer</summary>

**B.** E0308 mismatched types: expected `Fahrenheit`, found `Celsius`.

Right, and the code is a nice detail. The blanket goes only from `From` to `Into`. The only `From` impl `Fahrenheit` has is the reflexive `impl<T> From<T> for T`, so inference concludes the argument must be a `Fahrenheit`, and the mismatch is reported as E0308 rather than E0277.

</details>

### Pitfalls

- Implementing `Add` does not give `AddAssign`, and implementing `Into` does not give `From`.
- Operators move non-`Copy` operands; provide reference impls for heavy types.
- Use `Borrow` only when the borrowed form compares and hashes identically; otherwise use `AsRef`.
- A custom `PartialEq` with a derived `Hash` is a silent `HashMap` bug.

<a id="s8"></a>

## Const generics, GATs, marker traits and PhantomData

### Const generics

A generic parameter can be a value. On stable Rust its type must be an integer, `bool` or `char` (rustc says exactly that if you try `&'static str`). Like type parameters, const parameters are inferred where possible, including from the expected return type:

```rust
fn sum<const N: usize>(a: [i32; N]) -> i32 {
    a.iter().sum()
}

fn first_n<T: Copy + Default, const N: usize>(xs: &[T]) -> [T; N] {
    let mut out = [T::default(); N];
    for (o, x) in out.iter_mut().zip(xs) {
        *o = *x;
    }
    out
}

fn main() {
    println!("{} {}", sum([1, 2, 3]), sum([0; 0])); // 6 0
    let a: [u8; 2] = first_n(&[7, 8, 9]);
    println!("{:?}", a); // [7, 8]
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s08a_const_generic_fns`

▶ A `&'static str` const parameter must fail to compile: [snippets/s08a_const_param_str.rs](snippets/s08a_const_param_str.rs)

Dimensions in the type system catch shape errors at compile time:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Matrix<const R: usize, const C: usize> {
    m: [[i32; C]; R],
}

impl<const R: usize, const C: usize> Matrix<R, C> {
    fn mul<const K: usize>(&self, o: &Matrix<C, K>) -> Matrix<R, K> {
        let mut m = [[0; K]; R];
        for i in 0..R {
            for j in 0..K {
                for k in 0..C {
                    m[i][j] += self.m[i][k] * o.m[k][j];
                }
            }
        }
        Matrix { m }
    }

    fn transpose(&self) -> Matrix<C, R> {
        let mut m = [[0; R]; C];
        for i in 0..R {
            for j in 0..C {
                m[j][i] = self.m[i][j];
            }
        }
        Matrix { m }
    }
}

fn main() {
    let x = Matrix { m: [[1, 2, 3], [4, 5, 6]] };
    println!("{:?}", x.mul(&x.transpose())); // Matrix { m: [[14, 32], [32, 77]] }
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s08b_const_matrix`

Writing `x.mul(&x)` (a 2 by 3 times a 2 by 3) is rejected with E0308 and the label "expected `3`, found `2`". The main stable limit: a const parameter may only be used standalone, not in an expression, so a signature like `fn push<const N: usize>(a: [i32; N]) -> [i32; N + 1]` fails with "generic parameters may not be used in const operations". A related trick: array repeat expressions need `Copy`, so for `[Option<String>; N]` write `[const { None }; N]`; rustc suggests exactly that.

▶ Must fail with E0308 (`x.mul(&x)`): [snippets/s08b_matrix_shape_mismatch.rs](snippets/s08b_matrix_shape_mismatch.rs) · must fail to compile (`N + 1`): [snippets/s08b_const_arithmetic.rs](snippets/s08b_const_arithmetic.rs) · must fail with E0277 (`[None; N]`): [snippets/s08b_repeat_needs_copy.rs](snippets/s08b_repeat_needs_copy.rs)

### Generic associated types

An associated type can have its own generic parameters, including lifetimes (stable since Rust 1.65). The canonical use is a lending iterator, whose items borrow from the iterator itself, something `Iterator` cannot express because `Item` cannot mention the lifetime of `&mut self` in `next`:

```rust
trait LendingIterator {
    type Item<'a>
    where
        Self: 'a;
    fn next(&mut self) -> Option<Self::Item<'_>>;
}

struct WindowsMut<'s, T> {
    slice: &'s mut [T],
    size: usize,
    start: usize,
}

impl<'s, T> LendingIterator for WindowsMut<'s, T> {
    type Item<'a>
        = &'a mut [T]
    where
        Self: 'a;

    fn next(&mut self) -> Option<&mut [T]> {
        let end = self.start + self.size;
        if end > self.slice.len() {
            return None;
        }
        let w = &mut self.slice[self.start..end];
        self.start += 1;
        Some(w)
    }
}

fn main() {
    let mut data = [1, 2, 3, 4];
    let mut it = WindowsMut { slice: &mut data, size: 2, start: 0 };
    while let Some(w) = it.next() {
        w[1] += w[0]; // overlapping mutable windows: a running sum
    }
    println!("{:?}", data); // [1, 3, 6, 10]
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s08c_gat_lending_iterator`

The `where Self: 'a` clause is required on the trait's GAT: it says an item borrowing for `'a` can only exist while the iterator itself is valid for `'a`. Writing the same thing as a normal `Iterator` with `type Item = &'s mut [T]` fails with "lifetime may not live long enough", because overlapping windows of lifetime `'s` could coexist. With the GAT, the borrow checker enforces one window at a time: holding two results of `it.next()` is E0499, cannot borrow `it` as mutable more than once at a time. The cost is that `for` loops and the iterator adapters do not apply; you drive it with `while let`.

▶ As a plain `Iterator`, must fail to compile: [snippets/s08c_windows_as_iterator.rs](snippets/s08c_windows_as_iterator.rs) · two windows at once, must fail with E0499: [snippets/s08c_two_windows_e0499.rs](snippets/s08c_two_windows_e0499.rs)

### Marker and auto traits

Marker traits have no methods and state a property: `Copy`, `Send`, `Sync`, `Sized`, `Unpin`. `Send`, `Sync` and `Unpin` are auto traits: the compiler implements them for a struct when all its fields implement them. `Rc` opts out of `Send`, so anything containing one cannot cross threads ("`Rc<i32>` cannot be sent between threads safely", E0277). Threads are covered in [the concurrency deep dive](../06-concurrency/README.md) and `Unpin` in [the async one](../07-async/README.md).

`Sized` is special: every type parameter has an implicit `T: Sized` bound, which `?Sized` removes. Without it, passing `&str` to a `&T` parameter fails because `T = str` is unsized:

```rust
use std::fmt::Debug;

fn debug_len<T: Debug + ?Sized>(t: &T) -> usize {
    format!("{t:?}").len()
}

fn main() {
    println!("{} {}", debug_len("hey"), debug_len(&[1, 2][..])); // 5 6
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s08d_maybe_unsized`

Drop the `?Sized` and the first call is E0277, "the size for values of type `str` cannot be known at compilation time", with the help "consider relaxing the implicit `Sized` restriction". Inside a trait definition the reverse holds: `Self` has no implicit `Sized` bound, which is why traits can be implemented for `str` and `[T]`.

▶ Must fail with E0277: [snippets/s08d_sized_by_default.rs](snippets/s08d_sized_by_default.rs)

### PhantomData and type states

Every type parameter of a struct must be used by a field. If `T` only exists to make types distinct, use `PhantomData<T>`, a zero-sized field that tells the compiler the struct acts as if it owned a `T`:

```rust
use std::marker::PhantomData;

struct Id<T> {
    raw: u32,
    _t: PhantomData<T>,
}

impl<T> Id<T> {
    fn new(raw: u32) -> Self {
        Id { raw, _t: PhantomData }
    }
}

struct User;
struct Order;

fn load_user(id: Id<User>) -> u32 {
    id.raw
}

fn main() {
    let u: Id<User> = Id::new(7);
    let _o: Id<Order> = Id::new(7);
    println!("{}", load_user(u)); // 7
    println!("{}", std::mem::size_of::<Id<User>>()); // 4
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s08e_phantom_id`

Passing `_o` to `load_user` is E0308, expected `Id<User>`, found `Id<Order>`, at zero runtime cost. Two subtleties. First, auto traits follow the phantom type: `Id<Rc<i32>>` is not `Send`, because the struct claims to contain an `Rc`. If the marker is only a tag, `PhantomData<fn() -> T>` avoids that (a function pointer is always `Send` and `Sync`). Second, the choice of phantom type also sets variance and drop check behavior, which the Rustonomicon's PhantomData chapter covers. The same idea drives the type-state builder in exercise 3.

▶ Must fail with E0308: [snippets/s08e_wrong_id_e0308.rs](snippets/s08e_wrong_id_e0308.rs)

```rust
use std::marker::PhantomData;
use std::rc::Rc;

fn assert_send<T: Send>() {}

struct Tag<T> {
    _t: PhantomData<fn() -> T>,
}

assert_send::<Tag<Rc<i32>>>(); // compiles: fn() -> T is Send for any T
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s08f_phantom_fn_tag`

**Quiz:** What happens?

```rust
struct Id<T> {
    raw: u32,
}
```

▶ Must fail with E0392: [snippets/s08g_quiz_unused_param.rs](snippets/s08g_quiz_unused_param.rs)

- **A.** E0392 type parameter `T` is never used.
- **B.** It compiles; unused parameters are treated as phantom automatically.

<details>
<summary>Answer</summary>

**A.** E0392 type parameter `T` is never used.

Right. The compiler needs to know how `T` relates to the struct to compute variance and auto traits, so an unused parameter is an error, and the help suggests "using a marker such as `PhantomData`". Add `_t: PhantomData<T>` (or `PhantomData<fn() -> T>`).

</details>

### Pitfalls

- Const parameters cannot appear in arithmetic in types on stable Rust (`N + 1`), and must be integers, `bool` or `char`.
- A GAT on a trait needs its `where Self: 'a` clause; lending iterators do not work with `for` loops.
- `PhantomData<T>` makes your type inherit `T`'s auto traits; use `PhantomData<fn() -> T>` for pure tags.
- Generic functions taking `&T` usually want `T: ?Sized` so they accept `str`, slices and trait objects.

<a id="s9"></a>

## Exercises

Ordered from warm-up to harder.

**Where to work:** [`src/exercises.rs`](src/exercises.rs) has the types and signatures of all four exercises with `todo!()` bodies (for exercises 3 and 4, replace the placeholder field with your own fields). Check your work with `cargo test -p advanced-02-traits-generics`; the tests are in [`tests/exercises.rs`](tests/exercises.rs). The reference solutions are in [`src/solutions.rs`](src/solutions.rs): `cargo test -p advanced-02-traits-generics --features solutions`.

### 1. Shapes with a default method [Level 1]

Define a trait `Shape` with required methods `area(&self) -> f64` and `name(&self) -> String`, and a provided method `describe` that returns, for a unit circle, `"circle with area 3.14"`. Implement it for `Circle { r }` (keep the default) and `Rect { w, h }` (override `describe` to return `"2x3 rect"` for a 2 by 3 rectangle). Add a generic `total_area` that takes two shapes of possibly different types.

<details>
<summary>Hint</summary>

Use `{:.2}` to format two decimals. For two shapes of different types you need two type parameters, `<A: Shape, B: Shape>`; a single `T` would force both arguments to the same type.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: this is the code of src/solutions.rs, which `cargo test -p advanced-02-traits-generics --features solutions` checks -->
```rust
pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
    fn describe(&self) -> String {
        format!("{} with area {:.2}", self.name(), self.area())
    }
}

pub struct Circle {
    pub r: f64,
}

pub struct Rect {
    pub w: f64,
    pub h: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.r * self.r
    }
    fn name(&self) -> String {
        "circle".to_string()
    }
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        self.w * self.h
    }
    fn name(&self) -> String {
        "rect".to_string()
    }
    fn describe(&self) -> String {
        format!("{}x{} rect", self.w, self.h)
    }
}

pub fn total_area<A: Shape, B: Shape>(a: &A, b: &B) -> f64 {
    a.area() + b.area()
}
```

The provided `describe` calls the required methods through `self`, so each impl's own `name` and `area` are used; `Rect`'s override replaces the default entirely. `total_area` is monomorphized once per pair of types.

</details>

### 2. Vector arithmetic and a generic sum [Level 2]

Write a `Vec2 { x: f64, y: f64 }` that supports `a + b` and `a += b`. Then write one generic function `sum_all` that adds up any iterable of any type that can be added to itself and has a zero, so that it works for `vec![a, b, a]`, for `[1, 2, 3]`, and for an empty `Vec<Vec2>`.

<details>
<summary>Hint</summary>

Bound the item type with `Add<Output = T> + Default`, take `I: IntoIterator<Item = T>`, and fold from `T::default()`. `AddAssign` can reuse `Add` if `Vec2` is `Copy`.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: this is the code of src/solutions.rs, which `cargo test -p advanced-02-traits-generics --features solutions` checks -->
```rust
use std::ops::{Add, AddAssign};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + o.x,
            y: self.y + o.y,
        }
    }
}

impl AddAssign for Vec2 {
    fn add_assign(&mut self, o: Vec2) {
        *self = *self + o;
    }
}

pub fn sum_all<T, I>(items: I) -> T
where
    I: IntoIterator<Item = T>,
    T: Add<Output = T> + Default,
{
    items.into_iter().fold(T::default(), |acc, x| acc + x)
}
```

The equality constraint `Output = T` is what lets the fold feed each result back in as the accumulator, and `Default` supplies the identity element, so the same code works for integers and vectors. A call on an empty vector needs a turbofish, `sum_all(Vec::<Vec2>::new())`, because nothing else fixes the element type.

</details>

### 3. A type-state builder [Level 3]

Write a `RequestBuilder<State>` with marker types `NoUrl` and `HasUrl`. `RequestBuilder::new()` starts in `NoUrl`; `url(..)` moves to `HasUrl`; `header(k, v)` works in either state; `build()` exists only in `HasUrl`. Calling `build()` before `url(..)` must be a compile error:

```text
error[E0599]: no method named `build` found for struct `RequestBuilder<NoUrl>` in the current scope
   = note: the method was found for `RequestBuilder<HasUrl>`
```

▶ Must fail with E0599: [snippets/s09c_build_before_url.rs](snippets/s09c_build_before_url.rs)

<details>
<summary>Hint</summary>

Store the state as `_state: PhantomData<State>`. Put `new` and `url` in `impl RequestBuilder<NoUrl>`, `header` in `impl<S> RequestBuilder<S>`, and `build` in `impl RequestBuilder<HasUrl>`. Transitions consume `self` and return a builder of the new type.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: this is the code of src/solutions.rs, which `cargo test -p advanced-02-traits-generics --features solutions` checks -->
```rust
use std::marker::PhantomData;

pub struct NoUrl;
pub struct HasUrl;

#[derive(Debug, PartialEq)]
pub struct Request {
    pub url: String,
    pub headers: Vec<(String, String)>,
}

pub struct RequestBuilder<State> {
    url: Option<String>,
    headers: Vec<(String, String)>,
    _state: PhantomData<State>,
}

impl RequestBuilder<NoUrl> {
    pub fn new() -> Self {
        RequestBuilder {
            url: None,
            headers: Vec::new(),
            _state: PhantomData,
        }
    }

    pub fn url(self, url: &str) -> RequestBuilder<HasUrl> {
        RequestBuilder {
            url: Some(url.to_string()),
            headers: self.headers,
            _state: PhantomData,
        }
    }
}

impl Default for RequestBuilder<NoUrl> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S> RequestBuilder<S> {
    pub fn header(mut self, k: &str, v: &str) -> Self {
        self.headers.push((k.to_string(), v.to_string()));
        self
    }
}

impl RequestBuilder<HasUrl> {
    pub fn build(self) -> Request {
        Request {
            url: self.url.expect("HasUrl guarantees a url"),
            headers: self.headers,
        }
    }
}
```

`build` lives in an impl block for one instantiation (section 1), so on `RequestBuilder<NoUrl>` it does not exist and the call is E0599. `PhantomData` is zero-sized, so the state costs nothing at runtime, and the `expect` can never fire because only `url` produces a `HasUrl` builder.

</details>

### 4. A const-generic fixed-capacity stack [Level 4]

Write `Stack<T, const N: usize>` that stores up to `N` items inline with no heap allocation and works for any `T` (not only `Copy`). Provide `new`, `push` returning `Result<(), T>` (giving the value back when full), `pop`, `peek`, `len`, `is_full`, and an associated const `CAPACITY` (the stub also asks for `is_empty` and a `Default` impl, which Clippy expects next to `len` and `new`). A `Stack<u8, 0>` must reject every push.

<details>
<summary>Hint</summary>

Use `[Option<T>; N]` plus a length. `[None; N]` requires `Option<T>: Copy`; an inline const block, `[const { None }; N]`, does not. `Option::take` moves a value out of a slot, and `checked_sub` handles the empty case in `peek`.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: this is the code of src/solutions.rs, which `cargo test -p advanced-02-traits-generics --features solutions` checks -->
```rust
pub struct Stack<T, const N: usize> {
    items: [Option<T>; N],
    len: usize,
}

impl<T, const N: usize> Stack<T, N> {
    pub const CAPACITY: usize = N;

    pub fn new() -> Self {
        Stack {
            items: [const { None }; N],
            len: 0,
        }
    }

    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == N {
            return Err(value);
        }
        self.items[self.len] = Some(value);
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        self.items[self.len].take()
    }

    pub fn peek(&self) -> Option<&T> {
        self.len.checked_sub(1).and_then(|i| self.items[i].as_ref())
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn is_full(&self) -> bool {
        self.len == N
    }
}

impl<T, const N: usize> Default for Stack<T, N> {
    fn default() -> Self {
        Self::new()
    }
}
```

The capacity is part of the type, so each `N` gets its own monomorphized code and the array lives inline. The inline const block makes the repeat expression evaluate `None` once per element instead of copying, which is what lets `T` be non-`Copy`; returning the rejected value in `Err` means a full stack never drops data.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **Monomorphization:** one copy of generic code per set of concrete types; fast, but costs compile time and size. Keep generic shells thin.
- **Inference errors:** E0282 (unconstrained), E0283 (ambiguous impl), E0284 (ambiguous associated type). Fix with an annotation or turbofish.
- **Bounds:** put them on impls and functions, not on struct definitions. `where` is required for bounds on projections and compound types.
- **impl Trait args:** one anonymous parameter each; no turbofish for them (E0107).
- **Associated type vs parameter:** one impl per type (output) versus many (input).
- **Supertraits:** checked at every impl, implied wherever the subtrait is a bound. No `super` call to an overridden default.
- **Coherence:** at most one impl per trait and type. Overlap gives E0119; the orphan rule gives E0117; newtype around it.
- **Method lookup:** deref chain, then by value, `&`, `&mut` at each step; inherent before trait. Disambiguate with `<Type as Trait>::`.
- **Conversions:** implement `From` and `Display`; get `Into` and `ToString` free.
- **Advanced:** const generics take integers, `bool`, `char`; GATs enable lending iterators; `PhantomData` carries type-level state.

| Error | Main line | Usual fix |
|---|---|---|
| E0277 | the trait bound `X: Trait` is not satisfied | Implement the trait, add a bound, or pass a different type |
| E0282 | type annotations needed | Annotate the binding or use a turbofish |
| E0599 | the method exists ... but its trait bounds were not satisfied | Satisfy the impl block's bounds, or import the trait |
| E0119 | conflicting implementations of trait | Remove the overlap; often a blanket impl already covers it |
| E0117 | only traits defined in the current crate can be implemented for types defined outside of the crate | Wrap the foreign type in a newtype |
| E0034 | multiple applicable items in scope | `Trait::method(&x)` or `<T as Trait>::method` |
| E0790 | cannot call associated function on trait without specifying the corresponding `impl` type | `<Type as Trait>::function()` |
| E0392 | type parameter `T` is never used | Add a `PhantomData` field |

**Quiz:** Final check. `Meters` implements both `From<i32>` and `From<i64>`. Compare with the `u64` quiz in section 3: what happens here?

```rust
struct Meters(f64);

impl From<i32> for Meters {
    fn from(v: i32) -> Self {
        Meters(v as f64)
    }
}

impl From<i64> for Meters {
    fn from(v: i64) -> Self {
        Meters(v as f64)
    }
}

fn main() {
    let m: Meters = 5.into();
    println!("{}", m.0);
}
```

▶ Run: `cargo run -p advanced-02-traits-generics --example s10a_quiz_from_literal_fallback`

- **A.** E0283: two impls fit the literal, so annotations are needed.
- **B.** It prints `5`: the ambiguous literal falls back to `i32`, and `From<i32>` exists.
- **C.** E0277: the trait bound `Meters: From<i64>` is not satisfied.

<details>
<summary>Answer</summary>

**B.** It prints `5`: the ambiguous literal falls back to `i32`, and `From<i32>` exists.

Right. Same mechanism as the `u64` case: inference does not choose among impls, the literal stays `{integer}`, and it falls back to `i32`. This time `Meters: From<i32>` exists, so it compiles. Whether such code compiles depends on which impls happen to exist, which is a good reason to suffix literals passed to `.into()`.

</details>

---

Further reading: [The Book: generic types, traits and lifetimes](https://doc.rust-lang.org/book/ch10-00-generics.html) · [The Book: traits](https://doc.rust-lang.org/book/ch10-02-traits.html) · [Reference: implementations and the orphan rule](https://doc.rust-lang.org/reference/items/implementations.html) · [Reference: method call expressions](https://doc.rust-lang.org/reference/expressions/method-call-expr.html) · [std::ops](https://doc.rust-lang.org/std/ops/index.html) · [std::convert](https://doc.rust-lang.org/std/convert/index.html) · [PhantomData](https://doc.rust-lang.org/std/marker/struct.PhantomData.html) · [Rustonomicon: PhantomData](https://doc.rust-lang.org/nomicon/phantom-data.html) · [Cargo: SemVer compatibility](https://doc.rust-lang.org/cargo/reference/semver.html) · [E0117](https://doc.rust-lang.org/error_codes/E0117.html) · [API guidelines: future proofing](https://rust-lang.github.io/api-guidelines/future-proofing.html)

[Back to the Advanced Rust overview](../README.md)

[Next: Trait objects and dispatch](../03-trait-objects/README.md)
