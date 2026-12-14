*Advanced Rust · Deep dive 5 of 12*

# Smart pointers and interior mutability

What `Box`, `Rc`, `Weak`, `Cell`, `RefCell`, the lazy cells and `Cow` actually do at runtime: their layout, when they drop, how they count, and exactly how they fail. Every code block below is checked with rustc 1.97 on the 2024 edition by this repository's checker; you can also paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This directory is the Cargo package `advanced-05-smart-pointers`.

- Every runnable block is a program in [`examples/`](examples/). The line under the block gives the command, for example `cargo run -p advanced-05-smart-pointers --example s01_move_out_of_box`. Blocks that are fragments in the text (no `fn main`) are completed in the example file with the definitions they rely on.
- Every block that is meant to fail is in [`snippets/`](snippets/), with the expected error on its first lines. Try `rustc --edition 2024 snippets/<name>.rs` to see the full message. Some claims in the prose that have no code block of their own also link to a snippet or example that proves them.
- Examples that are meant to panic say so in their first lines; `cargo run` then exits with status 101.
- Quiz answers link to the program that proves them, inside the Answer block.
- The exercises in section 9 live in [`src/exercises.rs`](src/exercises.rs): `cargo test -p advanced-05-smart-pointers` runs the tests in [`tests/exercises.rs`](tests/exercises.rs) against your code, and `cargo test -p advanced-05-smart-pointers --features solutions` runs them against [`src/solutions.rs`](src/solutions.rs).
- `cargo xtask check course/02-advanced/05-smart-pointers` checks everything at once.

