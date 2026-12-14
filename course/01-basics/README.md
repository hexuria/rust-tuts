*Tutorial · 8 lessons*

# Rust Basics

Each lesson is a short idea, a code sample, a "predict what happens" quiz with the answer folded away, and an exercise with a hidden solution. Each one links to a deep dive with more detail, runnable examples and tested exercises.

## How to use this part

Everything here is checked against rustc 1.97 and the 2024 edition. The code on this page lives in the `basics-00-overview` package ([00-overview/](00-overview/)):

- every code block that compiles, exercise solutions included, is an example: `cargo run -p basics-00-overview --example <name>` (the ▶ line under each block gives the name);
- every block that must fail is in [00-overview/snippets/](00-overview/snippets/), with the error code rustc must report in its header;
- `cargo xtask check course/01-basics/00-overview` checks them all.

Each deep dive (`01-variables/` to `08-errors/`) is its own package with examples, compile-fail snippets and graded exercises in `src/exercises.rs` that you check with `cargo test -p <package>`; its README starts with a "How to use this lesson" section. Work through them in order: later lessons assume the earlier ones. You can also paste any snippet into the [Rust Playground](https://play.rust-lang.org/).

**Sections:** [1 · Variables](#l1) · [2 · Types](#l2) · [3 · Functions](#l3) · [4 · Control flow](#l4) · [5 · Ownership](#l5) · [6 · Borrowing](#l6) · [7 · Structs & enums](#l7) · [8 · Errors](#l8)

<a id="l1"></a>

## Variables, mutability and shadowing

[Deep dive: variables →](01-variables/README.md)

Bindings are immutable by default. Add `mut` when a value needs to change. You can also *shadow* a name by declaring it again with `let`, which makes a new binding (and may even change its type).

```rust
let x = 5;
// x = 6;        // error[E0384]: cannot assign twice to immutable variable

let mut y = 5;
y = 6;            // fine

let spaces = "   ";
let spaces = spaces.len(); // shadowing: &str becomes usize
println!("{x} {y} {spaces}"); // 5 6 3
```

▶ Run: `cargo run -p basics-00-overview --example s01_variables`

**Quiz:** Predict the output:

```rust
let x = 5;
let x = x + 1;
{
    let x = x * 2;
    println!("{x}");
}
println!("{x}");
```

- **A.** 12, then 12
- **B.** 12, then 6
- **C.** It doesn't compile: x isn't `mut`

<details>
<summary>Answer</summary>

**B.** 12, then 6

Right. The inner `let x` only lives inside the block. When the block ends, the outer `x` (which is 6) is visible again.

▶ Run: `cargo run -p basics-00-overview --example s01_quiz_shadowing`

</details>

### Exercise

Write a program that starts a counter at 0, adds 1 three times, and prints `3`. Then do it again without `mut`, using shadowing.

<details>
<summary>Show solution</summary>

```rust
let mut count = 0;
count += 1; count += 1; count += 1;
println!("{count}");

let c = 0;
let c = c + 1;
let c = c + 1;
let c = c + 1;
println!("{c}");
```

▶ Run: `cargo run -p basics-00-overview --example s01_exercise_counter`

</details>

<a id="l2"></a>

## Basic types

[Deep dive: types →](02-types/README.md)

Rust is statically typed, but it infers most types. The common scalar types are integers (`i8` to `i128`, `u8` to `u128`, `isize`, `usize`), floats (`f32`, `f64`), `bool` and `char` (a 4-byte Unicode scalar value). Tuples and arrays group values.

```rust
let n = 42;              // i32 (the default integer)
let x = 2.5;             // f64 (the default float)
let big: u64 = 1_000_000;
let crab = '🦀';          // char

let pair: (i32, bool) = (1, true);
let (a, b) = pair;       // destructuring
let first = pair.0;

let arr = [1, 2, 3];       // [i32; 3], fixed length
let zeros = [0; 5];       // [0, 0, 0, 0, 0]
println!("{a} {b} {first} {arr:?} {zeros:?}"); // 1 true 1 [1, 2, 3] [0, 0, 0, 0, 0]
```

▶ Run: `cargo run -p basics-00-overview --example s02_types`

> Integer overflow panics in debug builds and wraps in release builds. When you want a specific behaviour, say so: `checked_add`, `wrapping_add` or `saturating_add`.

**Quiz:** What does this do in a debug build?

```rust
let arr = [10, 20, 30];
let i = std::env::args().count() + 2; // 3 when run with no arguments
println!("{}", arr[i]);
```

- **A.** Prints 0
- **B.** Compile error
- **C.** Panics: index out of bounds

<details>
<summary>Answer</summary>

**C.** Panics: index out of bounds

Right. The index is only known at run time, so the compiler can't reject it, but Rust checks every array access and panics instead of reading past the end.

▶ Run: `cargo run -p basics-00-overview --example s02_quiz_index_out_of_bounds` (panics: `index out of bounds: the len is 3 but the index is 3`)

</details>

### Exercise

Make a tuple holding your name (a `&str`), your age (`u8`) and whether you like Rust (`bool`). Destructure it and print each part.

<details>
<summary>Show solution</summary>

```rust
let me: (&str, u8, bool) = ("Ferris", 8, true);
let (name, age, likes) = me;
println!("{name} is {age}, likes Rust: {likes}");
```

▶ Run: `cargo run -p basics-00-overview --example s02_exercise_tuple`

</details>

<a id="l3"></a>

## Functions and expressions

[Deep dive: functions →](03-functions/README.md)

Parameters always need type annotations. Almost everything is an expression, including blocks. The last expression in a block, with **no semicolon**, is its value. Adding a semicolon turns it into a statement whose value is `()`.

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b              // returned
}

fn main() {
    let sum = add(2, 3);
    let y = {
        let t = 3;
        t * t          // the block's value: 9
    };
    println!("{sum} {y}"); // 5 9
}
```

▶ Run: `cargo run -p basics-00-overview --example s03_functions`

**Quiz:** What happens?

```rust
fn five() -> i32 {
    5;
}
```

- **A.** Returns 5
- **B.** Compile error: mismatched types
- **C.** Returns 0

<details>
<summary>Answer</summary>

**B.** Compile error: mismatched types

Right. `5;` is a statement, so the body evaluates to `()`, not `i32`. The compiler even suggests removing the semicolon.

▶ Must fail with E0308: [00-overview/snippets/s03_quiz_trailing_semicolon.rs](00-overview/snippets/s03_quiz_trailing_semicolon.rs)

</details>

### Exercise

Write `fn is_even(n: u32) -> bool` without the `return` keyword.

<details>
<summary>Show solution</summary>

```rust
fn is_even(n: u32) -> bool {
    n % 2 == 0
}
```

▶ Run: `cargo run -p basics-00-overview --example s03_exercise_is_even` (with a `main` that calls it)

</details>

<a id="l4"></a>

## Control flow

[Deep dive: control flow →](04-control-flow/README.md)

`if` is an expression, so it can produce a value (both branches must have the same type). Rust has three loops: `loop` (forever, can `break` with a value), `while`, and `for` over anything iterable.

```rust
let n = 7;
let kind = if n % 2 == 0 { "even" } else { "odd" };

let mut c = 0;
let result = loop {
    c += 1;
    if c == 10 { break c * 2; }
};                      // result == 20

for i in 1..4 { print!("{i} "); }   // 1 2 3   (end excluded)
for i in 1..=4 { print!("{i} "); }  // 1 2 3 4 (end included)
for x in [10, 20] { print!("{x} "); }
println!("| {kind} {result}");      // ends the line above: 1 2 3 1 2 3 4 10 20 | odd 20
```

▶ Run: `cargo run -p basics-00-overview --example s04_control_flow`

**Quiz:** Predict the output:

```rust
for i in (1..4).rev() { print!("{i}"); }
```

- **A.** 4321
- **B.** 321
- **C.** 123

<details>
<summary>Answer</summary>

**B.** 321

Right. `1..4` is 1, 2, 3 (the end is excluded), and `.rev()` walks it backwards.

▶ Run: `cargo run -p basics-00-overview --example s04_quiz_rev_range`

</details>

### Exercise

Print FizzBuzz for 1 to 15: "Fizz" for multiples of 3, "Buzz" for 5, "FizzBuzz" for both.

<details>
<summary>Show solution</summary>

```rust
for i in 1..=15 {
    let out = if i % 15 == 0 { "FizzBuzz".to_string() }
        else if i % 3 == 0 { "Fizz".to_string() }
        else if i % 5 == 0 { "Buzz".to_string() }
        else { i.to_string() };
    println!("{out}");
}
```

▶ Run: `cargo run -p basics-00-overview --example s04_exercise_fizzbuzz`

</details>

<a id="l5"></a>

## Ownership

[Deep dive: ownership →](05-ownership/README.md)

Every value has exactly one owner. When the owner goes out of scope, the value is dropped. Assigning or passing a heap-owning value like `String` **moves** it, and the old name can't be used any more. Simple stack types like integers implement `Copy`, so they're copied instead.

```rust
let a = 5;
let b = a;              // i32 is Copy: both usable

let s1 = String::from("hi");
let s2 = s1;            // moved: s1 is no longer valid
let s3 = s2.clone();    // explicit deep copy: both valid

fn take(s: String) { println!("{s}"); } // s dropped here
take(s3);
// println!("{s3}");  // error[E0382]: borrow of moved value
```

▶ Run: `cargo run -p basics-00-overview --example s05_ownership`

**Quiz:** Does this compile?

```rust
let s1 = String::from("hello");
let s2 = s1;
println!("{s1}, {s2}");
```

- **A.** Yes, prints "hello, hello"
- **B.** No: s1 was moved into s2

<details>
<summary>Answer</summary>

**B.** No: s1 was moved into s2

Right. `String` isn't `Copy`, so `let s2 = s1` moves ownership, and using `s1` afterwards is error E0382. Fix it with `s1.clone()` or by borrowing.

▶ Must fail with E0382: [00-overview/snippets/s05_quiz_use_after_move.rs](00-overview/snippets/s05_quiz_use_after_move.rs)

</details>

### Exercise

Write `fn shout(s: String) -> String` that returns the string in upper case, then call it so you can still print the result afterwards.

<details>
<summary>Show solution</summary>

```rust
fn shout(s: String) -> String {
    s.to_uppercase()
}

let msg = String::from("hi");
let loud = shout(msg);   // ownership goes in, a new String comes out
println!("{loud}");
```

▶ Run: `cargo run -p basics-00-overview --example s05_exercise_shout`

</details>

<a id="l6"></a>

## Borrowing and references

[Deep dive: borrowing →](06-borrowing/README.md)

Instead of moving a value, you can lend it out. `&T` is a shared (read-only) reference and `&mut T` is an exclusive (mutable) one. The rule: at any moment you can have **either** any number of shared references **or** exactly one mutable reference, and references must never outlive the value.

```rust
fn len(s: &str) -> usize { s.len() }   // prefer &str over &String
fn exclaim(s: &mut String) { s.push('!'); }

let mut s = String::from("hi");
let n = len(&s);        // borrow, s still owned here
exclaim(&mut s);         // mutable borrow
println!("{s} {n}");     // hi! 2
```

▶ Run: `cargo run -p basics-00-overview --example s06_borrowing`

**Quiz:** Does this compile?

```rust
let mut s = String::from("hi");
let r1 = &mut s;
let r2 = &mut s;
println!("{r1} {r2}");
```

- **A.** No: two mutable borrows are alive at once
- **B.** Yes, because s is `mut`

<details>
<summary>Answer</summary>

**A.** No: two mutable borrows are alive at once

Right. Both `r1` and `r2` are used in the `println!`, so they overlap, which is error E0499. If you stopped using `r1` before creating `r2`, it would compile, because a borrow ends at its last use.

▶ Must fail with E0499: [00-overview/snippets/s06_quiz_two_mut_borrows.rs](00-overview/snippets/s06_quiz_two_mut_borrows.rs)

</details>

### Exercise

Write `fn first_word(s: &str) -> &str` that returns the text before the first space (or the whole string).

<details>
<summary>Show solution</summary>

```rust
fn first_word(s: &str) -> &str {
    s.split(' ').next().unwrap_or("")
}
// The returned &str borrows from s, so it can't outlive it.
```

▶ Run: `cargo run -p basics-00-overview --example s06_exercise_first_word` (with a `main` that calls it)

</details>

<a id="l7"></a>

## Structs, enums and match

[Deep dive: structs and enums →](07-structs-enums/README.md)

Structs group named fields, and `impl` blocks add methods. Enums list variants, each of which can carry data. `match` checks every case, and the compiler makes sure you didn't forget one.

```rust
struct Rect { w: u32, h: u32 }

impl Rect {
    fn area(&self) -> u32 { self.w * self.h }
    fn square(size: u32) -> Self { Self { w: size, h: size } }
}

enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },
    Dot,
}

