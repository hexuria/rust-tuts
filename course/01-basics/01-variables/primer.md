# Primer: Variables, mutability, shadowing and constants

*This primer gives you the picture behind `let`, `mut`, shadowing, `const` and `static`, plus the handful of library pieces the exercises lean on. The lesson itself follows.*

## The big picture

Every program needs names for values. Most languages give you one tool for that (a variable) and let you change it whenever you like. Rust splits the job into several tools, each with a narrower promise:

- `let` names a value and promises it will not change through that name.
- `let mut` names a value and says up front that it will change.
- A second `let` with the same name (shadowing) makes a brand-new name that hides the old one.
- `const` names a compile-time value that is copied into every place it is used.
- `static` names one fixed location in memory that lives for the whole program.

The point of the split is that the compiler can check each promise. When you read `let total = ...`, you know nothing later in the function reassigns `total`, and the compiler guarantees it. This is the first place you meet a theme that runs through all of Rust: say what you mean in the code, and the compiler holds you to it.

## Mental model

Picture a binding as a **label stuck on a slot**. The slot holds a value; the label is the name you use to reach it. `mut` is not a property of the value in the slot. It is a permission written on the label.

```text
let x = 5;            x  -->  [ 5 ]      slot A, label says "read only"
let x = x + 1;        x  -->  [ 6 ]      slot B, a new label; slot A still exists, unnamed
let mut y = 1;        y  ==>  [ 1 ]      slot C, label says "read and write"
y = 2;                y  ==>  [ 2 ]      same slot C, new contents
```

Three consequences fall out of this picture:

