*Rust Basics · Deep dive 7 of 12*

# Structs, enums and pattern matching

Product types, sum types, and the pattern language that takes them apart. By the end you should be able to model a domain so that invalid states don't compile. Every code block is backed by a file in this crate that is checked with rustc 1.97 on the 2024 edition; you can also paste any of them into the [Rust Playground](https://play.rust-lang.org/).

**Sections:** [1 · Defining structs](#s1) · [2 · impl & receivers](#s2) · [3 · Derives & newtypes](#s3) · [4 · Enums with data](#s4) · [5 · match](#s5) · [6 · Destructuring & binding modes](#s6) · [7 · if let, let-else, matches!](#s7) · [8 · Modelling state](#s8) · [Exercises](#ex) · [Cheat sheet](#recap)

## How to use this lesson

- Every runnable code block is an example in [`examples/`](examples/). The line under each block gives the command, for example `cargo run -p basics-07-structs-enums --example s01_struct_shapes`.
- Every block that is meant to fail to compile is a file in [`snippets/`](snippets/) whose header names the error it must produce. To see the full compiler message, run `rustc --edition 2024 snippets/<name>.rs`.
- Quiz answers link to the file that proves them, so open the answer first.
- The exercises are in [`src/exercises.rs`](src/exercises.rs). Run `cargo test -p basics-07-structs-enums` until it passes. Reference solutions are in [`src/solutions.rs`](src/solutions.rs) (`cargo test -p basics-07-structs-enums --features solutions`).
- `cargo xtask check course/01-basics/07-structs-enums` checks every example, snippet and test of this lesson.

<a id="s1"></a>

## Defining structs: named, tuple and unit

A struct is a *product type*: a value holds all of its fields at once. Rust has three shapes. **Named-field** structs are the everyday kind. **Tuple structs** have positional fields, accessed as `.0`, `.1`, and are mostly used for newtypes and small value types. **Unit structs** have no fields at all, are zero-sized, and are useful as markers or as a type to hang trait impls on.

```rust
struct User {
    username: String,
    email: String,
    active: bool,
    sign_in_count: u64,
}
struct Rgb(u8, u8, u8);      // tuple struct
struct Marker;                // unit struct, size_of::<Marker>() == 0

fn build_user(username: String, email: String) -> User {
    // field init shorthand: `username` means `username: username`
    User { username, email, active: true, sign_in_count: 1 }
}

let black = Rgb(0, 0, 0);
let Rgb(r, g, b) = black;     // tuple structs destructure like tuples
let _m = Marker;              // the type name is also its only value
println!("{r} {g} {b}, size of Marker: {}", std::mem::size_of::<Marker>()); // 0 0 0, size of Marker: 0
```

▶ Run: `cargo run -p basics-07-structs-enums --example s01_struct_shapes`

Mutability belongs to the *binding*, not to individual fields: either the whole `let mut u` is mutable or none of it is. Fields are private outside the defining module unless marked `pub`, which is why library structs usually come with a constructor function.

### Struct update syntax and its move pitfall

`..base` fills every field you didn't list from another value of the same type. It must come last. It is *not* a clone: each remaining field is moved or copied out of `base` exactly as if you had written `field: base.field`.

```rust
let u1 = build_user(String::from("ferris"), String::from("f@rust.dev"));
let u2 = User { email: String::from("crab@rust.dev"), ..u1 };

println!("{}", u1.email);     // ok: email was given explicitly, never moved out of u1
println!("{}", u1.active);    // ok: bool is Copy
// println!("{}", u1.username);
//   error[E0382]: borrow of moved value: `u1.username`
// println!("{:?}", u1);  (with #[derive(Debug)])
//   error[E0382]: borrow of partially moved value: `u1`
```

▶ Run: `cargo run -p basics-07-structs-enums --example s01_struct_update`

▶ The two commented-out lines must fail with E0382: [snippets/s01_moved_field.rs](snippets/s01_moved_field.rs), [snippets/s01_partially_moved_whole.rs](snippets/s01_partially_moved_whole.rs)

> `u1` is now **partially moved**. You can still use its unmoved fields individually, but not `u1` as a whole (no passing it, printing it, or calling a `&self` method on it). If you need both values intact, write `..u1.clone()`. The common idiom `..Default::default()` is safe because the base is a temporary.

**Quiz:** After `let u2 = User { email: String::from("crab@rust.dev"), ..u1 };`, which line compiles?

- **A.** `println!("{}", u1.username);`
- **B.** `println!("{}", u1.email);`
- **C.** `let u3 = u1;`

<details>
<summary>Answer</summary>

**B.** `println!("{}", u1.email);`

Right. Only the fields taken from `..u1` move, and `email` was supplied explicitly, so `u1.email` is untouched. `u1.username` moved into `u2` (A is E0382, "borrow of moved value: `u1.username`"), and moving `u1` whole (C) is E0382, "use of partially moved value: `u1`".

▶ Option A must fail with E0382: [snippets/s01_moved_field.rs](snippets/s01_moved_field.rs). Option C must fail with E0382: [snippets/quiz_s01_partially_moved_whole_moved.rs](snippets/quiz_s01_partially_moved_whole_moved.rs)

</details>

**Quiz:** With `#[derive(Debug, Clone, Copy)] struct P3 { x: i32, y: i32, z: i32 }`, does this compile?

```rust
let p1 = P3 { x: 1, y: 2, z: 3 };
let p2 = P3 { z: 9, ..p1 };
println!("{:?} {:?}", p1, p2);
```

- **A.** Yes: `P3 { x: 1, y: 2, z: 3 } P3 { x: 1, y: 2, z: 9 }`
- **B.** No: `p1` was moved by `..p1`

<details>
<summary>Answer</summary>

**A.** Yes: `P3 { x: 1, y: 2, z: 3 } P3 { x: 1, y: 2, z: 9 }`

Right. Struct update moves or copies field by field. Every field taken from `p1` is an `i32`, which is Copy, so nothing moves and `p1` stays fully usable. (Here `P3` is Copy too, but the same holds for a non-Copy struct whose taken fields are all Copy.)

▶ Run: `cargo run -p basics-07-structs-enums --example quiz_s01_copy_fields_update`

</details>

### Pitfalls

- Struct update is field-wise move, not clone. Watch for `String`, `Vec`, `Box` fields.
- You can't mark one field `mut`; use interior mutability (`Cell`, `RefCell`) if you really need that.
- A unit struct `struct Marker;` and an empty braced struct `struct Empty {}` are different declarations. The unit struct also defines a constant named `Marker`, so you can write `Marker` (or `Marker {}`). The braced one defines only the type, so it must be built as `Empty {}`; a bare `Empty` is E0423 ([snippets/s01_empty_braces_not_a_value.rs](snippets/s01_empty_braces_not_a_value.rs); both shapes run in `cargo run -p basics-07-structs-enums --example s01_unit_vs_empty_braces`).

<a id="s2"></a>

## impl blocks, receivers and associated functions

Behaviour lives in `impl` blocks, separate from the data. A type can have any number of `impl` blocks. Inside one, `Self` is an alias for the type being implemented. A function whose first parameter is some form of `self` is a **method**; one without is an **associated function**, called with `Type::name(...)`. Rust has no constructors; `new` is just a naming convention for an associated function returning `Self`.

```rust
struct Counter { name: String, count: u32 }

impl Counter {
    fn new(name: &str) -> Self {            // associated function
        Self { name: name.to_string(), count: 0 }
    }
    fn get(&self) -> u32 { self.count }       // self: &Self, shared borrow
    fn bump(&mut self) { self.count += 1; }  // self: &mut Self, exclusive borrow
    fn into_name(self) -> String { self.name } // self: Self, consumes the value
}

let mut c = Counter::new("hits");
c.bump();                     // auto-ref: same as Counter::bump(&mut c)
Counter::bump(&mut c);       // fully qualified call, identical meaning
println!("{}", c.get());      // 2
let name = c.into_name();     // c is moved; it can't be used after this
println!("{name}");           // hits
```

▶ Run: `cargo run -p basics-07-structs-enums --example s02_counter_receivers`

The three receivers are shorthand: `&self` is `self: &Self`, `&mut self` is `self: &mut Self`, `self` is `self: Self`. Method-call syntax automatically adds `&`, `&mut` or `*` to make the receiver fit, which is why there is no `->` operator in Rust.

> Pick the weakest receiver that works. `&self` for queries, `&mut self` for in-place updates, `self` when the method transforms the value into something else (`into_*` conversions, builders, state transitions). A `self` method on a Copy type just copies, so it doesn't "consume" anything observable.

**Quiz:** What does the compiler say?

```rust
let c = Counter::new("hits");
c.bump();
```

- **A.** Nothing; method calls borrow mutably as needed
- **B.** error[E0596]: cannot borrow `c` as mutable, as it is not declared as mutable
- **C.** error[E0382]: use of moved value

<details>
<summary>Answer</summary>

**B.** error[E0596]: cannot borrow `c` as mutable, as it is not declared as mutable

Right. Auto-ref inserts `&mut c`, and you can only take `&mut` of a `mut` binding. The fix is `let mut c`.

▶ Must fail with E0596: [snippets/quiz_s02_bump_immutable.rs](snippets/quiz_s02_bump_immutable.rs)

</details>

**Quiz:** What happens?

```rust
let mut c = Counter::new("hits");
let n = c.into_name();
println!("{} {}", n, c.get());
```

- **A.** Prints `hits 0`
- **B.** error[E0382]: borrow of moved value: `c`
- **C.** Prints `hits` then panics

<details>
<summary>Answer</summary>

**B.** error[E0382]: borrow of moved value: `c`

Right. `into_name(self)` takes `c` by value, so `c` is moved into the call. Calling `get` afterwards needs `&c`, which is E0382. (rustc also warns that `c` does not need to be `mut`.)

▶ Must fail with E0382: [snippets/quiz_s02_use_after_into_name.rs](snippets/quiz_s02_use_after_into_name.rs)

</details>

### Pitfalls

- Returning `&mut self` from setters enables chaining, but returning `Self` (taking `self`) is the usual builder style; don't mix them in one builder.
- `Self` also works in patterns and expressions: `Self { name, .. }`, `Self::Variant` for enums.
- Calling a `&mut self` method while you hold a `&` to a field (for example, iterating `&self.items` and calling `self.bump()` inside) is E0502 ([snippets/s02_mut_method_while_iterating_field.rs](snippets/s02_mut_method_while_iterating_field.rs)). Restructure so the borrows don't overlap.

<a id="s3"></a>

## Derives, Debug formatting and the newtype pattern

A user-defined type implements no traits by default: you can't print it, compare it, or copy it until you say so. `#[derive(...)]` generates the obvious field-by-field implementations.

```rust
#[derive(Debug, Clone, PartialEq, Default)]
struct Counter { name: String, count: u32 }

let c = Counter { name: "hits".into(), count: 2 };
let d = c.clone();            // Clone: explicit deep copy
println!("{}", c == d);         // PartialEq: true (every field equal)
println!("{:?}", c);           // Counter { name: "hits", count: 2 }
println!("{:#?}", c);          // pretty-printed, one field per line:
// Counter {
//     name: "hits",
//     count: 2,
// }
println!("{:?}", Counter::default()); // Counter { name: "", count: 0 }
let v = dbg!(c.count + 1);     // prints "[src/main.rs:L:C] c.count + 1 = 3" to stderr, returns 3
```

▶ Run: `cargo run -p basics-07-structs-enums --example s03_derives` (the `dbg!` line shows the example's own path)

- **Debug** powers `{:?}` and `{:#?}`. User-facing `{}` needs a hand-written `Display` impl; it can't be derived.
- **Clone** requires every field to be Clone. **Copy** additionally requires Clone and all-Copy fields; deriving Copy on a struct with a `String` is E0204 ([snippets/s03_copy_with_string_field.rs](snippets/s03_copy_with_string_field.rs)).
- **PartialEq** compares fields in order; for enums, the variant first, then its fields. Without it, `a == b` is E0369 ([snippets/s03_eq_without_partialeq.rs](snippets/s03_eq_without_partialeq.rs)).
- **Default** requires every field to be Default. For an enum, mark one unit variant `#[default]`; omitting it is E0665 ([snippets/s03_default_enum_without_attr.rs](snippets/s03_default_enum_without_attr.rs)).

```rust
#[derive(Debug, Default)]
struct Config { verbose: bool, retries: u32, name: String }
let cfg = Config { retries: 3, ..Default::default() };
println!("{cfg:?}");                   // Config { verbose: false, retries: 3, name: "" }

#[derive(Debug, Default)]
enum Level { #[default] Low, High }
println!("{:?}", Level::default());    // Low
```

▶ Run: `cargo run -p basics-07-structs-enums --example s03_default_config`

### The newtype pattern

A one-field tuple struct wraps an existing type to give it a new identity. It has the same layout as the inner type (add `#[repr(transparent)]` if you need that guaranteed, e.g. for FFI), so it costs nothing at runtime. It buys you three things: the compiler stops you mixing up values of the same underlying type; you can implement traits (yours or foreign) on it, sidestepping the orphan rule; and you control exactly which operations are exposed.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct UserId(u64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Meters(f64);

impl std::ops::Add for Meters {
    type Output = Meters;
    fn add(self, o: Meters) -> Meters { Meters(self.0 + o.0) }
}
println!("{:?}", Meters(1.5) + Meters(2.0)); // Meters(3.5)

// Implementing a foreign trait (Display) for a foreign type (Vec) via a wrapper:
struct Lines(Vec<String>);
impl std::fmt::Display for Lines {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}
println!("{}", Lines(vec!["a".into(), "b".into()])); // [a, b]
```

▶ Run: `cargo run -p basics-07-structs-enums --example s03_newtypes`

**Quiz:** Which output does `println!("{:#?}", Some(Level::High))` produce?

- **A.** `Some(High)`
- **B.** `Some(`, then `High,` indented, then `)`, on three lines
- **C.** `Some(Level::High)`

<details>
<summary>Answer</summary>

**B.** `Some(`, then `High,` indented, then `)`, on three lines

Right. The alternate flag `#` puts each field of every tuple-like or struct-like value on its own indented line (four spaces) with a trailing comma, even for a single field. Debug prints the variant name without the enum path:

```text
Some(
    High,
)
```

▶ Run: `cargo run -p basics-07-structs-enums --example quiz_s03_pretty_debug_option`

</details>

**Quiz:** Given `struct Meters(f64);` with no trait impls, what does `let x: f64 = Meters(1.0);` do?

- **A.** Compiles; a newtype is transparent to the type checker
- **B.** error[E0308]: mismatched types
- **C.** Compiles with a warning

<details>
<summary>Answer</summary>

**B.** error[E0308]: mismatched types

Right. That is the point of a newtype: `Meters` and `f64` are distinct types. Unwrap explicitly with `.0`, or implement `From` for a deliberate conversion.

▶ Must fail with E0308: [snippets/quiz_s03_newtype_is_distinct.rs](snippets/quiz_s03_newtype_is_distinct.rs)

</details>

### Pitfalls

- `derive(Clone)` on a generic `struct W<T>` adds a `T: Clone` bound, even if the field is `Rc<T>` or `PhantomData<T>`. Write the impl by hand when that bound is wrong.
- Derived `PartialEq` on a struct containing `f64` can't also derive `Eq` (NaN != NaN; trying is E0277, `f64: Eq` is not satisfied, see [snippets/s03_eq_with_f64_field.rs](snippets/s03_eq_with_f64_field.rs)), so it can't be a `HashMap` key.
- Implementing `Deref` on a newtype to "inherit" the inner methods works but erases the type safety you wanted; prefer forwarding the few methods you need.

<a id="s4"></a>

## Enums with data, and enum methods

An enum is a *sum type*: a value is exactly one of its variants. Each variant can be unit-like, tuple-like or struct-like, and carry different data. Think of it as a tagged union whose tag the compiler always checks.

```rust
#[derive(Debug)]
enum Message {
    Quit,                       // no data
    Move { x: i32, y: i32 },     // named fields
    Write(String),              // one positional field
    ChangeColor(u8, u8, u8),   // several positional fields
}

impl Message {
    fn describe(&self) -> String {
        match self {
            Self::Quit => "quit".to_string(),
            Self::Move { x, y } => format!("move to ({x}, {y})"),
            Self::Write(text) => format!("write {text:?}"),
            Self::ChangeColor(r, g, b) => format!("color #{r:02x}{g:02x}{b:02x}"),
        }
    }
}

let m = Message::ChangeColor(255, 128, 0);
println!("{}", m.describe());   // color #ff8000
let w = Message::Write;          // tuple variants are also constructor functions: fn(String) -> Message
println!("{}", w(String::from("hi")).describe()); // write "hi"
```

▶ Run: `cargo run -p basics-07-structs-enums --example s04_message_enum`

Memory: an enum is as large as its largest variant plus room for the tag, rounded for alignment. The compiler uses *niches* (bit patterns a field can never hold) to hide the tag when possible. The best-known case is that `Option<Box<T>>`, `Option<&T>` and `Option<NonZeroU32>` are the same size as the inner type, because `None` is stored as the null or zero value.

> Variants are **not types**. You can't write `fn f(m: Message::Move)` (that is E0573, "expected type, found variant"; see [snippets/quiz_s04_variant_is_not_a_type.rs](snippets/quiz_s04_variant_is_not_a_type.rs)). If you need to pass around one variant's data on its own, give it a struct: `Move(MoveData)`.

**Quiz:** On a 64-bit target, what is `std::mem::size_of::<Option<Box<i32>>>()`?

- **A.** 8
- **B.** 9
- **C.** 16

<details>
<summary>Answer</summary>

**A.** 8

Right. A `Box` can never be null, so `None` uses the null pointer as its representation. This niche optimisation is guaranteed for `Box`, references, `NonNull` and the `NonZero*` integers. By contrast, `Option<u32>` is 8 bytes: every `u32` bit pattern is a valid value, so the tag needs its own room.

▶ Run: `cargo run -p basics-07-structs-enums --example quiz_s04_niche_sizes` (prints 8, 8, 4, 8 on a 64-bit target)

</details>

**Quiz:** Does `fn area_of(m: Message::Move) -> i32 { ... }` compile?

- **A.** Yes, it restricts the argument to the Move variant
- **B.** No: error[E0573], expected type, found variant

<details>
<summary>Answer</summary>

**B.** No: error[E0573], expected type, found variant

Right. Variants are constructors and patterns, not types. Take a `Message` and match, or extract the payload into its own struct type.

▶ Must fail with E0573: [snippets/quiz_s04_variant_is_not_a_type.rs](snippets/quiz_s04_variant_is_not_a_type.rs)

</details>

### Pitfalls

- One huge variant bloats every value of the enum. Box the large payload (`Big(Box<Huge>)`); Clippy's `large_enum_variant` lint flags this.
- C-like enums can have explicit discriminants and be cast with `as` (`Color::Red as u8`), but casting an integer back to an enum is not allowed (E0605, "non-primitive cast", see [snippets/s04_int_to_enum_cast.rs](snippets/s04_int_to_enum_cast.rs)); write a `TryFrom` impl.
- Libraries that may add variants later should mark the enum `#[non_exhaustive]`, which forces downstream crates to include a wildcard arm.

<a id="s5"></a>

## match: exhaustiveness, bindings, guards and @

`match` is an expression. It tries arms top to bottom and runs the first whose pattern matches (and whose guard, if any, is true). All arms must produce the same type. The compiler proves the arms cover every possible value; if they don't, you get **E0004** with the missing pattern spelled out.

```rust
enum Light { Red, Yellow, Green }
let l = Light::Green;
match l {
    Light::Red => println!("stop"),
    Light::Yellow => println!("slow"),
}
// error[E0004]: non-exhaustive patterns: `Light::Green` not covered
```

▶ Must fail with E0004: [snippets/s05_non_exhaustive_light.rs](snippets/s05_non_exhaustive_light.rs)

Exhaustiveness also works for integers, `bool`, tuples and nested patterns. A `u8` split as `0..=127` and `128..=255` needs no wildcard (`cargo run -p basics-07-structs-enums --example s05_range_patterns`).

```rust
fn classify(n: i32) -> &'static str {
    match n {
        i32::MIN..=-1 => "negative",     // inclusive range pattern
        0 => "zero",                     // literal
        x if x % 2 == 0 => "positive even", // binding + guard
        _ => "positive odd",             // wildcard: matches anything, binds nothing
    }
}

fn age_group(age: u8) -> String {
    match age {
        0 => "newborn".to_string(),
        n @ 1..=12 => format!("child of {n}"),   // @ binds the value AND tests a pattern
        n @ (13..=19) => format!("teen of {n}"),
        _ => "adult".to_string(),
    }
}
// age_group(7) == "child of 7", age_group(15) == "teen of 15", age_group(40) == "adult"
```

▶ Run: `cargo run -p basics-07-structs-enums --example s05_classify_and_age_group`

Alternatives use `|`: `Light::Red | Light::Yellow => ...`. A guard applies to the whole arm, including every alternative, so `A | B if cond` means `(A | B) if cond`.

**Quiz:** What does the compiler say?

```rust
fn f(o: Option<i32>) -> i32 {
    match o {
        Some(n) if n > 0 => n,
        None => 0,
    }
}
```

- **A.** Compiles; non-positive values fall through and return 0
- **B.** error[E0004]: non-exhaustive patterns: `Some(_)` not covered
- **C.** error[E0004]: `Some(i32::MIN..=0)` not covered

<details>
<summary>Answer</summary>

**B.** error[E0004]: non-exhaustive patterns: `Some(_)` not covered

Right. The compiler doesn't reason about guard conditions, so arms with guards don't count towards exhaustivity (rustc even adds the note "match arms with guards don't count towards exhaustivity"). Add `Some(_) => ...` or drop the guard.

▶ Must fail with E0004: [snippets/quiz_s05_guard_not_exhaustive.rs](snippets/quiz_s05_guard_not_exhaustive.rs)

</details>

**Quiz:** Predict the output:

```rust
let expected = 3;
let n = 7;
match n {
    expected => println!("matched {expected}"),
    _ => println!("other"),
}
```

- **A.** `other`
- **B.** `matched 7` (with "unreachable pattern" and "unused variable" warnings)
- **C.** `matched 3`

<details>
<summary>Answer</summary>

**B.** `matched 7` (with "unreachable pattern" and "unused variable" warnings)

Right. A plain identifier in a pattern is a fresh binding that matches anything; it shadows the outer `expected`. To compare against a value, use a guard (`x if x == expected`) or a `const EXPECTED: i32 = 3;`, which patterns do treat as a value.

▶ Run: `cargo run -p basics-07-structs-enums --example quiz_s05_binding_shadows_value`

▶ Compiles with a warning ("unreachable pattern", plus "unused variable: `expected`"): [snippets/quiz_s05_binding_shadows_value_warns.rs](snippets/quiz_s05_binding_shadows_value_warns.rs)

</details>

### Pitfalls

- Prefer listing variants over `_` on your own enums: a wildcard means adding a variant later won't produce E0004 where it should.
- Arm order matters: a broad arm above a narrow one makes the narrow one unreachable (a warning, not an error).
- Exclusive range patterns `a..b` are stable since Rust 1.80 (`0..10` matches 0 to 9, see the `s05_range_patterns` example). Older code and older compilers use `a..=b`.

<a id="s6"></a>

## Destructuring, nested patterns and binding modes

Patterns mirror construction syntax, so anything you can build you can take apart, to any depth, in `let`, function parameters, `match`, `if let` and `for`.

```rust
struct Point { x: i32, y: i32 }
enum Shape { Circle { center: Point, radius: f64 }, Line(Point, Point) }

let Point { x, y: py } = Point { x: 1, y: 2 };   // rename a field with `field: name`
let (a, (_, c)) = (1, (2, 3));                 // nested tuples, _ ignores
println!("{x} {py} {a} {c}");                  // 1 2 1 3

let shape = Shape::Line(Point { x: 0, y: 0 }, Point { x: 3, y: 4 });
match &shape {
    Shape::Circle { center: Point { x: 0, y: 0 }, radius } => println!("origin circle r={radius}"),
    Shape::Circle { radius, .. } => println!("circle r={radius}"), // .. ignores remaining fields
    Shape::Line(Point { x: x1, y: y1 }, Point { x: x2, y: y2 }) => {
        let len = (((x2 - x1).pow(2) + (y2 - y1).pow(2)) as f64).sqrt();
        println!("line len={len}");                // line len=5
    }
}

// Slice patterns
let v = vec![1, 2, 3];
match v.as_slice() {
    [] => println!("empty"),
    [one] => println!("one {one}"),
    [head, rest @ ..] => println!("head {head} rest {rest:?}"), // head 1 rest [2, 3]
}
```

▶ Run: `cargo run -p basics-07-structs-enums --example s06_destructuring`

### Binding modes: move, ref, ref mut, and "match ergonomics"

By default a binding takes its value **by move** (or copy). Matching an owned `Option<String>` with `Some(s)` moves the `String` out, leaving the original partially moved. There are two ways to borrow instead:

```rust
let name: Option<String> = Some(String::from("Ferris"));

// 1. Match on a reference. A non-reference pattern meeting a &T switches the
//    default binding mode to `ref`, so s: &String. (RFC 2005, "match ergonomics")
match &name {
    Some(s) => println!("{s} ({})", s.len()),
    None => {}
}

// 2. Say `ref` explicitly while matching the owned value.
match name {
    Some(ref s) => println!("{s}"),
    None => {}
}
println!("{:?}", name);    // still owned: Some("Ferris")

let mut maybe = Some(5);
if let Some(n) = &mut maybe { *n += 1; }                 // n: &mut i32
match maybe { Some(ref mut n) => *n *= 10, None => {} } // same, explicit
println!("{maybe:?}");    // Some(60)

// The reverse: a & pattern dereferences, copying out of a reference.
let v = vec![1, 2, 3];
if let Some(&first) = v.first() { println!("{}", first + 1); } // first: i32, not &i32
```

▶ Run: `cargo run -p basics-07-structs-enums --example s06_binding_modes`

> Modern code mostly uses option 1 (match on `&x` or `&mut x`) and writes `ref` only when matching an owned place. In the 2024 edition, writing `Some(ref s)` against `&name` is an error, "cannot explicitly borrow within an implicitly-borrowing pattern", and rustc suggests removing the `ref` ([snippets/s06_ref_in_implicitly_borrowing_pattern.rs](snippets/s06_ref_in_implicitly_borrowing_pattern.rs)). The 2021 edition accepted it as redundant.

**Quiz:** In `match &name { Some(s) => ..., None => ... }` with `name: Option<String>`, what is the type of `s`?

- **A.** `String`
- **B.** `&String`
- **C.** It doesn't compile: the pattern should be `&Some(s)`

<details>
<summary>Answer</summary>

**B.** `&String`

Right. The scrutinee is `&Option<String>`, the pattern `Some(s)` isn't a reference pattern, so the compiler auto-dereferences and sets the default binding mode to `ref`. `&Some(ref s)` is the long-hand it replaces.

▶ Proof by type annotation: `cargo run -p basics-07-structs-enums --example quiz_s06_match_ergonomics_type`

</details>

**Quiz:** What happens?

```rust
let name: Option<String> = Some(String::from("Ferris"));
match name {
    Some(s) => println!("{s}"),
    None => {}
}
println!("{:?}", name);
```

- **A.** Prints `Ferris` then `Some("Ferris")`
- **B.** error[E0382]: borrow of partially moved value: `name`
- **C.** Prints `Ferris` then `None`

<details>
<summary>Answer</summary>

**B.** error[E0382]: borrow of partially moved value: `name`

Right. Matching the owned value binds `s` by move, taking the `String` out of `name`. rustc's help ("borrow this binding in the pattern to avoid moving the value") suggests `Some(ref s)`; `match &name` works too.

▶ Must fail with E0382: [snippets/quiz_s06_match_moves_out.rs](snippets/quiz_s06_match_moves_out.rs)

</details>

### Pitfalls

- Matching `self.field` by value inside a `&self` method with a moving binding is E0507 ("cannot move out of `self.nickname` as enum variant `Some` which is behind a shared reference", see [snippets/s06_move_out_of_self_field.rs](snippets/s06_move_out_of_self_field.rs)). Match `&self.field`.
- `_` never binds, so `Some(_)` doesn't move; `Some(_x)` does bind (and move), it just silences the unused warning.
- `..` may appear only once per tuple or slice pattern; `[a, .., b, .., c]` is ambiguous and rejected ("`..` can only be used once per slice pattern", [snippets/s06_two_rest_patterns.rs](snippets/s06_two_rest_patterns.rs)).

<a id="s7"></a>

## if let, while let, let-else and matches!

When you care about one shape and want to ignore the rest, a full `match` is noisy. Rust has lighter forms. They are not checked for exhaustiveness, which is exactly the point.

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Token { Num(i64), Plus, Minus, Eof }

let t = Token::Num(42);

// if let: one pattern, optional else
if let Token::Num(n) = t {
    println!("number {n}");
} else {
    println!("not a number");
}

// while let: loop while the pattern matches
let mut stack = vec![1, 2, 3];
while let Some(top) = stack.pop() { print!("{top} "); }   // 3 2 1
println!();

// matches!: pattern test as a bool, guards allowed
let toks = [Token::Num(1), Token::Plus, Token::Num(2), Token::Eof];
let ops = toks.iter().filter(|t| matches!(t, Token::Plus | Token::Minus)).count(); // 1
let even = matches!(t, Token::Num(n) if n % 2 == 0);                         // true
println!("{ops} {even}");

// let-else: bind on success, else must diverge; bindings live on after
fn parse_port(s: &str) -> u16 {
    let Ok(port) = s.parse::<u16>() else {
        return 8080;
    };
    port            // parse_port("3000") == 3000, parse_port("nope") == 8080
}

fn first_num(tokens: &[Token]) -> Option<i64> {
    let Some(Token::Num(n)) = tokens.first() else { return None; };
    Some(*n)        // n: &i64, because first() returned Option<&Token>
}
```

▶ Run: `cargo run -p basics-07-structs-enums --example s07_if_let_while_let_matches` (it also asserts the `parse_port` and `first_num` results)

`let-else` (stable since 1.65) flattens the "guard clause" style: extract or bail, then keep going at the outer indentation. The `else` block must have type `!`: `return`, `break`, `continue`, `panic!` and so on. A plain `let` with a refutable pattern, like `let Some(n) = o;`, is E0005 ([snippets/s07_refutable_let.rs](snippets/s07_refutable_let.rs)); rustc suggests `let...else`.

> Chaining conditions as `if let Some(n) = x && n > 40` ("let chains") works in the 2024 edition, which this course uses (`cargo run -p basics-07-structs-enums --example s07_let_chains`). On older editions it's an error ("let chains are only allowed in Rust 2024 or later"); there, use a nested `if`, a guard in `match`, or `matches!` with a guard.

**Quiz:** What does this produce?

```rust
let s = "not a number";
let Ok(n) = s.parse::<i32>() else {
    println!("bad");
};
println!("{n}");
```

- **A.** Prints `bad` then `0` when parsing fails
- **B.** error[E0308]: `else` clause of `let...else` does not diverge
- **C.** error[E0005]: refutable pattern in local binding

<details>
<summary>Answer</summary>

**B.** error[E0308]: `else` clause of `let...else` does not diverge

Right. If the else block could finish normally, `n` would be uninitialised after it. The block must have type `!`; rustc reports expected `!`, found `()`, and suggests `return` or `panic!`.

▶ Must fail with E0308: [snippets/quiz_s07_let_else_must_diverge.rs](snippets/quiz_s07_let_else_must_diverge.rs)

</details>

**Quiz:** With `t = Token::Num(42)`, what is `matches!(t, Token::Num(n) if n > 50) || matches!(t, Token::Num(_))`?

- **A.** `true`
- **B.** `false`
- **C.** Compile error: `n` is not in scope in the second call

<details>
<summary>Answer</summary>

**A.** `true`

Right. The first test fails on the guard (42 is not > 50) and the second matches any `Num`. Each `matches!` is self-contained; bindings never escape it.

▶ Run: `cargo run -p basics-07-structs-enums --example quiz_s07_matches_independent`

</details>

### Pitfalls

- `if let ... else` on an enum you control silently ignores newly added variants. If every variant deserves a decision, use `match`.
- Bindings from `matches!` can't be used outside the macro; if you need the value, use `if let`.
- Temporaries in an `if let` scrutinee (such as a `MutexGuard` from `m.lock().unwrap()`): in the 2024 edition they are dropped before the `else` block runs. In 2021 they lived until the end of the whole `if let ... else`, which caused surprise deadlocks; keep that in mind when reading older code.

<a id="s8"></a>

## Modelling state with enums: make illegal states unrepresentable

A struct of flags and optionals allows combinations that make no sense. With three booleans you have eight states, of which maybe four are valid, and every function must defend against the other four.

```rust
// Before: many representable-but-illegal states
struct Conn {
    connecting: bool,
    connected: bool,           // both true? neither?
    session_id: Option<u64>,   // Some while disconnected?
    error: Option<String>,     // error AND session id?
}
```

▶ Run: `cargo run -p basics-07-structs-enums --example s08_flag_soup` (it builds a nonsense value, and the compiler is fine with it)

Move the data *into* the variant where it is meaningful. A session id now exists only in `Connected`; a reason only in `Failed`. The compiler won't let you read one in the wrong state.

```rust
use std::time::Instant;

#[derive(Debug)]
enum Connection {
    Disconnected,
    Connecting { attempt: u32 },
    Connected { session_id: u64, since: Instant },
    Failed { reason: String },
}

#[derive(Debug)]
enum Event { Dial, Accepted(u64), Timeout, Hangup }

impl Connection {
    // Consumes the old state and returns the new one: no stale state survives.
    fn on(self, ev: Event) -> Connection {
        use Connection::*;
        match (self, ev) {        // match on a tuple: (state, event)
            (Disconnected, Event::Dial) => Connecting { attempt: 1 },
            (Connecting { .. }, Event::Accepted(id)) => Connected { session_id: id, since: Instant::now() },
            (Connecting { attempt }, Event::Timeout) if attempt < 3 => Connecting { attempt: attempt + 1 },
            (Connecting { attempt }, Event::Timeout) => Failed { reason: format!("gave up after {attempt} attempts") },
            (Connected { .. }, Event::Hangup) => Disconnected,
            (state, _) => state,   // every other combination: ignore the event
        }
    }

    fn session_id(&self) -> Option<u64> {
        match self {
            Connection::Connected { session_id, .. } => Some(*session_id),
            _ => None,
        }
    }
}

let mut c = Connection::Disconnected;
for ev in [Event::Dial, Event::Timeout, Event::Accepted(7)] {
    c = c.on(ev);
}
println!("{:?}", c.session_id());   // Some(7)
```

▶ Run: `cargo run -p basics-07-structs-enums --example s08_connection_state_machine`

Note the `Connecting { attempt }` arms: the first has a guard, so the second, unguarded arm is what makes the match exhaustive for `Timeout`. The `self` receiver plus `c = c.on(ev)` means the old state is moved into the transition and cannot be used again by accident.

> Taking this further gives the *typestate* pattern: one struct type per state (`Conn<Disconnected>`, `Conn<Connected>`), with transition methods only on the states where they're legal, so an illegal transition is a compile error rather than an ignored event. The enum version is the right default when the state is only known at runtime.

**Quiz:** What does this print?

```rust
let mut d = Connection::Disconnected.on(Event::Dial);
for _ in 0..3 { d = d.on(Event::Timeout); }
println!("{d:?}");
```

- **A.** `Connecting { attempt: 4 }`
- **B.** `Failed { reason: "gave up after 3 attempts" }`
- **C.** `Failed { reason: "gave up after 4 attempts" }`

<details>
<summary>Answer</summary>

**B.** `Failed { reason: "gave up after 3 attempts" }`

Right. Dial gives attempt 1; two timeouts pass the guard (1 to 2, 2 to 3); the third timeout sees `attempt == 3`, fails the guard, and falls to the next arm, which builds `Failed` with attempt 3.

▶ Run: `cargo run -p basics-07-structs-enums --example quiz_s08_three_timeouts`

</details>

**Quiz:** You add a new variant `Event::Reset`. What does the compiler tell you about `Connection::on`?

- **A.** E0004: `(_, Event::Reset)` not covered
- **B.** Nothing: the `(state, _)` catch-all absorbs it

<details>
<summary>Answer</summary>

**B.** Nothing: the `(state, _)` catch-all absorbs it

Right, and that's the trade-off of a catch-all arm. It keeps the transition table short but turns "forgot to handle the new event" into silent ignoring. For critical state machines, spell out the ignored combinations instead, so new variants force a decision.

▶ Run: `cargo run -p basics-07-structs-enums --example quiz_s08_new_event_absorbed` (the version with `Event::Reset` added: it compiles and ignores the event)

</details>

### Pitfalls

- Transitions that take `&mut self` can't move data out of the old variant without a placeholder. Either take `self` by value as above, or use `std::mem::replace(self, Connection::Disconnected)` / `std::mem::take` to swap the old state out first.
- Don't duplicate fields shared by every state in each variant; put them in a wrapping struct (`struct Client { addr: SocketAddr, state: Connection }`).
- Returning `Result<Self, Self>` from a transition hands the unchanged state back on rejection, so nothing is lost.

<a id="ex"></a>

## Exercises

Do these in order; each builds on more of the page. Each exercise has its types and `todo!()` stubs in [`src/exercises.rs`](src/exercises.rs) (the type definitions are given, with the derives the tests need, so you write the methods). Check your work with:

```sh
cargo test -p basics-07-structs-enums
```

The reference solutions are in [`src/solutions.rs`](src/solutions.rs); `cargo test -p basics-07-structs-enums --features solutions` runs the same tests against them.

### 1. Temperature newtypes [Warm-up]

Define `Celsius(f64)` and `Fahrenheit(f64)` with suitable derives, plus `Celsius::to_fahrenheit` and `Fahrenheit::to_celsius`. `Celsius(100.0).to_fahrenheit()` should print `Fahrenheit(212.0)` with `{:?}`.

<details>
<summary>Hint</summary>

Derive `Debug, Clone, Copy, PartialEq, PartialOrd`. With Copy, a `self` receiver is the natural choice. F = C × 9/5 + 32.

</details>

<details>
<summary>Show solution</summary>

```rust
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Celsius(f64);
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Fahrenheit(f64);

impl Celsius {
    fn to_fahrenheit(self) -> Fahrenheit { Fahrenheit(self.0 * 9.0 / 5.0 + 32.0) }
}
impl Fahrenheit {
    fn to_celsius(self) -> Celsius { Celsius((self.0 - 32.0) * 5.0 / 9.0) }
}
// Celsius(100.0).to_fahrenheit() -> Fahrenheit(212.0)
// Fahrenheit(32.0).to_celsius()  -> Celsius(0.0)
// Celsius(1.0) == Fahrenheit(1.0) would be E0308: the newtypes keep units apart.
```

Tested in [src/solutions.rs](src/solutions.rs).

▶ Must fail with E0308: [snippets/s09_ex1_units_dont_mix.rs](snippets/s09_ex1_units_dont_mix.rs)

</details>

### 2. Traffic light cycle [Core]

Write `enum Light { Red, Green, Yellow }` with `fn next(self) -> Self` (Red → Green → Yellow → Red) and `fn seconds(&self) -> u32` (30, 25, 5). No wildcard arms.

<details>
<summary>Hint</summary>

Derive `Clone, Copy` so `l = l.next()` is cheap. Use `Self::Red` or `Light::Red` in the arms; listing all three keeps E0004 on your side if you add `FlashingAmber` later.

</details>

<details>
<summary>Show solution</summary>

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Light { Red, Green, Yellow }

impl Light {
    fn next(self) -> Self {
        match self {
            Self::Red => Self::Green,
            Self::Green => Self::Yellow,
            Self::Yellow => Self::Red,
        }
    }
    fn seconds(&self) -> u32 {
        match self {
            Self::Red => 30,
            Self::Green => 25,
            Self::Yellow => 5,
        }
    }
}
// Starting at Red, four steps print: Red(30) Green(25) Yellow(5) Red(30)
```

Tested in [src/solutions.rs](src/solutions.rs), including the four-step sequence.

</details>

### 3. Text-adventure command parser [Stretch]

Write `fn parse(line: &str) -> Option<Command>` for `enum Command { Go(Direction), Take(String), Look, Quit }`. Accept `go n|north|s|south|e|east|w|west`, `take <one or more words>`, `look`/`l`, `quit`/`q`. `"take rusty key"` gives `Some(Take("rusty key"))`; `"take"`, `"go up"` and `"dance"` give `None`.

<details>
<summary>Hint</summary>

Collect `split_whitespace()` into a `Vec<&str>` and match on `words.as_slice()`. Slice patterns can hold string literals: `["go", dir]`. For take, `["take", item @ ..]` with a guard that `item` is non-empty.

</details>

<details>
<summary>Show solution</summary>

```rust
#[derive(Debug, PartialEq)]
enum Command { Go(Direction), Take(String), Look, Quit }
#[derive(Debug, PartialEq, Clone, Copy)]
enum Direction { North, South, East, West }

fn parse(line: &str) -> Option<Command> {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        ["go", dir] => {
            let d = match *dir {
                "n" | "north" => Direction::North,
                "s" | "south" => Direction::South,
                "e" | "east" => Direction::East,
                "w" | "west" => Direction::West,
                _ => return None,
            };
            Some(Command::Go(d))
        }
        ["take", item @ ..] if !item.is_empty() => Some(Command::Take(item.join(" "))),
        ["look"] | ["l"] => Some(Command::Look),
        ["quit"] | ["q"] => Some(Command::Quit),
        _ => None,
    }
}
// The scrutinee is &[&str], so `dir` binds as &&str (default binding mode ref);
// `*dir` gets back to &str for the inner match on string literals.
```

Tested in [src/solutions.rs](src/solutions.rs).

</details>

### 4. Order lifecycle without illegal states [Challenge]

Model an order that is a `Cart` (items), `Paid` (items, payment id), `Shipped` (items, tracking number) or `Cancelled`. Implement `pay(self, id: &str)`, `ship(self, tracking: &str)` and `cancel(self)`, each returning `Result<Order, Order>` (rejecting returns the order unchanged), plus `tracking(&self) -> Option<&str>`. Rules: only a non-empty cart can be paid; only a paid order can ship; carts and paid orders can be cancelled, shipped ones can't.

<details>
<summary>Hint</summary>

Each transition is a `match self` with one or two accepting arms and a final `other => Err(other)`. A guard handles "non-empty". Moving `items` out of the old variant is free because `self` is owned.

</details>

<details>
<summary>Show solution</summary>

```rust
#[derive(Debug, Clone, PartialEq)]
enum Order {
    Cart { items: Vec<String> },
    Paid { items: Vec<String>, payment_id: String },
    Shipped { items: Vec<String>, tracking: String },
    Cancelled,
}

impl Order {
    fn pay(self, payment_id: &str) -> Result<Order, Order> {
        match self {
            Order::Cart { items } if !items.is_empty() =>
                Ok(Order::Paid { items, payment_id: payment_id.to_string() }),
            other => Err(other),
        }
    }
    fn ship(self, tracking: &str) -> Result<Order, Order> {
        match self {
            Order::Paid { items, .. } => Ok(Order::Shipped { items, tracking: tracking.to_string() }),
            other => Err(other),
        }
    }
    fn cancel(self) -> Result<Order, Order> {
        match self {
            Order::Cart { .. } | Order::Paid { .. } => Ok(Order::Cancelled),
            other => Err(other),
        }
    }
    fn tracking(&self) -> Option<&str> {
        match self {
            Order::Shipped { tracking, .. } => Some(tracking),  // &String coerces to &str
            _ => None,
        }
    }
}

let o = Order::Cart { items: vec!["book".into()] };
let o = o.pay("pay_1").unwrap().ship("TRK9").unwrap();
println!("{:?}", o.tracking());                           // Some("TRK9")
println!("{}", o.clone().cancel().is_err());               // true
println!("{}", Order::Cart { items: vec![] }.pay("p").is_err()); // true
```

There is no way to construct a shipped order without a tracking number, or a cart with a payment id: those states simply don't exist in the type. The methods are tested in [src/solutions.rs](src/solutions.rs); the three `println!` results above are covered by the tests in [tests/exercises.rs](tests/exercises.rs).

</details>

<a id="recap"></a>

## Cheat sheet

| You write | It means |
|---|---|
| `struct S { a: T }` / `struct S(T);` / `struct S;` | Named, tuple, unit struct (unit is zero-sized) |
| `S { a, b }` | Field init shorthand for `a: a, b: b` |
| `S { a: 1, ..base }` | Remaining fields moved or copied from `base`; non-Copy ones leave it partially moved |
| `&self` / `&mut self` / `self` | Borrow / exclusive borrow / consume (`self: &Self`, ...) |
| `fn new() -> Self` | Associated function, call as `S::new()`; `Self` = the impl's type |
| `#[derive(Debug, Clone, PartialEq, Default)]` | `{:?}`/`{:#?}`, `.clone()`, `==`, `S::default()`; enums need `#[default]` |
| `struct UserId(u64);` | Newtype: zero-cost distinct type, lets you impl foreign traits |
| `enum E { A, B(T), C { x: T } }` | Sum type; variants are constructors and patterns, not types |
| Missing arm | E0004 non-exhaustive patterns; guards don't count |
| `x if cond`, `n @ 1..=9`, `A \| B` | Guard, bind-and-test, alternatives |
| `Point { x, y: py, .. }`, `[head, rest @ ..]` | Struct destructuring with rename and rest; slice patterns |
| `match &v { Some(s) => }` | Default binding mode `ref`: `s: &T`, nothing moves |
| `Some(ref s)` / `Some(ref mut s)` | Borrow while matching an owned place |
| `matches!(v, P if cond)` | Pattern test as `bool` |
| `if let P = v { } else { }`, `while let` | One-pattern match, no exhaustiveness check |
| `let P = v else { return ... };` | Bind or diverge; non-diverging else is E0308 |
| `match (state, event)` + `fn on(self, ..) -> Self` | State machine with data inside variants; illegal states unrepresentable |

Further reading: [The Book, ch. 5 (structs)](https://doc.rust-lang.org/book/ch05-00-structs.html), [ch. 6 (enums)](https://doc.rust-lang.org/book/ch06-00-enums.html), [ch. 19 (patterns)](https://doc.rust-lang.org/book/ch19-00-patterns.html), and the [Reference on patterns and binding modes](https://doc.rust-lang.org/reference/patterns.html).

---

[Back to the Rust Basics overview](../README.md) · [Next: Option, Result and errors](../08-errors/README.md)