**Sections:** [1 · Box](#s1) · [2 · Deref](#s2) · [3 · Drop](#s3) · [4 · Rc and Weak](#s4) · [5 · Cell](#s5) · [6 · RefCell](#s6) · [7 · Lazy cells](#s7) · [8 · Cow and choosing](#s8) · [Exercises](#s9) · [Cheat sheet](#s10)

<a id="s1"></a>

## Box: an owning pointer with one special power

A `Box<T>` is a pointer to a heap allocation that it owns. Creating one allocates, dropping one runs `T`'s destructor and frees the memory. For a sized `T` it is a single machine word, with no header and no reference count.

What makes `Box` unusual is that the compiler knows about it. For every other smart pointer, `*p` goes through `Deref::deref` (or `deref_mut`) and gives you a place behind a reference: you can borrow it or assign to it, but never move out of it. For `Box`, `*b` is a real place that owns its contents, so you can move out of it, even field by field.

```rust
// Box allows moving out with *b; afterwards b is (fully) moved.
fn main() {
    let b = Box::new(String::from("heap"));
    let s: String = *b; // moves the String out; the allocation is freed when b goes out of scope
    println!("{s}");
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s01_move_out_of_box`

After `let s = *b;` the `String` belongs to `s` and `b` counts as moved. The now empty heap block is freed when `b` goes out of scope, not at the move (a logging global allocator confirms the timing: `cargo run -p advanced-05-smart-pointers --example s01_box_freed_at_scope_end`). Using `b` again is the usual error:

```text
error[E0382]: borrow of moved value: `b`
```

▶ Must fail with E0382: [snippets/s01_use_box_after_move.rs](snippets/s01_use_box_after_move.rs)

```rust
fn main() {
    let pair = Box::new((String::from("left"), String::from("right")));
    let l = pair.0; // partial move out of the Box, like out of a local tuple
    let r = pair.1;
    println!("{l} {r}");
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s01_partial_move_out_of_box`

**Quiz:** Swap the `Box` for an `Rc`. What happens?

```rust
let r = Rc::new(String::from("shared"));
let s: String = *r;
println!("{s}");
```

- **A.** It compiles and moves the `String` out, just like with `Box`.
- **B.** It compiles, but silently clones the `String`.
- **C.** It fails with `` error[E0507]: cannot move out of an `Rc` ``.

<details>
<summary>Answer</summary>

**C.** It fails with `` error[E0507]: cannot move out of an `Rc` ``.

Right. `*r` goes through `Deref::deref`, which returns `&String`, and you cannot move out of a shared reference. Other owners may still point at the value. Only `Box` gets built-in move semantics for `*`. Use `Rc::try_unwrap` or `Rc::into_inner` to take the value out when you hold the last strong reference.

▶ Must fail with E0507: [snippets/quiz_s01_move_out_of_rc.rs](snippets/quiz_s01_move_out_of_rc.rs)

</details>

### Recursive types need indirection

A type that contains itself by value would have infinite size, and rustc refuses it:

```rust
enum List {
    Cons(i32, List),
    Nil,
}
fn main() {}
```

▶ Must fail with E0072: [snippets/s01_recursive_type_infinite_size.rs](snippets/s01_recursive_type_infinite_size.rs)

```text
error[E0072]: recursive type `List` has infinite size
 --> snippets/s01_recursive_type_infinite_size.rs:4:1
  |
4 | enum List {
  | ^^^^^^^^^
5 |     Cons(i32, List),
  |               ---- recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
5 |     Cons(i32, Box<List>),
  |               ++++    +
```

A `Box<List>` has a known size (one pointer), so the cycle is broken:

```rust
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}
use List::{Cons, Nil};

fn sum(list: &List) -> i32 {
    match list {
        Cons(v, rest) => v + sum(rest),
        Nil => 0,
    }
}

fn main() {
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("{}", sum(&list));
    println!("{}", std::mem::size_of::<List>());
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s01_box_list`

```text
6
16
```

Why 16 bytes? `Cons` holds an `i32` (4 bytes), 4 bytes of padding and an 8 byte pointer. `Nil` costs nothing extra: a `Box` is never null, so the compiler encodes `Nil` as the null pointer value in that slot. This is the niche optimization, and it is why `Option<Box<T>>` is free.

### Fat boxes: dyn Trait, slices and str

When `T` is unsized, the box carries extra metadata next to the pointer. `Box<dyn Trait>` stores a vtable pointer (see the [trait objects deep dive](../03-trait-objects/README.md)), and `Box<[T]>` and `Box<str>` store a length.

```rust
trait Shape {
    fn area(&self) -> f64;
}

struct Square(f64);
struct Circle(f64);

impl Shape for Square {
    fn area(&self) -> f64 { self.0 * self.0 }
}
impl Shape for Circle {
    fn area(&self) -> f64 { std::f64::consts::PI * self.0 * self.0 }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(2.0)), Box::new(Circle(1.0))];
    let total: f64 = shapes.iter().map(|s| s.area()).sum();
    println!("{total:.2}");
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s01_box_dyn_shapes`

`Box<[T]>` is what a `Vec<T>` becomes once it stops growing: pointer and length, no capacity. `into_boxed_slice` shrinks the allocation to fit, which you can observe on the way back:

```rust
fn main() {
    let mut v: Vec<i32> = Vec::with_capacity(10);
    v.extend([1, 2, 3]);
    println!("vec: len {} cap {}", v.len(), v.capacity());

    let b: Box<[i32]> = v.into_boxed_slice(); // shrinks to fit: no spare capacity
    println!("boxed: len {}", b.len());

    let back: Vec<i32> = b.into_vec();
    println!("back: len {} cap {}", back.len(), back.capacity());

    let name: Box<str> = String::from("ferris").into_boxed_str();
    println!("{name}");
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s01_boxed_slice_and_str`

```text
vec: len 3 cap 10
boxed: len 3
back: len 3 cap 3
ferris
```

Sizes on a 64-bit target:

```rust
use std::fmt::Debug;
use std::mem::size_of;

fn main() {
    println!("{}", size_of::<Box<i32>>());              // thin pointer
    println!("{}", size_of::<Option<Box<i32>>>());      // None uses the null niche
    println!("{}", size_of::<Box<[i32]>>());            // pointer + length
    println!("{}", size_of::<Box<str>>());              // pointer + length
    println!("{}", size_of::<Box<dyn Debug>>());        // pointer + vtable
    println!("{}", size_of::<Option<Box<dyn Debug>>>());
    println!("{}", size_of::<Vec<i32>>());              // pointer + capacity + length
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s01_box_sizes`

```text
8
8
16
16
16
16
24
```

**Quiz:** On a 64-bit target, what does `size_of::<Option<Box<i32>>>()` return?

- **A.** 16, a pointer plus a tag, rounded up for alignment.
- **B.** 8, the same as `Box<i32>`.
- **C.** 9, a pointer plus a one byte tag.

<details>
<summary>Answer</summary>

**B.** 8, the same as `Box<i32>`.

Right. `Box` is guaranteed non-null, so `None` is stored as the null pointer and no tag is needed. The same holds for `Option<&T>`, `Option<Rc<T>>` and `Option<NonNull<T>>`.

</details>

### Pitfalls

- `Box::new([0u8; 16 * 1024 * 1024])` builds the array on the stack first and then moves it. In an unoptimized build (rustc 1.97, x86_64 Linux, 8 MiB main thread stack) that overflows the stack; with `-O` it runs. Build large buffers on the heap directly: `vec![0u8; n].into_boxed_slice()`.
- `Box<Vec<T>>` is a pointer to a pointer. A `Vec` already owns heap memory, so the extra box rarely buys anything.
- Take `&T`, not `&Box<T>`, in function parameters. Deref coercion turns `&Box<T>` into `&T` at the call site, and the `&T` version also accepts values that are not boxed.
- Recursion through `Box` also means recursive drop. A long `Option<Box<Node>>` chain can overflow the stack when it is dropped (Exercise 2 fixes that).

<a id="s2"></a>

## Deref and DerefMut: what makes a pointer feel like a pointer

Implementing `Deref` gives your type a `*` operator and lets the compiler insert deref calls for you. Here is a minimal smart pointer with both traits:

```rust
use std::ops::{Deref, DerefMut};

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

fn greet(name: &str) {
    println!("hello, {name}");
}

fn main() {
    let mut m = MyBox::new(String::from("ferris"));
    greet(&m);                 // &MyBox<String> -> &String -> &str
    m.push_str("!");           // auto-deref through DerefMut
    *m = String::from("crab"); // *m is *DerefMut::deref_mut(&mut m)
    println!("{} {}", m.len(), *m);
    let s: &str = &m;
    println!("{s}");

    let bb = Box::new(MyBox::new(String::from("two levels")));
    greet(&bb);                // &Box<MyBox<String>> -> &MyBox<String> -> &String -> &str
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s02_mybox_deref`

```text
hello, ferris
4 crab
crab
hello, two levels
```

Three mechanisms are at work:

- **The `*` operator.** For a non-`Box` type, `*m` means `*Deref::deref(&m)` in a read context and `*DerefMut::deref_mut(&mut m)` in a write context such as `*m = ...`.
- **Deref coercion.** At a coercion site (a function argument, a `let` with a type annotation, a struct field initializer, a return value) the compiler turns `&U` into `&T` by applying `deref` as many times as needed. `&Box<MyBox<String>>` reaches `&str` in three steps. It is resolved at compile time.
- **Auto-deref in method calls and field access.** `m.push_str("!")` and `e.name` look through `Deref` until they find the method or field.

Method lookup walks a list of receiver types: `T`, then `&T`, then `&mut T`, then `*T` and its borrows, and so on down the deref chain. At each step inherent methods are tried before trait methods, and the first match wins.

**Quiz:** `Stack` derefs to `Vec<i32>` but also has its own `len`. What does the first line print?

```rust
use std::ops::Deref;

struct Stack(Vec<i32>);

impl Deref for Stack {
    type Target = Vec<i32>;
    fn deref(&self) -> &Vec<i32> {
        &self.0
    }
}

impl Stack {
    fn len(&self) -> usize {
        999
    }
}

fn main() {
    let s = Stack(vec![1, 2, 3]);
    println!("{}", s.len());
    println!("{}", (*s).len());
    println!("{}", s.first().unwrap());
}
```

- **A.** `999`, then `3`, then `1`.
- **B.** `3`, then `3`, then `1`.
- **C.** A compile error about an ambiguous method `len`.

<details>
<summary>Answer</summary>

**A.** `999`, then `3`, then `1`.

Right. Method lookup tries the receiver type `Stack` first, finds the inherent `Stack::len`, and stops. It only reaches `Vec::len` through an explicit `(*s).len()`. `first` exists only on the slice, so lookup continues through `Deref` to `Vec` and then to `[i32]`.

▶ Run: `cargo run -p advanced-05-smart-pointers --example quiz_s02_inherent_method_shadows`

</details>

### Where coercion does not happen

Coercion only applies where the compiler already knows the target type. Operators are trait calls with both types fixed, so they do not deref:

**Quiz:** Does this compile?

```rust
fn main() {
    let b = Box::new(String::from("hi"));
    println!("{}", b == "hi");
}
```

- **A.** Yes, it prints `true`.
- **B.** No: `error[E0308]: mismatched types`, expected `Box<String>`, found `&str`.

<details>
<summary>Answer</summary>

**B.** No: `error[E0308]: mismatched types`, expected `Box<String>`, found `&str`.

Right. `==` is `PartialEq::eq`, and `Box<T>` only implements `PartialEq<Box<T>>`. No deref is inserted for operator operands. Write `*b == "hi"` (`String: PartialEq<&str>`) or `b.as_str() == "hi"`.

▶ Must fail with E0308: [snippets/quiz_s02_no_deref_for_operators.rs](snippets/quiz_s02_no_deref_for_operators.rs)

</details>

Generic parameters do not coerce either: the compiler infers `T` from the argument as written and then checks the bound. This is where using `Deref` to imitate inheritance falls apart:

```rust
use std::fmt::Display;
use std::ops::Deref;

struct Person { name: String }
impl Display for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

// Anti-pattern: Deref used as "inheritance"
struct Employee { person: Person, salary: u32 }
impl Deref for Employee {
    type Target = Person;
    fn deref(&self) -> &Person { &self.person }
}

fn show(x: &impl Display) {
    println!("{x}");
}

fn main() {
    let e = Employee { person: Person { name: "Ana".into() }, salary: 1 };
    println!("{} {}", e.name, e.salary); // field access auto-derefs
    show(&e);
}
```

▶ Must fail with E0277: [snippets/s02_deref_inheritance_generic_fails.rs](snippets/s02_deref_inheritance_generic_fails.rs)

```text
error[E0277]: `Employee` doesn't implement `std::fmt::Display`
```

Field access and concrete `&Person` parameters work, generic code does not, and readers have to guess which methods are really `Employee`'s. The std docs ask that `Deref` be implemented only when the type transparently behaves like its target, the deref is cheap, and nobody will be surprised by the coercions. That describes smart pointers and thin wrappers such as `String` to `str`. For "is a" relationships, use composition and delegate, or a trait.

```rust
fn main() {
    let e = Employee { person: Person { name: "Ana".into() }, salary: 1 };
    println!("{} {}", e.name, e.salary);
    show(&*e);        // explicit deref: works
    show_person(&e);  // concrete target type: coercion applies
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s02_deref_inheritance_workarounds`

### Pitfalls

- Inherent methods on your pointer type shadow methods on the target. Give them names the target will never use, or make them associated functions (`Rc::strong_count(&rc)` instead of `rc.strong_count()` is the std convention for exactly this reason).
- `deref` should never fail or do expensive work, since it runs implicitly and often.
- `DerefMut` has `Deref` as a supertrait and reuses its `Target`. Leaving `DerefMut` out is how `Rc` stays read-only.
- When a generic call rejects your wrapper, pass `&*x` to deref explicitly.

<a id="s3"></a>

## Drop: exactly when destructors run

`Drop::drop(&mut self)` runs once, right before a value goes away. The compiler inserts the calls, so the rules about when they happen are worth knowing precisely. These types make the order visible:

```rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Pair {
    first: Noisy,
    second: Noisy,
}

impl Drop for Pair {
    fn drop(&mut self) {
        println!("drop Pair (fields still alive: {} {})", self.first.0, self.second.0);
    }
}

fn make(name: &'static str) -> Noisy {
    Noisy(name)
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s03_noisy_types`

Locals, struct fields, tuples, arrays and temporaries:

```rust
{
    let _a = Noisy("a");
    let _b = Noisy("b");
    let _c = Noisy("c");
}
println!("-- struct fields");
{
    let _p = Pair { first: Noisy("first"), second: Noisy("second") };
}
println!("-- tuple and array");
{
    let _t = (Noisy("t0"), Noisy("t1"));
    let _arr = [Noisy("e0"), Noisy("e1")];
}
println!("-- temporaries");
{
    let len = make("temp").0.len();
    println!("after let, len = {len}");
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s03_drop_order_basics`

```text
drop c
drop b
drop a
-- struct fields
drop Pair (fields still alive: first second)
drop first
drop second
-- tuple and array
drop e0
drop e1
drop t0
drop t1
-- temporaries
drop temp
after let, len = 4
```

- **Locals** drop in reverse declaration order, so later values can safely borrow earlier ones.
- **Structs**: the type's own `Drop::drop` runs first, while every field is still intact. Then the fields drop in declaration order, not in reverse.
- **Tuples and arrays** drop their elements first to last. (The array is dropped before the tuple because it is the later local.)
- **Temporaries** drop at the end of the enclosing statement. The `Noisy` returned by `make("temp")` is gone before the next line runs.

**Quiz:** The fields are initialized in the opposite order to how they are declared. What is printed?

```rust
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0); }
}
struct Pair { first: Noisy, second: Noisy }
impl Drop for Pair {
    fn drop(&mut self) { println!("drop Pair"); }
}
fn main() {
    let _p = Pair { second: Noisy("second"), first: Noisy("first") };
}
```

- **A.** `drop Pair`, `drop second`, `drop first` (reverse of initialization)
- **B.** `drop Pair`, `drop first`, `drop second`
- **C.** `drop first`, `drop second`, `drop Pair`

<details>
<summary>Answer</summary>

**B.** `drop Pair`, `drop first`, `drop second`

Right. The order of a struct expression does not matter. The outer `Drop` runs first with all fields alive, then fields drop in the order they are declared in the struct definition.

▶ Run: `cargo run -p advanced-05-smart-pointers --example quiz_s03_field_drop_order`

</details>

### let \_, assignment and moves

```rust
{
    let _ = Noisy("underscore");
    let _x = Noisy("named");
    println!("end of block");
}

{
    let mut x = Noisy("old");
    x = Noisy("new");
    println!("after assignment");
    let _ = &x;
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s03_let_underscore_and_assignment`

```text
drop underscore
end of block
drop named
drop old
after assignment
drop new
```

`_` is a pattern that binds nothing. `let _ = Noisy("underscore");` evaluates a temporary that no binding keeps alive, so it drops at the end of the statement. `_x` is a real binding that lives to the end of the block. Assigning to an initialized variable drops the old value immediately. A value that was moved out is not dropped at its old location: its new owner drops it.

**Quiz:** What is the output?

```rust
fn main() {
    let v = Noisy("v1");
    let v = Noisy("v2");
    let _ = Noisy("tmp");
    println!("end");
}
```

- **A.** `end`, `drop tmp`, `drop v2`, `drop v1`
- **B.** `drop v1`, `drop tmp`, `end`, `drop v2`
- **C.** `drop tmp`, `end`, `drop v2`, `drop v1`

<details>
<summary>Answer</summary>

**C.** `drop tmp`, `end`, `drop v2`, `drop v1`

Right. `let _ =` with a fresh value drops it at the semicolon. Shadowing does not drop anything: the first `v` is just unnamed from then on, and both are dropped at the end of scope in reverse declaration order.

▶ Run: `cargo run -p advanced-05-smart-pointers --example quiz_s03_shadowing_and_underscore`

</details>

**Quiz:** Now `_` is used with an existing binding. What is the output?

```rust
fn main() {
    let y = Noisy("y");
    let _ = y;
    println!("end");
}
```

- **A.** `end`, then `drop y`
- **B.** `drop y`, then `end`

<details>
<summary>Answer</summary>

**A.** `end`, then `drop y`

Right. `y` is a place expression, and the `_` pattern does not bind it, so nothing is moved. `let _ = y;` is a no-op, and `y` drops at the end of `main`.

▶ Run: `cargo run -p advanced-05-smart-pointers --example quiz_s03_underscore_place`

</details>

### Ending a life early, or never

You cannot call the destructor yourself:

```rust
fn main() {
    let mut n = Noisy("n");
    n.drop();
}
```

▶ Must fail with E0040: [snippets/s03_explicit_drop_call.rs](snippets/s03_explicit_drop_call.rs)

```text
error[E0040]: explicit use of destructor method
```

The compiler suggests `drop(n)`. `std::mem::drop` is an ordinary function with an empty body: it takes ownership, and the value drops when the parameter goes out of scope. The opposite is `std::mem::forget`, which takes ownership and never runs the destructor. It is safe, because leaking memory is not undefined behaviour in Rust.

```rust
{
    let d = Noisy("dropped early");
    let f = Noisy("forgotten");
    drop(d);
    std::mem::forget(f);
    println!("end of block");
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s03_drop_and_forget`

```text
drop dropped early
end of block
```

`ManuallyDrop<T>` is the per-value version: a zero-cost wrapper whose contents are never dropped automatically. Dropping it by hand is `unsafe`, because you promise not to touch the value afterwards:

```rust
use std::mem::ManuallyDrop;
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0); }
}
fn main() {
    let mut m = ManuallyDrop::new(Noisy("manual"));
    println!("inner: {}", m.0); // Deref to Noisy
    // SAFETY: m is not used again after this call.
    unsafe { ManuallyDrop::drop(&mut m) };
    let _never = ManuallyDrop::new(Noisy("never"));
    let back: Noisy = ManuallyDrop::into_inner(ManuallyDrop::new(Noisy("into_inner")));
    println!("end of main");
    let _ = &back;
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s03_manually_drop`

```text
inner: manual
drop manual
end of main
drop into_inner
```

Finally, a type cannot be both `Copy` and `Drop`: `` error[E0184]: the trait `Copy` cannot be implemented for this type; the type has a destructor ``. Copies are bitwise and implicit, so there would be no single owner to run the destructor.

▶ Must fail with E0184: [snippets/s03_copy_and_drop.rs](snippets/s03_copy_and_drop.rs)

### Pitfalls

- `let _ = make_guard();` drops the guard immediately. For lock guards, timers and scope guards, bind it to a named variable such as `_guard`.
- Because a type's own `drop` runs before its fields drop, fields can still be used inside `drop`. The field order then decides which field is torn down first, which matters when one field refers to resources managed by another.
- Never rely on `Drop` for memory safety: `mem::forget`, `Rc` cycles and `ManuallyDrop` can all skip it in safe code. The [unsafe deep dive](../09-unsafe-ffi/README.md) covers why.
- A panic inside `drop` while the thread is already unwinding from another panic aborts the process, with the message `panic in a destructor during cleanup`.

<a id="s4"></a>

## Rc and Weak: shared ownership by counting

`Rc<T>` lets several owners share one value. `Rc::new` allocates a single heap block holding a strong count, a weak count and the value. The `Rc` itself is one pointer to that block (8 bytes on a 64-bit target, and `Option<Rc<T>>` is also 8). Cloning increments the strong count, dropping decrements it, and when it reaches zero the value is dropped.

```rust
use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("shared"));
    println!("after new: {}", Rc::strong_count(&a));
    let b = Rc::clone(&a);
    println!("after clone: {}", Rc::strong_count(&a));
    {
        let c = Rc::clone(&a);
        println!("inner scope: {} {}", Rc::strong_count(&c), Rc::ptr_eq(&a, &c));
    }
    println!("after scope: {}", Rc::strong_count(&a));
    drop(b);
    println!("after drop(b): {}", Rc::strong_count(&a));
    println!("len via Deref: {}", a.len());
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s04_rc_counts`

```text
after new: 1
after clone: 2
inner scope: 3 true
after scope: 2
after drop(b): 1
len via Deref: 6
```

`Rc::clone(&a)` and `a.clone()` do the same thing. The associated function form is the convention because it tells the reader that this is a cheap count increment, not a deep copy of the value.

Since several owners can see the value, `Rc` only implements `Deref`, never `DerefMut`:

```rust
let v = Rc::new(vec![1, 2, 3]);
v.push(4);
```

▶ Must fail with E0596: [snippets/s04_rc_no_deref_mut.rs](snippets/s04_rc_no_deref_mut.rs)

```text
error[E0596]: cannot borrow data in an `Rc` as mutable
```

To mutate shared data, put a cell inside: `Rc<Cell<T>>` or `Rc<RefCell<T>>` (sections 5 and 6).

**Quiz:** What does this print?

```rust
let a = Rc::new(0);
let b = Rc::clone(&a);
{
    let _c = Rc::clone(&b);
}
let w = Rc::downgrade(&a);
println!("{} {}", Rc::strong_count(&a), Rc::weak_count(&a));
```

- **A.** `3 1`
- **B.** `2 1`
- **C.** `2 0`

<details>
<summary>Answer</summary>

**B.** `2 1`

Right. `_c` was dropped at the end of its block, leaving `a` and `b` as strong owners. `Rc::downgrade` adds one weak reference without touching the strong count.

▶ Run: `cargo run -p advanced-05-smart-pointers --example quiz_s04_strong_and_weak_counts`

</details>

### Reference cycles leak

Counting cannot see cycles. If two values hold strong references to each other, neither count can reach zero:

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Node {
    name: &'static str,
    next: RefCell<Option<Rc<Node>>>,
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

fn main() {
    {
        let a = Rc::new(Node { name: "a", next: RefCell::new(None) });
        let b = Rc::new(Node { name: "b", next: RefCell::new(Some(Rc::clone(&a))) });
        *a.next.borrow_mut() = Some(Rc::clone(&b)); // close the cycle
        println!("a strong = {}, b strong = {}", Rc::strong_count(&a), Rc::strong_count(&b));
    } // a and b go out of scope: each count drops from 2 to 1, never to 0
    println!("end of main: no drop lines above means both nodes leaked");
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s04_rc_cycle_leaks`

**Quiz:** Which lines does this program print?

- **A.** `a strong = 2, b strong = 2`, then the `end of main` line, and no `drop` lines at all.
- **B.** `a strong = 2, b strong = 2`, then `drop b`, `drop a`, then the `end of main` line.
- **C.** It panics with a cycle detection error when the block ends.

<details>
<summary>Answer</summary>

**A.** `a strong = 2, b strong = 2`, then the `end of main` line, and no `drop` lines at all.

Right. Leaving the block drops the locals `a` and `b`, which takes each count from 2 to 1. Each node still owns the other, so neither value is ever dropped and their memory is never freed. Rust has no cycle collector, and leaks are not considered unsafe.

</details>

### Weak: a reference that does not keep the value alive

`Rc::downgrade` gives a `Weak<T>`. It keeps the allocation alive (so the counts stay readable) but not the value. To use it you call `upgrade`, which returns `Option<Rc<T>>`: `Some` while at least one strong owner exists, `None` afterwards.

```rust
use std::rc::{Rc, Weak};

fn main() {
    let strong = Rc::new(5);
    let weak: Weak<i32> = Rc::downgrade(&strong);
    println!("strong {} weak {}", Rc::strong_count(&strong), Rc::weak_count(&strong));
    println!("upgrade: {:?}", weak.upgrade());
    println!("strong while upgraded temp alive: {}", weak.upgrade().map(|r| Rc::strong_count(&r)).unwrap());
    drop(strong);
    println!("after drop: {:?}", weak.upgrade());
    println!("weak.strong_count() = {}", weak.strong_count());
    let empty: Weak<i32> = Weak::new();
    println!("Weak::new upgrade: {:?}", empty.upgrade());
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s04_weak_upgrade`

```text
strong 1 weak 1
upgrade: Some(5)
strong while upgraded temp alive: 2
after drop: None
weak.strong_count() = 0
Weak::new upgrade: None
```

The classic use is a tree: parents own children with `Rc`, and children point back with `Weak`. Ownership flows down only, so there is no cycle:

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });
    {
        let branch = Rc::new(Node {
            value: 5,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![Rc::clone(&leaf)]),
        });
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);
        println!("leaf parent = {:?}", leaf.parent.borrow().upgrade().map(|p| p.value));
        println!("branch strong = {}, weak = {}", Rc::strong_count(&branch), Rc::weak_count(&branch));
        println!("leaf strong = {}, weak = {}", Rc::strong_count(&leaf), Rc::weak_count(&leaf));
        println!("branch children = {}", branch.children.borrow().len());
    }
    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade().map(|p| p.value));
    println!("leaf strong = {}, weak = {}", Rc::strong_count(&leaf), Rc::weak_count(&leaf));
    println!("{}", leaf.value);
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s04_tree_with_weak_parent`

```text
leaf parent = Some(5)
branch strong = 1, weak = 1
leaf strong = 2, weak = 0
branch children = 1
leaf parent = None
leaf strong = 1, weak = 0
3
```

### Getting the value back out, and clone-on-write

```rust
use std::rc::Rc;

fn main() {
    // try_unwrap succeeds only for the last strong reference
    let a = Rc::new(String::from("only"));
    let b = Rc::clone(&a);
    let a = match Rc::try_unwrap(a) {
        Ok(s) => panic!("unexpected: {s}"),
        Err(rc) => rc, // handed back unchanged
    };
    drop(b);
    let s: String = Rc::try_unwrap(a).unwrap();
    println!("unwrapped: {s}");

    // into_inner: like try_unwrap(..).ok(); for Arc it also avoids a race
    let c = Rc::new(7);
    println!("into_inner: {:?}", Rc::into_inner(c));

    // make_mut: clone-on-write
    let mut x = Rc::new(vec![1, 2, 3]);
    let y = Rc::clone(&x);
    Rc::make_mut(&mut x).push(4); // shared: clones the Vec first
    println!("x = {:?}, y = {:?}", x, y);
    println!("ptr_eq after cow: {}", Rc::ptr_eq(&x, &y));
    Rc::make_mut(&mut x).push(5); // unique now: mutates in place, no clone
    println!("x = {:?}, strong = {}", x, Rc::strong_count(&x));

    // get_mut: Some only when unique (no other Rc or Weak)
    let mut z = Rc::new(1);
    *Rc::get_mut(&mut z).unwrap() += 1;
    let z2 = Rc::clone(&z);
    println!("get_mut while shared: {:?}", Rc::get_mut(&mut z));
    println!("z = {z}, z2 = {z2}");
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s04_try_unwrap_make_mut`

```text
unwrapped: only
into_inner: Some(7)
x = [1, 2, 3, 4], y = [1, 2, 3]
ptr_eq after cow: false
x = [1, 2, 3, 4, 5], strong = 1
get_mut while shared: None
z = 2, z2 = 2
```

- `Rc::try_unwrap(rc)` returns `Ok(T)` if `rc` was the only strong reference, and gives the `Rc` back in `Err` otherwise.
- `Rc::make_mut(&mut rc)` returns `&mut T`. If the value is shared, it first clones it into a fresh allocation (so `T: Clone` is required). If `rc` is already unique, it mutates in place.
- `Rc::get_mut(&mut rc)` never clones: it returns `Some(&mut T)` only when there are no other `Rc` or `Weak` pointers.

`Rc` updates its counts with plain, non-atomic arithmetic, so it is neither `Send` nor `Sync`. Moving one into `thread::spawn` fails with `` error[E0277]: `Rc<i32>` cannot be sent between threads safely ``. `Arc<T>` is the atomic counterpart with the same API; it is covered in the [concurrency deep dive](../06-concurrency/README.md).

▶ Must fail with E0277: [snippets/s04_rc_not_send.rs](snippets/s04_rc_not_send.rs)

### Pitfalls

- Any graph with back edges (parents, observers, doubly linked lists) leaks if every edge is an `Rc`. Decide which direction owns, and make the other `Weak`.
- `upgrade()` returns a new `Rc`, which bumps the strong count while it is alive. Do not store upgraded pointers longer than you need them.
- `Rc::make_mut` silently deep-clones when the value is shared. That is the point, but it can hide an expensive copy inside what looks like a mutation.
- `Rc<T>` does not give you mutability. If you find yourself wanting `Rc::get_mut` to succeed, you probably want a `RefCell` inside or a different ownership design.

<a id="s5"></a>

## Cell: mutation without references

Rust's aliasing rule is "many `&T` or one `&mut T`". Interior mutability types let you mutate through a `&T` while keeping the program sound. `Cell<T>` is the simplest: it never hands out a reference to its contents. You only move values in and out.

```rust
use std::cell::Cell;

struct Counter {
    hits: Cell<u32>,
}

impl Counter {
    fn touch(&self) -> u32 {
        // &self, yet we mutate: interior mutability
        self.hits.set(self.hits.get() + 1);
        self.hits.get()
    }
}

fn main() {
    let c = Cell::new(5);
    c.set(6);
    let old = c.replace(10);
    println!("old {old}, now {}", c.get());

    let name = Cell::new(String::from("ferris"));
    let taken = name.take(); // leaves String::default()
    println!("taken {taken:?}, left {:?}", name.take());
    name.set(String::from("crab"));
    println!("into_inner {:?}", name.into_inner());

    let a = Cell::new(1);
    let b = Cell::new(2);
    a.swap(&b);
    println!("a {} b {}", a.get(), b.get());

    let mut owned = Cell::new(3);
    *owned.get_mut() += 1; // &mut Cell gives &mut T: no runtime cost, statically checked
    println!("owned {}", owned.get());

    let counter = Counter { hits: Cell::new(0) };
    counter.touch();
    counter.touch();
    println!("hits {}", counter.touch());

    // Cell::from_mut and as_slice_of_cells: mutate a slice through shared handles
    let mut arr = [1, 2, 3];
    let cells: &[Cell<i32>] = Cell::from_mut(&mut arr[..]).as_slice_of_cells();
    for w in cells.windows(2) {
        w[1].set(w[1].get() + w[0].get());
    }
    println!("{:?}", arr);
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s05_cell_api`

```text
old 6, now 10
taken "ferris", left ""
into_inner "crab"
a 2 b 1
owned 4
hits 3
[1, 3, 6]
```

- `get` copies the value out, so it requires `T: Copy`.
- `set` and `replace` move a new value in; `replace` returns the old one.
- `take` swaps in `T::default()` and returns the old value, which makes `Cell` usable with non-`Copy` types such as `String`, `Vec` or `Option`.
- `swap` exchanges two cells' contents; `into_inner` consumes the cell.
- `get_mut(&mut self)` returns `&mut T`. Holding `&mut Cell<T>` already proves exclusive access, so no trick is needed.
- `Cell::from_mut` and `as_slice_of_cells` turn a `&mut [T]` into `&[Cell<T>]`, which allows several shared handles into one buffer at once.

Calling `get` on a `Cell<String>` does not compile:

```text
error[E0599]: the method `get` exists for struct `Cell<String>`, but its trait bounds were not satisfied
```

▶ Must fail with E0599: [snippets/s05_cell_get_needs_copy.rs](snippets/s05_cell_get_needs_copy.rs)

### Why Cell never hands out a reference

Suppose `Cell<Option<String>>` had a method returning `&Option<String>`. You could hold that reference to the inner `String`, call `set(None)` through another `&Cell`, and the `String` would be freed while you still point into it. By allowing only whole values in and out, `Cell` guarantees that no reference into its contents exists while it mutates. Every operation is a plain load or store with no runtime checks. The other half of the argument is threading: two threads calling `set` at once would be a data race, so `Cell<T>` is not `Sync`:

```text
error[E0277]: `Cell<i32>` cannot be shared between threads safely
```

▶ Must fail with E0277: [snippets/s05_cell_not_sync.rs](snippets/s05_cell_not_sync.rs)

It is still `Send` when `T` is, so moving a `Cell` into another thread is fine. Sharing one across threads needs an atomic or a lock.

**Quiz:** `Cell` makes aliasing visible. What does the first `println!` print?

```rust
use std::cell::Cell;
fn f(a: &Cell<i32>, b: &Cell<i32>) -> i32 {
    a.set(1);
    b.set(2);
    a.get()
}
fn main() {
    let x = Cell::new(0);
    println!("{}", f(&x, &x));
    let y = Cell::new(0);
    let z = Cell::new(0);
    println!("{}", f(&y, &z));
}
```

- **A.** `1`, since `a.set(1)` was the last write through `a`.
- **B.** It does not compile, because `x` is borrowed twice in one call.
- **C.** `2`, and the second line prints `1`.

<details>
<summary>Answer</summary>

**C.** `2`, and the second line prints `1`.

Right. Two shared borrows of `x` are allowed, and both parameters point at the same cell, so `b.set(2)` overwrites what `a` sees. With plain `&mut i32` parameters the compiler could assume `a` and `b` never alias; with `&Cell` it must not.

▶ Run: `cargo run -p advanced-05-smart-pointers --example quiz_s05_cell_aliasing`

</details>

### UnsafeCell: the primitive under all of them

`Cell`, `RefCell`, `OnceCell`, `Mutex` and the atomics all wrap `UnsafeCell<T>`. It is the only legal way to get mutable access to data that is reachable through a shared reference. Without it, the compiler is entitled to assume that memory behind a `&T` never changes. `UnsafeCell::get(&self)` returns a raw `*mut T`, and each wrapper supplies its own argument for why its use of that pointer is safe. Here is `Cell`'s argument in a dozen lines:

```rust
use std::cell::UnsafeCell;

pub struct MyCell<T> {
    value: UnsafeCell<T>,
}

impl<T: Copy> MyCell<T> {
    pub fn new(v: T) -> Self {
        MyCell { value: UnsafeCell::new(v) }
    }
    pub fn get(&self) -> T {
        // SAFETY: no reference to the inside ever escapes, and the type is
        // !Sync (UnsafeCell is !Sync), so no other access can overlap this copy.
        unsafe { *self.value.get() }
    }
    pub fn set(&self, v: T) {
        // SAFETY: same argument; the write cannot invalidate an outstanding &T
        // because we never hand one out.
        unsafe { *self.value.get() = v }
    }
}

fn main() {
    let c = MyCell::new(1);
    let r1 = &c;
    let r2 = &c;
    r1.set(r2.get() + 41);
    println!("{}", c.get());
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s05_my_cell`

One visible side effect: `UnsafeCell` hides its contents' niche from layout optimization. On a 64-bit target, `size_of::<Option<bool>>()` is 1 but `size_of::<Option<Cell<bool>>>()` is 2. The [unsafe deep dive](../09-unsafe-ffi/README.md) goes further.

▶ Run: `cargo run -p advanced-05-smart-pointers --example s05_cell_layout`

### Pitfalls

- `cell.get()` on a large `Copy` type copies every time. For big structs, prefer `replace` or `take`, or a `RefCell`.
- `Cell` makes `&self` methods mutate state, which can surprise callers who reasoned "it takes `&self`, so nothing changes". Document it.
- A struct with a `Cell` field is no longer `Sync`, so it cannot sit in a `static` or be shared across threads. Use atomics for counters that cross threads.

<a id="s6"></a>

## RefCell: borrow checking at runtime

When you need a real reference into shared mutable data (to call `&mut self` methods on a `Vec`, say), `RefCell<T>` moves the borrow rules from compile time to run time. It stores a word-sized borrow flag next to the value (so `RefCell<i32>` and even `RefCell<u8>` are 16 bytes on a 64-bit target). The flag counts the live shared borrows, or marks one exclusive borrow.

- `borrow()` checks that no exclusive borrow is active, increments the count, and returns a `Ref<'_, T>` guard.
- `borrow_mut()` checks that there are no borrows at all, marks the cell as exclusively borrowed, and returns a `RefMut<'_, T>`.
- Dropping a guard undoes its change to the flag. The guards implement `Deref` (and `DerefMut` for `RefMut`), so they behave like `&T` and `&mut T`.

Violating the rules panics. These are the exact messages from the rustc 1.97 standard library (the number after `'main'` is a thread id and varies between runs):

```rust
use std::cell::RefCell;
fn main() {
    let c = RefCell::new(vec![1]);
    let _a = c.borrow_mut();
    let _b = c.borrow_mut(); // panics
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s06_borrow_mut_twice_panics`

```text
thread 'main' (14074) panicked at course/02-advanced/05-smart-pointers/examples/s06_borrow_mut_twice_panics.rs:9:16:
RefCell already borrowed
```

```rust
let c = RefCell::new(vec![1]);
let _a = c.borrow_mut();
let _b = c.borrow(); // panics
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s06_borrow_after_borrow_mut_panics`

```text
RefCell already mutably borrowed
```

Calling `borrow_mut()` while any `Ref` is alive also panics with `RefCell already borrowed`. The reported location is your call site, not a line inside std, because these methods are `#[track_caller]`. When failure is an expected outcome, use the fallible versions:

```rust
use std::cell::RefCell;
fn main() {
    let c = RefCell::new(5);
    let g = c.borrow_mut();
    match c.try_borrow() {
        Ok(v) => println!("got {v}"),
        Err(e) => println!("try_borrow failed: {e} / {e:?}"),
    }
    drop(g);
    let r = c.borrow();
    match c.try_borrow_mut() {
        Ok(_) => println!("got mut"),
        Err(e) => println!("try_borrow_mut failed: {e} / {e:?}"),
    }
    println!("still readable: {}", *r);
    drop(r);
    *c.borrow_mut() += 1;
    println!("{}", c.into_inner());
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s06_try_borrow`

```text
try_borrow failed: RefCell already mutably borrowed / BorrowError
try_borrow_mut failed: RefCell already borrowed / BorrowMutError
still readable: 5
6
```

### Guard lifetimes are temporary lifetimes

Almost every `RefCell` panic in real code comes from a guard that lives longer than it seems to. A guard that is a temporary lives until the end of the enclosing statement, and a few constructs make that statement larger than it looks:

```rust
let c = RefCell::new(vec![1, 2, 3]);

// Temporary Ref dropped at the end of the let statement: fine.
let n = c.borrow().len();
c.borrow_mut().push(n as i32);
println!("{:?}", c.borrow());
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s06_temporary_guard_ok`

That works because the `Ref` created by `c.borrow()` dies at the semicolon of the `let`.

**Quiz:** What happens here (edition 2024)?

```rust
let c = RefCell::new(vec![1, 2, 3]);
// The Ref from c.borrow() lives until the end of the whole `if let`
// body, so the borrow_mut inside the body panics.
if let Some(last) = c.borrow().last() {
    c.borrow_mut().push(*last + 1);
}
```

- **A.** It panics with `RefCell already borrowed`.
- **B.** It runs and the vector becomes `[1, 2, 3, 4]`.
- **C.** It fails to compile with E0502, mutable borrow while immutably borrowed.

<details>
<summary>Answer</summary>

**A.** It panics with `RefCell already borrowed`.

Right. The borrow checker sees two calls on `&c`, which is fine at compile time. At run time, temporaries in an `if let` scrutinee live until the end of the `then` block (and `last` borrows from this one anyway). So `borrow_mut` finds an active shared borrow and panics. Copy the value out in a separate `let` first.

▶ Run: `cargo run -p advanced-05-smart-pointers --example quiz_s06_if_let_guard_panics`

</details>

```rust
let c = RefCell::new(vec![1, 2, 3]);
let last = c.borrow().last().copied(); // Ref dropped at the semicolon
if let Some(last) = last {
    c.borrow_mut().push(last + 1);
}
println!("{:?}", c.borrow());
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s06_copy_out_first`

Edition 2024 shortened two of these lifetimes. The scrutinee temporaries of `if let` are now dropped before the `else` block, and temporaries in a block's tail expression are dropped before the block's locals.

**Quiz:** The vector is empty, so the `else` branch runs. With `--edition 2024`, what happens?

```rust
let c: RefCell<Vec<i32>> = RefCell::new(vec![]);
if let Some(x) = c.borrow().first() {
    println!("first {x}");
} else {
    c.borrow_mut().push(0);
}
println!("{:?}", c.borrow());
```

- **A.** It panics with `RefCell already borrowed`, because the `Ref` lives until the end of the whole `if let`.
- **B.** It prints `[0]`.

<details>
<summary>Answer</summary>

**B.** It prints `[0]`.

Right. In edition 2024 the `Ref` from the scrutinee is dropped before the `else` block starts, so `borrow_mut` succeeds. The same program compiled with `--edition 2021` panics with `RefCell already borrowed`.

▶ Run: `cargo run -p advanced-05-smart-pointers --example quiz_s06_if_let_else_2024`

</details>

`match` did not change: the scrutinee's temporaries live until the end of the whole `match`, so this still panics in edition 2024:

```rust
let c = RefCell::new(vec![1, 2, 3]);
match c.borrow().len() {
    3 => c.borrow_mut().push(4), // panics: Ref temporary lives for the whole match
    _ => {}
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s06_match_guard_panics`

The tail expression change lets this function compile in edition 2024. In edition 2021 it is `` error[E0597]: `c` does not live long enough ``, because the `Ref` temporary outlived `c`:

```rust
fn len() -> usize {
    let c = RefCell::new(vec![1, 2, 3]);
    c.borrow().len()
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s06_tail_expression_2024`

### The re-entrancy bug

The most common large-scale version of this bug: a method holds a borrow while calling out to code that borrows again. Callbacks and observers are the usual culprits.

```rust
use std::cell::RefCell;
struct Bus {
    listeners: RefCell<Vec<Box<dyn Fn(&Bus, &str)>>>,
}

impl Bus {
    fn subscribe(&self, f: impl Fn(&Bus, &str) + 'static) {
        self.listeners.borrow_mut().push(Box::new(f));
    }
    fn emit(&self, msg: &str) {
        // The Ref guard lives for the whole loop...
        for l in self.listeners.borrow().iter() {
            l(self, msg); // ...so a listener that subscribes panics.
        }
    }
}

fn main() {
    let bus = Bus { listeners: RefCell::new(Vec::new()) };
    bus.subscribe(|bus, msg| {
        println!("got {msg}");
        bus.subscribe(|_, m| println!("late listener got {m}"));
    });
    bus.emit("hello");
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s06_reentrancy_bug`

```text
got hello

thread 'main' (14570) panicked at course/02-advanced/05-smart-pointers/examples/s06_reentrancy_bug.rs:13:24:
RefCell already borrowed
```

The `Ref` from `self.listeners.borrow()` lives for the entire `for` loop, and the listener calls `subscribe`, which needs `borrow_mut`. The fix is to never call unknown code while holding a guard: take a snapshot, release the borrow, then call. Storing the listeners as `Rc` instead of `Box` makes the snapshot a handful of count increments.

```rust
use std::cell::RefCell;
use std::rc::Rc;

type Listener = Rc<dyn Fn(&Bus, &str)>;

struct Bus {
    listeners: RefCell<Vec<Listener>>,
}

impl Bus {
    fn subscribe(&self, f: impl Fn(&Bus, &str) + 'static) {
        self.listeners.borrow_mut().push(Rc::new(f));
    }
    fn emit(&self, msg: &str) {
        // Snapshot the list (cheap Rc clones), release the borrow, then call.
        let snapshot: Vec<Listener> = self.listeners.borrow().clone();
        for l in snapshot {
            l(self, msg);
        }
    }
}

fn main() {
    let bus = Bus { listeners: RefCell::new(Vec::new()) };
    bus.subscribe(|bus, msg| {
        println!("got {msg}");
        bus.subscribe(|_, m| println!("late listener got {m}"));
    });
    bus.emit("one");
    bus.emit("two");
    println!("listeners: {}", bus.listeners.borrow().len());
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s06_reentrancy_fixed`

```text
got one
got two
late listener got two
listeners: 3
```

### Narrowing a guard with Ref::map

`Ref::map` and `RefMut::map` turn a guard for the whole value into a guard for one part of it, so you can return a borrow of a field without exposing the `RefCell`. `Ref::filter_map` does the same for an optional part. The original borrow stays active as long as the mapped guard lives.

```rust
use std::cell::{Ref, RefCell, RefMut};

struct Config {
    name: String,
    ports: Vec<u16>,
}

struct Server {
    config: RefCell<Config>,
}

impl Server {
    // Return a guard that points at one field, without exposing the RefCell.
    fn name(&self) -> Ref<'_, str> {
        Ref::map(self.config.borrow(), |c| c.name.as_str())
    }
    fn ports_mut(&self) -> RefMut<'_, Vec<u16>> {
        RefMut::map(self.config.borrow_mut(), |c| &mut c.ports)
    }
    fn first_port(&self) -> Option<Ref<'_, u16>> {
        Ref::filter_map(self.config.borrow(), |c| c.ports.first()).ok()
    }
}

fn main() {
    let s = Server { config: RefCell::new(Config { name: "api".into(), ports: vec![] }) };
    println!("first port: {:?}", s.first_port().map(|p| *p));
    s.ports_mut().push(8080);
    println!("{} {:?}", &*s.name(), s.first_port().map(|p| *p));
    let n = s.name();
    println!("mut borrow while name guard alive: {}", s.config.try_borrow_mut().is_err());
    drop(n);
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s06_ref_map`

```text
first port: None
api Some(8080)
mut borrow while name guard alive: true
```

### Rc<RefCell<T>>: shared, mutable, single-threaded

`Rc` gives shared ownership, `RefCell` gives mutation through it. Together they model graphs and shared state in single-threaded code:

```rust
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Account {
    balance: i64,
}

struct Wallet {
    owner: &'static str,
    account: Rc<RefCell<Account>>,
}

fn main() {
    let shared = Rc::new(RefCell::new(Account { balance: 100 }));
    let alice = Wallet { owner: "alice", account: Rc::clone(&shared) };
    let bob = Wallet { owner: "bob", account: Rc::clone(&shared) };

    alice.account.borrow_mut().balance -= 30;
    bob.account.borrow_mut().balance += 5;

    println!("{} and {} see {:?}", alice.owner, bob.owner, shared.borrow());
    println!("owners: {}", Rc::strong_count(&shared));
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s06_rc_refcell_shared`

```text
alice and bob see Account { balance: 75 }
owners: 3
```

### Pitfalls

- Keep guards short-lived. Copy or clone what you need out of a `Ref` in its own `let`, then act.
- `match cell.borrow().something()` and the `then` branch of `if let` keep the guard alive for the whole construct.
- Never call a callback, trait object or user closure while holding a guard, unless you can prove it will not touch the same cell.
- `RefCell` costs a check and a counter update per borrow, and turns a compile error into a panic. Reach for it when the borrow structure truly depends on run time state, not to silence the borrow checker.
- Like `Cell`, `RefCell<T>` is `Send` (if `T` is) but not `Sync`. The thread-safe analogue is `RwLock`.

<a id="s7"></a>

## Lazy and once-initialized cells

A very common kind of interior mutability is "compute once, then read forever". std has four types for it. `OnceCell` and `OnceLock` became stable in Rust 1.70, `LazyCell` and `LazyLock` in 1.80, and together they replace most uses of the `lazy_static` and `once_cell` crates.

| Type | Initializer | Threads |
|---|---|---|
| `std::cell::OnceCell<T>` | given at each `get_or_init` call | single thread, not `Sync` |
| `std::cell::LazyCell<T, F>` | stored at construction | single thread, not `Sync` |
| `std::sync::OnceLock<T>` | given at each `get_or_init` call | `Sync`: usable in a `static` |
| `std::sync::LazyLock<T, F>` | stored at construction | `Sync`: usable in a `static` |

`OnceCell` hands out `&T` after initialization. That is sound because the value is written exactly once and never changed again, so no reference can be invalidated.

```rust
use std::cell::{Cell, OnceCell};

struct Report {
    raw: Vec<u32>,
    total: OnceCell<u32>,
    computed: Cell<u32>,
}

impl Report {
    fn total(&self) -> u32 {
        *self.total.get_or_init(|| {
            self.computed.set(self.computed.get() + 1);
            self.raw.iter().sum()
        })
    }
}

fn main() {
    let r = Report { raw: vec![1, 2, 3], total: OnceCell::new(), computed: Cell::new(0) };
    println!("{} {} {}", r.total(), r.total(), r.total());
    println!("init ran {} time(s)", r.computed.get());

    let cell: OnceCell<&str> = OnceCell::new();
    println!("get before: {:?}", cell.get());
    println!("set 1: {:?}", cell.set("first"));
    println!("set 2: {:?}", cell.set("second"));
    println!("get after: {:?}", cell.get());
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s07_once_cell`

```text
6 6 6
init ran 1 time(s)
get before: None
set 1: Ok(())
set 2: Err("second")
get after: Some("first")
```

`set` on a full cell does not overwrite: it gives your value back in `Err`. If an initializer tries to initialize the same cell from inside itself, `get_or_init` panics with `reentrant init`.

**Quiz:** In what order are these lines printed?

```rust
let lazy = LazyCell::new(|| {
    println!("computing...");
    42
});
println!("before first use");
println!("value {}", *lazy);
println!("value {}", *lazy);
```

- **A.** `computing...`, `before first use`, `value 42`, `value 42`
- **B.** `before first use`, `computing...`, `value 42`, `value 42`
- **C.** `before first use`, `computing...`, `value 42`, `computing...`, `value 42`

<details>
<summary>Answer</summary>

**B.** `before first use`, `computing...`, `value 42`, `value 42`

Right. `LazyCell::new` only stores the closure. The first `*lazy` (a `Deref`) runs it and caches the result, and later derefs return the cached value.

▶ Run: `cargo run -p advanced-05-smart-pointers --example quiz_s07_lazy_cell_order`

</details>

For globals, use the `sync` versions. This is the modern replacement for `lazy_static!`:

```rust
use std::collections::HashMap;
use std::sync::{LazyLock, OnceLock};

static UNITS: LazyLock<HashMap<&'static str, u64>> = LazyLock::new(|| {
    println!("building UNITS");
    HashMap::from([("KiB", 1024), ("MiB", 1024 * 1024)])
});

static START_ARG: OnceLock<String> = OnceLock::new();

fn start_arg() -> &'static str {
    START_ARG.get_or_init(|| String::from("default"))
}

fn main() {
    println!("main started");
    println!("{}", UNITS["KiB"]);
    println!("{}", UNITS["MiB"]);
    println!("{}", start_arg());
    println!("set later: {:?}", START_ARG.set(String::from("too late")));
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s07_lazy_lock_statics`

```text
main started
building UNITS
1024
1048576
default
set later: Err("too late")
```

Putting a `LazyCell` in a `static` fails, because statics must be `Sync`. The error points at the `UnsafeCell` inside and ends with `` note: shared static variables must have a type that implements `Sync` ``.

▶ Must fail with E0277: [snippets/s07_lazy_cell_in_static.rs](snippets/s07_lazy_cell_in_static.rs)

### Pitfalls

- If a `LazyCell` initializer panics, the cell is poisoned: every later access panics with `LazyCell instance has previously been poisoned`. `LazyLock` behaves the same way.
- `LazyCell<T, F>` carries the closure type, with `F` defaulting to `fn() -> T`. A field typed `LazyCell<u32>` therefore accepts only non-capturing closures (a capturing one is `error[E0308]: mismatched types`). For a capturing initializer, add a type parameter for `F` or use `OnceCell<T>` with the initializer at the call site.
- A `LazyLock` initializer runs while other threads that touch the static wait for it. Keep it short and never let it access the same static.
- Mapping from the crates: `lazy_static!` and `once_cell::sync::Lazy` become `LazyLock`, `once_cell::sync::OnceCell` becomes `OnceLock`, and `once_cell::unsync` maps to `std::cell`.

▶ The `LazyCell<u32>` field pitfall must fail with E0308: [snippets/s07_lazy_cell_field_capturing.rs](snippets/s07_lazy_cell_field_capturing.rs)

<a id="s8"></a>

## Cow, and choosing the right pointer

`Cow<'a, B>` (clone on write) holds either a borrowed `&'a B` or an owned `B::Owned`: `Cow<'_, str>` is a `&str` or a `String`, and `Cow<'_, [T]>` is a `&[T]` or a `Vec<T>`. It derefs to `&B` either way. Its main job is to let a function return its input unchanged without allocating, and allocate only when it actually modifies something.

```rust
use std::borrow::Cow;

// Escape < and > for HTML, allocating only if the input contains one.
fn escape(input: &str) -> Cow<'_, str> {
    if !input.contains(['<', '>']) {
        return Cow::Borrowed(input);
    }
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
    Cow::Owned(out)
}

fn main() {
    let a = escape("plain text");
    let b = escape("a < b");
    println!("{a} borrowed={}", matches!(a, Cow::Borrowed(_)));
    println!("{b} borrowed={}", matches!(b, Cow::Borrowed(_)));

    // to_mut clones a Borrowed value on first call, then mutates in place.
    let mut c: Cow<'_, [i32]> = Cow::Borrowed(&[1, 2, 3]);
    println!("before: borrowed={}", matches!(c, Cow::Borrowed(_)));
    c.to_mut().push(4);
    println!("after: owned={} {:?}", matches!(c, Cow::Owned(_)), c);

    // into_owned: no clone if already Owned.
    let s: String = b.into_owned();
    println!("{s}");

    // std uses Cow too: from_utf8_lossy borrows when the bytes are valid UTF-8.
    let ok = String::from_utf8_lossy(b"hello");
    let bad = String::from_utf8_lossy(b"he\xFFllo");
    println!("{ok} {}", matches!(ok, Cow::Borrowed(_)));
    println!("{bad} {}", matches!(bad, Cow::Borrowed(_)));

    // Cow<str> derefs to &str
    let len = a.len();
    println!("{len}");
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s08_cow_escape`

```text
plain text borrowed=true
a &lt; b borrowed=false
before: borrowed=true
after: owned=true [1, 2, 3, 4]
a &lt; b
hello true
he�llo false
10
```

- `to_mut()` returns `&mut B::Owned`. On a `Borrowed` value it clones first and switches to `Owned`. Later calls reuse the owned value.
- `into_owned()` returns the owned form, cloning only if the value was borrowed.
- On a 64-bit target, `Cow<'_, str>` is 24 bytes, the same as `String`: the enum tag fits in a niche of the `String`.

**Quiz:** `String::from_utf8_lossy` returns `Cow<'_, str>`. Given valid UTF-8 input `b"hello"`, which variant comes back?

- **A.** `Cow::Borrowed`, pointing into the input bytes.
- **B.** `Cow::Owned`, since a `String` always has to be built.

<details>
<summary>Answer</summary>

**A.** `Cow::Borrowed`, pointing into the input bytes.

Right. Valid UTF-8 can be reinterpreted as `&str` in place. Only invalid input, which needs `U+FFFD` replacement characters inserted, allocates a new `String`. That is exactly the shape of the `escape` function above.

</details>

`Cow<'static, str>` also works well as a struct field that usually holds a literal but sometimes needs a computed string:

```rust
use std::borrow::Cow;

struct Label {
    text: Cow<'static, str>,
}

impl Label {
    fn new(text: impl Into<Cow<'static, str>>) -> Self {
        Label { text: text.into() }
    }
}

fn main() {
    let fixed = Label::new("OK");                     // &'static str: no allocation
    let dynamic = Label::new(format!("Item {}", 3));  // String: moved in, no copy
    println!("{} {}", fixed.text, dynamic.text);
    println!("{} {}", matches!(fixed.text, Cow::Borrowed(_)), matches!(dynamic.text, Cow::Owned(_)));
}
```

▶ Run: `cargo run -p advanced-05-smart-pointers --example s08_cow_struct_field`

### Which pointer for which job

| You need | Use | Cost and failure mode |
|---|---|---|
| Single owner on the heap, recursive or unsized type | `Box<T>` | One allocation. No runtime checks. |
| Several owners, one thread, read-only | `Rc<T>` (plus `Weak<T>` for back edges) | Non-atomic count updates. Cycles leak. |
| Several owners across threads | `Arc<T>` | Atomic count updates. |
| Mutate a small `Copy` value through `&self` | `Cell<T>` | Plain loads and stores. Cannot be borrowed. |
| Borrow and mutate through `&self`, one thread | `RefCell<T>` | Flag check per borrow. Panics on conflict. |
| Shared mutation across threads | `Mutex<T>`, `RwLock<T>`, atomics | Locking. Can deadlock or be poisoned. |
| Initialize once, read many times | `OnceCell`, `LazyCell`; `OnceLock`, `LazyLock` for statics | One check per access. A panicking initializer poisons `LazyCell` and `LazyLock`; re-entrant initialization panics. |
| Usually borrowed, sometimes owned | `Cow<'a, B>` | A branch on each access. Clones on first write. |

### Pitfalls

- A function returning `Cow<'_, str>` ties its result to the input's lifetime. Callers who need to keep the result past the input must call `into_owned()`.
- `to_mut()` clones the whole borrowed value, even for a one-character change. Decide whether to allocate before you start modifying, as `escape` does.
- `Cow<'_, [T]>` requires `T: Clone`: for an element type `NotClone` that lacks `Clone`, rustc reports `` error[E0277]: the trait bound `[NotClone]: ToOwned` is not satisfied ``.
- Do not reach for `Cow` by default. When nearly every call allocates anyway, returning `String` is simpler.

▶ The `Cow<'_, [NotClone]>` pitfall must fail with E0277: [snippets/s08_cow_needs_clone.rs](snippets/s08_cow_needs_clone.rs)

<a id="s9"></a>

## Exercises

Ordered from warm-up to harder. Work in [`src/exercises.rs`](src/exercises.rs), where each function and method is a `todo!()`, and check your work with `cargo test -p advanced-05-smart-pointers`. The reference solution is [`src/solutions.rs`](src/solutions.rs) (`cargo test -p advanced-05-smart-pointers --features solutions`), and the solution blocks below show the same code; the `main` functions of the original solutions are now tests in [`tests/exercises.rs`](tests/exercises.rs).

### 1. Predict the drop log [Level 1]

Write a `Guard<'a>` with a `name: &'static str` and a `log: &'a RefCell<Vec<&'static str>>`, whose `Drop` pushes its name into the log. Then predict the log after this block, and return your prediction from `predicted_log()`: `let _a = Guard::new("a", &log); let _ = Guard::new("b", &log); let _c = Guard::new("c", &log); log.borrow_mut().push("end of block");`

<details>
<summary>Hint</summary>

Two rules from section 3: `let _ =` with a fresh value drops it at the semicolon, and named locals drop in reverse order at the end of the block.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::cell::RefCell;

pub struct Guard<'a> {
    name: &'static str,
    log: &'a RefCell<Vec<&'static str>>,
}

impl<'a> Guard<'a> {
    pub fn new(name: &'static str, log: &'a RefCell<Vec<&'static str>>) -> Self {
        Guard { name, log }
    }
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.name);
    }
}

/// The prediction for the block in the README:
/// `b` is bound to `_`, so it drops at its own statement; the marker goes in next;
/// then the named locals drop in reverse declaration order, `c` before `a`.
pub fn predicted_log() -> Vec<&'static str> {
    vec!["b", "end of block", "c", "a"]
}
```

▶ Checked by `cargo test -p advanced-05-smart-pointers --features solutions`: this is module `ex1_drop_log` in [src/solutions.rs](src/solutions.rs).

`b` is bound to `_`, so it drops at its own statement. The marker goes in next, and then the named locals drop in reverse declaration order: `c` before `a`.

</details>

### 2. A Box-based stack with an iterator [Level 2]

Build `Stack<T>` as a singly linked list of `Option<Box<Node<T>>>` with `push`, `pop`, `peek`, `len`, `is_empty` and `iter` (yielding `&T` from the top down). Make sure dropping a stack of a million elements does not overflow the stack.

<details>
<summary>Hint</summary>

`Option::take` lets you detach the head while you still hold `&mut self`. `*boxed` moves the node out of its box. `Option<Box<Node>>::as_deref()` gives you `Option<&Node>` for the iterator. For the drop, unlink nodes in a `while let` loop so that each node is dropped with its `next` already empty.

</details>

<details>
<summary>Show solution</summary>

```rust
struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
}