fn area(s: &Shape) -> f64 {
    match s {
        Shape::Circle(r) => std::f64::consts::PI * r * r,
        Shape::Rect { w, h } => w * h,
        Shape::Dot => 0.0,
    }
}
```

▶ Run: `cargo run -p basics-00-overview --example s07_structs_enums` (the example adds a `main` that uses these items)

**Quiz:** What happens if you delete the `Shape::Dot => 0.0,` arm?

- **A.** It compiles, and Dot returns 0.0 by default
- **B.** It compiles, then panics when given a Dot
- **C.** Compile error: non-exhaustive patterns

<details>
<summary>Answer</summary>

**C.** Compile error: non-exhaustive patterns

Right. `match` must cover every variant, so the compiler reports ``error[E0004]: non-exhaustive patterns: `&Shape::Dot` not covered``. Use `_ =>` when you really want a catch-all.

▶ Must fail with E0004: [00-overview/snippets/s07_quiz_missing_arm.rs](00-overview/snippets/s07_quiz_missing_arm.rs)

</details>

### Exercise

Add a method `fn can_hold(&self, other: &Rect) -> bool` to `Rect` that's true when `other` fits inside.

<details>
<summary>Show solution</summary>

```rust
impl Rect {
    fn can_hold(&self, other: &Rect) -> bool {
        self.w >= other.w && self.h >= other.h
    }
}
```

▶ Run: `cargo run -p basics-00-overview --example s07_exercise_can_hold` (with the `Rect` struct and a `main`)

</details>

<a id="l8"></a>

## Option, Result and the ? operator

[Deep dive: error handling →](08-errors/README.md)

Rust has no null and no exceptions. A value that might be missing is an `Option<T>` (`Some(v)` or `None`). An operation that might fail returns `Result<T, E>` (`Ok(v)` or `Err(e)`). The `?` operator returns early with the error, so the happy path reads straight down.

```rust
use std::num::ParseIntError;