1. **Shadowing never writes.** It makes a new slot and moves the label. A reference to the old slot (Section 3's quiz in the lesson) keeps seeing the old value.
2. **`mut` travels with the label, not the value.** Moving a value from a read-only label to a `mut` label makes it writable there, and `let v = v;` turns a writable label back into a read-only one.
3. **Labels have a lifetime: their block.** When the block ends, the labels disappear and the values they own are dropped.

The slots are conceptual. The optimizer is free to reuse registers and stack space, but your program behaves as if each `let` had its own slot.

`const` and `static` fit the picture differently. A `const` has no slot at all: think of it as a named literal that is pasted into every use. A `static` is exactly one slot, at a fixed address, shared by the whole program.

## Why Rust does it this way

**Immutable by default** reverses the usual default. In C, C++, Java and JavaScript you opt in to immutability (`const`, `final`). Rust makes you opt in to mutation instead, because most bindings are only ever read, and because the borrow checker's rule "many readers or one writer" is much easier to satisfy when writers are rare and marked.

**Immutability goes deep.** JavaScript's `const arr = []` stops you reassigning `arr`, but `arr.push(1)` still works. Java's `final` is the same. In Rust, a non-`mut` binding also refuses `&mut` borrows, so `v.push(1)` on an immutable `Vec` is rejected (E0596). The one escape hatch is *interior mutability* (atomics, `Cell`, `RefCell`, `Mutex`), which the exercise's global counter uses on purpose.

**No implicit zero values.** Go gives every variable a zero value, and C leaves an uninitialized local with indeterminate contents (reading it is undefined behaviour in many cases). Rust does neither. A binding declared without a value must be assigned on every path before it is read, and the compiler checks that (E0381).

**Shadowing instead of renaming.** Python lets one name point at an `str` and later an `int`, checked only at run time. Rust allows the same convenience, but each `let` is a new, statically typed binding, so a `&str` named `input` can become a `u16` named `input` with full type checking.

**`const` and `static` exist** because `let` is only allowed inside functions. Items at module level need a fixed type and a value the compiler can compute, which is why both require a type annotation.

## Before the exercises

The exercises in `src/exercises.rs` use several things the lesson only touches in passing. Here they are, one by one.

**`str::trim` and `str::parse`.** `trim` returns a `&str` that points into the original string with whitespace cut from both ends; it allocates nothing. `parse::<u16>()` returns a `Result<u16, ParseIntError>`: `Ok(n)` on success, `Err(e)` otherwise. It rejects overflow (`"70000"`), a minus sign for an unsigned type, the empty string and inner spaces, but it does accept a leading `+`.

```rust
let raw = " 3000 ";
let raw = raw.trim();                       // a view into the same bytes, no copy
println!("[{raw}]");                        // [3000]
println!("{:?}", raw.parse::<u16>());       // Ok(3000)
println!("{:?}", "70000".parse::<u16>());   // Err(ParseIntError { kind: PosOverflow })
println!("{:?}", "+42".parse::<u16>());     // Ok(42)
```

▶ Run: `cargo run -p basics-01-variables --example p01_trim_and_parse`

`let Ok(port) = ... else { ... }` works because `Ok(port)` is a pattern over `Result`, exactly like `Some(x)` over `Option` in the lesson's Section 6.

**Comparing floats.** The tests do not check `celsius_to_fahrenheit_mut(21.5) == 70.7`. They use a helper `close(a, b)` that accepts a tiny difference. Binary floating point cannot represent most decimal fractions exactly, so two computations that "should" agree can differ in the last bit.

```rust
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn main() {
    let sum = 0.1 + 0.2;
    println!("{sum}");                 // 0.30000000000000004
    println!("{}", sum == 0.3);        // false
    println!("{}", close(sum, 0.3));   // true
}
```

▶ Run: `cargo run -p basics-01-variables --example p02_float_tolerance`

**Slices and `for &x in xs`.** `min_max` takes `xs: &[i32]`, a *slice*: a borrowed view of some number of `i32`s in a row (an array, part of a `Vec`, and so on). `xs[0]` reads the first element and panics if the slice is empty, which is why the doc comment says you may assume it is not. Looping over a slice yields references (`&i32`), not values, and Rust does not compare a `&i32` with an `i32`:

```rust
fn main() {
    let xs = [4, -2, 9, 0];
    let mut lo = xs[0];
    for x in &xs {
        if x < lo {            // error[E0308]: mismatched types (x is &i32, lo is i32)
            lo = *x;
        }
    }
    println!("{lo}");
}
```

▶ Must fail with E0308: [snippets/p03_compare_ref_with_value.rs](snippets/p03_compare_ref_with_value.rs)

You can write `*x` (dereference) at each use, or destructure the reference in the loop pattern. `for &x in xs` matches each `&i32` against the pattern `&x`, so `x` is a plain `i32` copied out. That only works because `i32` is `Copy`; ownership comes in lesson 5.

```rust
fn smallest(xs: &[i32]) -> i32 {
    let mut lo = xs[0];        // indexing panics if xs is empty
    for &x in xs {             // each item is a &i32; the &x pattern copies the i32 out
        if x < lo {
            lo = x;
        }
    }
    lo
}

fn main() {
    println!("{}", smallest(&[4, -2, 9, 0]));   // -2
}
```

▶ Run: `cargo run -p basics-01-variables --example p04_ref_pattern_in_for`

**Tuples and `format!`.** `min_max` returns `(i32, i32)`, and `range_label` builds a `String` with `format!("{lo}..={hi}")`. `format!` works like `println!` but returns the text instead of printing it; `{lo}` captures the variable `lo` by name.

**`&'static str` fields.** `Reading` stores `&'static str`. A string literal such as `"t1"` is baked into the program binary, so a reference to it is valid for the whole run; `'static` is the name of that lifetime. Lifetimes get a full lesson later; for now read `&'static str` as "a string literal".

**Atomics.** `AtomicU32` is a `u32` that can be changed through a shared reference, safely, from any thread. That is why `static REQUESTS: AtomicU32` needs neither `mut` nor `unsafe`. Two methods matter here. `fetch_add(n, ordering)` adds `n` and returns the value from *before* the add. `load(ordering)` reads the current value. `Ordering::Relaxed` means "make this one operation atomic, but promise nothing about ordering relative to other memory"; that is enough for a counter that nothing else depends on. `u32::is_multiple_of` is a readable spelling of `n % 3 == 0`.

```rust
use std::sync::atomic::{AtomicU32, Ordering};

static HITS: AtomicU32 = AtomicU32::new(0);

fn main() {
    let before = HITS.fetch_add(1, Ordering::Relaxed);   // returns the OLD value
    let after = HITS.load(Ordering::Relaxed);
    println!("{before} {after}");                        // 0 1
    println!("{}", 6u32.is_multiple_of(3));              // true
}
```

▶ Run: `cargo run -p basics-01-variables --example p05_fetch_add`

**`loop` with `break value`.** `send_with_retries` uses `let ok = loop { ... break true; ... }`. A `loop` is an expression, and `break v` ends it with the value `v`. Lesson 4 covers loops in depth.

**How the tests run.** `cargo test` builds `tests/exercises.rs` as a separate crate that imports yours as `basics_01_variables` (Cargo turns the hyphens in a package name into underscores). The tests run in parallel threads by default. A global counter is shared by all of them, so every check that touches it sits in one test; otherwise two tests could bump the counter at the same time and see each other's calls.

**`todo!()` and the solutions switch.** `todo!()` panics with "not yet implemented", so the stubs compile but every test fails until you replace them. `#![allow(unused_variables)]` at the top silences warnings about parameters the stubs ignore. In `src/lib.rs`, `#[cfg(feature = "solutions")]` with `#[path = "solutions.rs"]` loads the reference file under the same module name `exercises` when you pass `--features solutions`, so one test file checks both.

## Words to know

- **binding**: a name attached to a value by a pattern, usually in `let`.
- **shadowing**: declaring a new binding with the same name as one in scope, which hides the old one.
- **place**: a memory location an expression refers to, such as a local variable or a field; assignment writes to a place.
- **irrefutable pattern**: a pattern that matches every value of its type, as `let` requires.
- **definite initialization**: the compiler's check that every path assigns a binding before it is read.
- **const item**: a named compile-time value, inlined at each use.
- **static item**: a single value at a fixed address for the whole program.
- **interior mutability**: mutation through a shared reference, made safe by a type such as an atomic or `Mutex`.
- **slice**: a borrowed view of a run of elements, written `&[T]`.

## Common misconceptions

- **"`let` is like JavaScript's `const`."** Not quite: Rust's immutability also forbids mutating the value through the binding, not just reassigning it.
- **"Shadowing is mutation with extra steps."** It creates a new binding. The old value still exists until its scope ends, and anything borrowing it sees the old value.
- **"A `mut` binding can change type."** Never. Only shadowing can give a name a new type.
- **"Uninitialized variables get a default."** Rust has no default for locals; reading one that might be unassigned is a compile error.
- **"`static` is just a `const` that lives longer."** A `const` is copied into every use and has no single address; a `static` is one location. Mutating "a `const`" mutates a temporary copy.
- **"`let _ = x;` and `let _x = x;` are the same."** `_x` is a real binding that takes ownership; `_` binds nothing, so it does not even move `x`.
- **"`Ordering::Relaxed` is unsafe or sloppy."** For an independent counter it is the right choice. Stronger orderings matter when one thread's write must be visible together with other data.

## Where to go next

- [The Book, 3.1: Variables and Mutability](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html)
- [The Reference: Statements (let statements)](https://doc.rust-lang.org/reference/statements.html)
- [The Reference: Static items](https://doc.rust-lang.org/reference/items/static-items.html)
- [std::sync::atomic](https://doc.rust-lang.org/std/sync/atomic/index.html)
- [str::parse](https://doc.rust-lang.org/std/primitive.str.html#method.parse)