pub struct Stack<T> {
    head: Option<Box<Node<T>>>,
    len: usize,
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Stack { head: None, len: 0 }
    }

    pub fn push(&mut self, value: T) {
        let old = self.head.take();
        self.head = Some(Box::new(Node { value, next: old }));
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|boxed| {
            let node = *boxed; // move the Node out of its Box
            self.head = node.next;
            self.len -= 1;
            node.value
        })
    }

    pub fn peek(&self) -> Option<&T> {
        self.head.as_deref().map(|n| &n.value)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    /// Iterates from the top of the stack to the bottom.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            next: self.head.as_deref(),
        }
    }
}

pub struct Iter<'a, T> {
    next: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.next.map(|node| {
            self.next = node.next.as_deref();
            &node.value
        })
    }
}

impl<T> Drop for Stack<T> {
    // Iterative drop: the default recursive drop of a long chain of
    // Boxes would recurse once per node and can overflow the stack.
    fn drop(&mut self) {
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
        }
    }
}
```

▶ Checked by `cargo test -p advanced-05-smart-pointers --features solutions`: this is module `ex2_stack` in [src/solutions.rs](src/solutions.rs).

`pop` uses `Box`'s move-out power to take the whole node apart. The custom `Drop` matters: the compiler-generated drop recurses once per node, and in an unoptimized build (rustc 1.97, x86_64 Linux) dropping a million-node list that way overflows the main thread's stack.

</details>

### 3. A tree that can walk to its root [Level 3]

Model a tree whose nodes are `Rc<RefCell<Node>>`, with `children: Vec<Rc<RefCell<Node>>>` and `parent: Weak<RefCell<Node>>`. Write `new_node`, `add_child` and `path_to_root`, which returns the names from a node up to the root. Then show that dropping the root's last strong handle really frees it (the test `dropping_the_root_frees_it` checks this).

<details>
<summary>Hint</summary>

Set the child's `parent` with `Rc::downgrade(parent)` before pushing it into the parent's children. To walk up, loop on `parent.upgrade()`, and keep each `borrow()` inside a single statement so no guard outlives the step.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub struct Node {
    pub name: String,
    pub parent: Weak<RefCell<Node>>,
    pub children: Vec<Rc<RefCell<Node>>>,
}

pub fn new_node(name: &str) -> Rc<RefCell<Node>> {
    Rc::new(RefCell::new(Node {
        name: name.to_string(),
        parent: Weak::new(),
        children: vec![],
    }))
}

pub fn add_child(parent: &Rc<RefCell<Node>>, child: Rc<RefCell<Node>>) {
    child.borrow_mut().parent = Rc::downgrade(parent);
    parent.borrow_mut().children.push(child);
}

/// The names from `node` up to the root, `node` first.
pub fn path_to_root(node: &Rc<RefCell<Node>>) -> Vec<String> {
    let mut path = vec![node.borrow().name.clone()];
    let mut cur = node.borrow().parent.upgrade();
    while let Some(n) = cur {
        path.push(n.borrow().name.clone());
        cur = n.borrow().parent.upgrade();
    }
    path
}
```