fn double(s: &str) -> Result<i32, ParseIntError> {
    let n: i32 = s.trim().parse()?;   // on Err, return it now
    Ok(n * 2)
}

fn main() {
    match double("21") {
        Ok(v) => println!("got {v}"),      // got 42
        Err(e) => println!("error: {e}"),
    }

    let nums = [3, 8, 1];
    if let Some(max) = nums.iter().max() {
        println!("max is {max}");
    }
}
```

▶ Run: `cargo run -p basics-00-overview --example s08_option_result`

**Quiz:** What does `double("abc")` return?

- **A.** It panics
- **B.** `Err(ParseIntError { kind: InvalidDigit })`
- **C.** `Ok(0)`

<details>
<summary>Answer</summary>

**B.** `Err(ParseIntError { kind: InvalidDigit })`

Right. `parse` fails, and `?` hands that `Err` straight back to the caller. Nothing panics unless you call `.unwrap()` on it.

▶ Run: `cargo run -p basics-00-overview --example s08_quiz_double_abc`

</details>

### Exercise

Write `fn sum_two(a: &str, b: &str) -> Result<i32, ParseIntError>` that parses both and adds them, using `?`.

<details>
<summary>Show solution</summary>

```rust
fn sum_two(a: &str, b: &str) -> Result<i32, ParseIntError> {
    Ok(a.parse::<i32>()? + b.parse::<i32>()?)
}
```

▶ Run: `cargo run -p basics-00-overview --example s08_exercise_sum_two` (with a `main` that calls it)

</details>

---

## Where to go next

The [Advanced Rust tutorial](../02-advanced/README.md) picks up from here: lifetimes in depth, traits and generics, trait objects, closures and iterators, smart pointers, concurrency, async, macros, and unsafe code with FFI, each with its own deep dive. After that, [Rust Design Patterns](../03-patterns/README.md) covers newtype, builder, typestate, RAII guards, strategy, state, command, observer, visitor, and extension and sealed traits.

- Collections: `Vec<T>`, `HashMap<K, V>` and iterators (`map`, `filter`, `collect`).
- Traits and generics: shared behaviour and `impl Trait`.
- Lifetimes: naming how long references live.
- Modules, crates and Cargo workspaces.

Run every example in this repo with `cargo run -p <package> --example <name>`, in the [Rust Playground](https://play.rust-lang.org/), or in a fresh project of your own with `cargo new hello && cd hello && cargo run`.