▶ Checked by `cargo test -p advanced-05-smart-pointers --features solutions`: this is module `ex3_tree` in [src/solutions.rs](src/solutions.rs).

Strong edges point only downward, so the root's strong count is exactly the handles you hold. Once you drop the root, its `Weak` upgrades to `None`, which proves there was no cycle keeping it alive.

</details>

### 4. Memoization behind &self [Level 4]

Write a `Fib` with `get(&self, n: u64) -> u64` that caches results in a `RefCell<HashMap<u64, u64>>` and counts actual computations in a `Cell<u32>`, exposed by `computed()`. Each `n` must be computed at most once. Watch out: the obvious one-liner `*self.cache.borrow_mut().entry(n).or_insert_with(|| self.get(n - 1) + self.get(n - 2))` compiles, then panics with `RefCell already borrowed`.

<details>
<summary>Hint</summary>

The `RefMut` from `borrow_mut()` is alive while `or_insert_with` runs your closure, and the closure recurses into `get`. Split the work: a short shared borrow to look up, no borrow during the recursive calls, and a short mutable borrow to insert.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

pub struct Fib {
    cache: RefCell<HashMap<u64, u64>>,
    computed: Cell<u32>,
}

impl Default for Fib {
    fn default() -> Self {
        Self::new()
    }
}

impl Fib {
    pub fn new() -> Self {
        Fib {
            cache: RefCell::new(HashMap::new()),
            computed: Cell::new(0),
        }
    }

    /// How many values have actually been computed (cache misses for `n >= 2`).
    pub fn computed(&self) -> u32 {
        self.computed.get()
    }

    pub fn get(&self, n: u64) -> u64 {
        if n < 2 {
            return n;
        }
        // Short shared borrow: the Ref is dropped at the end of the `if let`.
        if let Some(&v) = self.cache.borrow().get(&n) {
            return v;
        }
        // No borrow is held across the recursive calls.
        let v = self.get(n - 1) + self.get(n - 2);
        self.computed.set(self.computed.get() + 1);
        self.cache.borrow_mut().insert(n, v);
        v
    }
}
```

▶ Checked by `cargo test -p advanced-05-smart-pointers --features solutions`: this is module `ex4_memo` in [src/solutions.rs](src/solutions.rs).

No guard is held across a recursive call, so the runtime borrow flag never sees a conflict. The `if let` keeps its `Ref` only for its body, which just returns. Values 2 through 90 are each computed once (89 computations), and the second `get(90)` is a pure cache hit.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **Box:** one owner, heap storage. `*b` can move out (unique to `Box`). Unsized contents make it a 16 byte fat pointer. `Option<Box<T>>` costs nothing extra.
- **Deref:** coercion happens only where the target type is known: arguments, annotated lets, receivers. Not through operators or generic parameters. Implement it for pointer-like types only.
- **Drop:** locals in reverse, fields in declaration order after the outer `drop`, temporaries at the end of the statement. `let _ = value` drops now, `let _ = place` does nothing. `mem::drop` to end early, `mem::forget` and `ManuallyDrop` to skip.
- **Rc and Weak:** counted sharing on one thread, read-only. Cycles leak, so make back edges `Weak`. `try_unwrap`, `make_mut` and `get_mut` depend on the counts.
- **Cell:** move values in and out, never borrow. Zero overhead, `!Sync`.
- **RefCell:** runtime borrow flag. Panics with `RefCell already borrowed` or `RefCell already mutably borrowed`. Keep guards short and never hold one across a callback.
- **Once and lazy:** `OnceCell` and `LazyCell` locally, `OnceLock` and `LazyLock` for statics.
- **Cow:** borrow by default, allocate only when you modify.

| Type | Size on a 64-bit target (from `size_of`) | Checked |
|---|---|---|
| `Box<i32>`, `Rc<i32>`, `Weak<i32>` | 8 (also 8 inside `Option` for `Box` and `Rc`) | compile time |
| `Box<[i32]>`, `Box<str>`, `Box<dyn Debug>` | 16 | compile time |
| `Cell<i32>` | 4, same as `i32` | compile time (`Copy` bound for `get`) |
| `RefCell<i32>` | 16: borrow flag plus value | run time, panics |
| `OnceCell<i32>` | 8, like `Option<i32>` | run time (`set` returns `Err`) |
| `Cow<'_, str>` | 24, same as `String` | compile time |

▶ Run: `cargo run -p advanced-05-smart-pointers --example s10_sizes`

**Quiz:** Final check. What does this print?

```rust
let shared = Rc::new(RefCell::new(vec![1]));
let a = Rc::clone(&shared);
a.borrow_mut().push(2);
println!("{} {:?}", Rc::strong_count(&shared), shared.borrow());
```

- **A.** `2 [1, 2]`
- **B.** It fails with `` error[E0596]: cannot borrow data in an `Rc` as mutable ``.
- **C.** `1 [1, 2]`

<details>
<summary>Answer</summary>

**A.** `2 [1, 2]`

Right. `borrow_mut` takes `&self`, so it works through the `Rc`'s shared `Deref`; no `DerefMut` on `Rc` is needed. `shared` and `a` are two strong owners of the same allocation, and the `RefMut` temporary is dropped at the end of its statement, so the later `borrow()` succeeds.

▶ Run: `cargo run -p advanced-05-smart-pointers --example quiz_s10_rc_refcell`

</details>

---

Further reading: [The Book, chapter 15: Smart pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html) · [std::cell module docs](https://doc.rust-lang.org/std/cell/index.html) · [std::rc module docs](https://doc.rust-lang.org/std/rc/index.html) · [std::ops::Deref](https://doc.rust-lang.org/std/ops/trait.Deref.html) · [Reference: Destructors](https://doc.rust-lang.org/reference/destructors.html) · [Nomicon: Destructors](https://doc.rust-lang.org/nomicon/destructors.html) · [std::borrow::Cow](https://doc.rust-lang.org/std/borrow/enum.Cow.html) · [Error index: E0072](https://doc.rust-lang.org/error_codes/E0072.html)

[Back to the Advanced Rust overview](../README.md)

[Next: Fearless concurrency](../06-concurrency/README.md)
