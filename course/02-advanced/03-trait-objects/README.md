*Advanced Rust · Deep dive 3 of 12*

# Trait objects and dynamic dispatch

What `dyn Trait` really is: a fat pointer, a vtable, a set of compiler rules about which traits can be erased, and the lifetime and auto trait defaults that come with it. Every code block below is checked with rustc 1.97 on the 2024 edition by this repository's checker; you can also paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This directory is the Cargo package `advanced-03-trait-objects`.

- Every runnable block is a program in [`examples/`](examples/). The line under the block gives the command, for example `cargo run -p advanced-03-trait-objects --example s01_heterogeneous_vec`.
- Every block that is meant to fail is in [`snippets/`](snippets/), with the error it must produce on its first lines. Try `rustc --edition 2024 snippets/<name>.rs` to see the full message.
- Quiz answers link to the program that proves them, inside the Answer block.
- The exercises in section 9 live in [`src/exercises.rs`](src/exercises.rs): `cargo test -p advanced-03-trait-objects` runs the tests in [`tests/exercises.rs`](tests/exercises.rs) against your code, and `cargo test -p advanced-03-trait-objects --features solutions` runs them against [`src/solutions.rs`](src/solutions.rs).
- `cargo xtask check course/02-advanced/03-trait-objects` checks everything at once.

**Sections:** [1 · Static vs dynamic](#s1) · [2 · Fat pointers](#s2) · [3 · Vtables](#s3) · [4 · Dyn compatibility](#s4) · [5 · impl vs Box dyn](#s5) · [6 · Lifetimes and auto traits](#s6) · [7 · Upcasting and Any](#s7) · [8 · Error objects](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## Static and dynamic dispatch

In the [traits and generics deep dive](../02-traits-generics/README.md) you saw that a generic function is monomorphized: the compiler stamps out one copy per concrete type, and every call is a direct call it can inline. A trait object takes the opposite trade. There is one copy of the function, and each trait method call is an indirect call through a table of function pointers chosen at run time.

Here is the same function written three ways.

```rust
use std::fmt::Display;

// 1. Generic: one copy per concrete T (monomorphized)
fn show_generic<T: Display>(x: &T) -> String {
    format!("[{x}]")
}

// 2. impl Trait in argument position: sugar for the same generic
fn show_impl(x: &impl Display) -> String {
    format!("[{x}]")
}

// 3. Trait object: one copy, calls go through the vtable
fn show_dyn(x: &dyn Display) -> String {
    format!("[{x}]")
}

fn main() {
    assert_eq!(show_generic(&1), "[1]");
    assert_eq!(show_impl(&"a"), "[a]");
    assert_eq!(show_dyn(&2.5), "[2.5]");
    // turbofish works on the generic version only
    assert_eq!(show_generic::<u8>(&7), "[7]");
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s01_three_ways_to_dispatch`

The first two are the same thing. Argument-position `impl Trait` is sugar for an anonymous generic parameter, so it is also monomorphized. The one visible difference is that the anonymous parameter cannot be named, so callers cannot use a turbofish on it (you will predict the error in section 5).

The third is different in kind. `&dyn Display` is a concrete type. `show_dyn` is compiled once, and the caller converts `&f64` into `&dyn Display` by an *unsizing coercion* that pairs the data pointer with a pointer to the vtable for `f64` as `Display`.

### What each choice costs

- **Generics:** direct calls that the optimizer can inline and specialize, paid for with code size and compile time (one copy per type), and with a type parameter that spreads to every caller and every struct that stores the value.
- **Trait objects:** one copy of the code and a single concrete type, paid for with an indirect call per method. Because the target is only known at run time, the optimizer generally cannot inline through the vtable; it can devirtualize only when it can prove the concrete type. You also usually pay a heap allocation, since the value must live behind a pointer.

The headline feature that only dynamic dispatch gives you is a heterogeneous collection: values of different concrete types behind one element type.

```rust
trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> &'static str;
}

struct Circle { r: f64 }
struct Square { side: f64 }

impl Shape for Circle {
    fn area(&self) -> f64 { 3.0 * self.r * self.r } // pi is 3 today
    fn name(&self) -> &'static str { "circle" }
}
impl Shape for Square {
    fn area(&self) -> f64 { self.side * self.side }
    fn name(&self) -> &'static str { "square" }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { r: 1.0 }),
        Box::new(Square { side: 2.0 }),
    ];
    let total: f64 = shapes.iter().map(|s| s.area()).sum();
    for s in &shapes {
        println!("{} {}", s.name(), s.area());
    }
    println!("total {total}");
    assert_eq!(total, 7.0);
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s01_heterogeneous_vec`

That prints `circle 3`, `square 4` and `total 7`. Each `Box::new(Circle { .. })` is a `Box<Circle>` that coerces to `Box<dyn Shape>` because the `vec!` element type is known from the annotation.

**Quiz:** This version uses `impl Shape` instead. What happens?

```rust
trait Shape { fn area(&self) -> f64; }
struct Circle { r: f64 }
struct Square { side: f64 }
impl Shape for Circle { fn area(&self) -> f64 { 3.0 * self.r * self.r } }
impl Shape for Square { fn area(&self) -> f64 { self.side * self.side } }

fn total(shapes: &[impl Shape]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    let v = vec![Circle { r: 1.0 }, Square { side: 2.0 }];
    println!("{}", total(&v));
}
```

- **A.** It prints `7`: each element is dispatched to its own `area`.
- **B.** It fails with E0308 mismatched types at `Square { side: 2.0 }`.
- **C.** It fails with E0038 because `Shape` is not dyn compatible.

<details>
<summary>Answer</summary>

**B.** It fails with E0308 mismatched types at `Square { side: 2.0 }`.

Right. The error is "expected `Circle`, found `Square`". A slice has one element type, and `impl Shape` means one concrete type chosen by the caller. The function is fine; the `vec!` can never be built. Mixing types needs `Vec<Box<dyn Shape>>` or an enum.

▶ Must fail with E0308: [snippets/quiz_s01_impl_slice_one_type.rs](snippets/quiz_s01_impl_slice_one_type.rs)

</details>

### Pitfalls

- Reaching for `Box<dyn Trait>` by reflex in hot loops. If the set of types is known at compile time, generics or an enum keep calls direct.
- Assuming `impl Trait` in argument position is dynamic. It is a generic parameter in disguise and is monomorphized like one.
- Forgetting the coercion needs a known target type. `vec![Box::new(a), Box::new(b)]` without an annotation infers `Box<A>` from the first element and rejects the second.

<a id="s2"></a>

## Unsized types and fat pointers

`dyn Trait` on its own is a type, but an *unsized* one: values of many different sizes all have type `dyn Shape`. Like `[T]` and `str`, it is a dynamically sized type (DST), so it can only be used behind a pointer, and that pointer carries extra metadata. For slices and `str` the metadata is a length. For trait objects it is a pointer to the vtable.

```rust
use std::fmt::Debug;
use std::mem::size_of;
use std::rc::Rc;

fn main() {
    assert_eq!(size_of::<&u64>(), 8);                  // thin: just an address
    assert_eq!(size_of::<&dyn Debug>(), 16);           // address + vtable pointer
    assert_eq!(size_of::<Box<dyn Debug>>(), 16);       // same for Box
    assert_eq!(size_of::<Rc<dyn Debug>>(), 16);        // and for Rc
    assert_eq!(size_of::<*const dyn Debug>(), 16);     // and raw pointers
    assert_eq!(size_of::<&[u64]>(), 16);               // address + length
    assert_eq!(size_of::<&str>(), 16);                 // address + length
    assert_eq!(size_of::<Option<Box<dyn Debug>>>(), 16); // niche: null means None
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s02_fat_pointer_sizes`

All of these assertions pass on a 64-bit target. Every pointer to a DST is two words, whichever smart pointer wraps it. `Option<Box<dyn Debug>>` stays at 16 bytes because the data pointer can never be null, so `None` uses that niche.

**Quiz:** On a 64-bit target, what does this print?

```rust
use std::fmt::Debug;
use std::mem::size_of;

fn main() {
    println!("{}", size_of::<&dyn Debug>());
}
```

- **A.** `16`
- **B.** `8`
- **C.** `24`

<details>
<summary>Answer</summary>

**A.** `16`

Right. A reference to a trait object is a fat pointer: one word for the data address and one for the vtable address.

▶ Run: `cargo run -p advanced-03-trait-objects --example quiz_s02_size_of_dyn_ref`

</details>

**Quiz:** And this one?

```rust
use std::fmt::Debug;
use std::mem::size_of;

fn main() {
    println!("{}", size_of::<Box<Box<dyn Debug>>>());
}
```

- **A.** `16`
- **B.** `24`
- **C.** `8`

<details>
<summary>Answer</summary>

**C.** `8`

Right. The outer box points at a `Box<dyn Debug>`, which is a sized 16-byte value, so the outer pointer is thin. Double boxing is a real trick for squeezing a trait object into one word (for example to pass it through a `*mut c_void` in FFI), at the cost of a second allocation and indirection.

▶ Run: `cargo run -p advanced-03-trait-objects --example quiz_s02_box_box_is_thin`

</details>

### No bare dyn values

Because the size is not known at compile time, you cannot hold a `dyn Trait` by value in a local, a parameter or a return type.

```rust
use std::fmt::Debug;
fn main() {
    let b: Box<dyn Debug> = Box::new(5);
    let x: dyn Debug = *b;
}
```

▶ Must fail with E0277: [snippets/s02_no_bare_dyn_values.rs](snippets/s02_no_bare_dyn_values.rs)

```text
error[E0277]: the size for values of type `dyn Debug` cannot be known at compilation time
  = help: the trait `Sized` is not implemented for `dyn Debug`
  = note: all local variables must have a statically known size
```

### The implicit Sized bound and ?Sized

Every type parameter has an implicit `T: Sized` bound. Pass a `&dyn Debug` to `fn describe<T: Debug>(x: &T)` and rustc reports the same E0277, pointing at "an implicit `Sized` bound in `describe`" and suggesting `?Sized`. Relaxing the bound lets `T` be a DST, as long as you only touch it through a pointer.

```rust
use std::fmt::Debug;

// Without ?Sized, T: Sized is implied and dyn Debug or str would be rejected.
fn describe<T: Debug + ?Sized>(x: &T) -> String {
    format!("{x:?} ({} bytes)", std::mem::size_of_val(x))
}

fn main() {
    let d: &dyn Debug = &[1u8, 2, 3];
    println!("{}", describe(d));
    println!("{}", describe("hi"));
    println!("{}", describe(&10u16));
    assert_eq!(describe(d), "[1, 2, 3] (3 bytes)");
    assert_eq!(describe("hi"), "\"hi\" (2 bytes)");
    assert_eq!(describe(&10u16), "10 (2 bytes)");
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s02_maybe_sized_bound`

`size_of_val` takes `&T` with `T: ?Sized`, which is how it can report 3 bytes for a `&dyn Debug` pointing at `[u8; 3]`. The next section shows where it gets that number.

### Pitfalls

- Writing a generic helper meant to accept `&dyn Trait` or `&str` and forgetting `?Sized`. Every blanket impl over references (`impl<T: Trait + ?Sized> Trait for &T`) needs it too.
- Assuming `size_of::<Box<dyn Trait>>()` is one word. It is two; only `Box<Box<dyn Trait>>` is one.
- Confusing `size_of` (the static size of the pointer type) with `size_of_val` (the dynamic size of the pointee).

<a id="s3"></a>

## Inside the vtable

A vtable is a static, read-only table the compiler emits for a (concrete type, trait) pair when it sees a coercion from that type to that trait object. Its exact layout is an implementation detail with no stability guarantee, but on current rustc it looks like this:

```text
vtable for (Circle, Shape)
  [0] drop_in_place::<Circle>   drop glue (may be a no-op)
  [1] size_of::<Circle>()        in bytes
  [2] align_of::<Circle>()
  [3] <Circle as Shape>::area    methods follow, in declaration order
  [4] <Circle as Shape>::name
```

An unsafe peek at the raw vtable words on rustc 1.97, x86\_64, matches this picture: slot 1 held the size, slot 2 the alignment, and slots 3 and 4 the two methods in the order the trait declared them. Do not write code that depends on it.

The three header entries are what make generic operations on a `dyn` possible. `size_of_val` and `align_of_val` read slots 1 and 2, and dropping a `Box<dyn Trait>` calls slot 0 and then deallocates with the size and alignment from slots 1 and 2.

```rust
use std::fmt::Debug;
use std::mem::{align_of_val, size_of_val};

#[derive(Debug)]
struct Big { _a: [u64; 4], _b: u8 }

fn main() {
    let items: Vec<Box<dyn Debug>> = vec![
        Box::new(1u8),
        Box::new([0u16; 3]),
        Box::new(Big { _a: [0; 4], _b: 0 }),
        Box::new(String::from("hi")),
    ];
    for it in &items {
        // size and align are read from the vtable at run time
        println!("size {:>2} align {}", size_of_val(&**it), align_of_val(&**it));
    }
    let got: Vec<(usize, usize)> = items
        .iter()
        .map(|it| (size_of_val(&**it), align_of_val(&**it)))
        .collect();
    assert_eq!(got, vec![(1, 1), (6, 2), (40, 8), (24, 8)]);
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s03_size_align_from_vtable`

That prints sizes 1, 6, 40 and 24 with alignments 1, 2, 8 and 8, all read at run time through the same pointer type. Note the `&**it`: `it` is a `&Box<dyn Debug>`, and you want the size of the pointee, not of the box.

### Drop glue is always there

The trait does not need a `drop` method for destructors to run. Every vtable carries drop glue, which is why a `Vec<Box<dyn Named>>` drops each element with its own concrete destructor.

```rust
use std::cell::RefCell;

thread_local! { static LOG: RefCell<Vec<&'static str>> = RefCell::new(Vec::new()); }

trait Named { fn name(&self) -> &'static str; }

struct A;
struct B;
impl Drop for A { fn drop(&mut self) { LOG.with(|l| l.borrow_mut().push("drop A")); } }
impl Drop for B { fn drop(&mut self) { LOG.with(|l| l.borrow_mut().push("drop B")); } }
impl Named for A { fn name(&self) -> &'static str { "A" } }
impl Named for B { fn name(&self) -> &'static str { "B" } }

fn main() {
    {
        let v: Vec<Box<dyn Named>> = vec![Box::new(A), Box::new(B)];
        assert_eq!(v[0].name(), "A");
        // Named has no drop method, but the vtable still carries drop glue
    }
    let log = LOG.with(|l| l.borrow().clone());
    println!("{log:?}");
    assert_eq!(log, vec!["drop A", "drop B"]);
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s03_drop_glue`

**Quiz:** On a 64-bit target, what does this print?

```rust
use std::fmt::Debug;
use std::mem::size_of_val;

fn main() {
    let b: Box<dyn Debug> = Box::new([0u8; 3]);
    println!("{} {}", size_of_val(&b), size_of_val(&*b));
}
```

- **A.** `8 3`
- **B.** `16 3`
- **C.** `16 16`

<details>
<summary>Answer</summary>

**B.** `16 3`

Right. `&b` is a `&Box<dyn Debug>`, whose pointee (the box) is a sized 16-byte fat pointer. `&*b` is a `&dyn Debug`, whose size comes from the vtable entry for `[u8; 3]`.

▶ Run: `cargo run -p advanced-03-trait-objects --example quiz_s03_size_of_val_box`

</details>

### Identity and vtable pointers

Conceptually there is one vtable per (type, trait) pair, but the compiler does not promise that. The std docs for `ptr::eq` warn that vtables can be duplicated across codegen units and identical ones merged, so comparing two `*const dyn Trait` with `==` compares the metadata too and can give surprising answers. rustc 1.97 warns on such a comparison with "ambiguous wide pointer comparison, the comparison includes metadata which may not be expected". When you mean "same object", compare addresses only:

```rust
use std::fmt::Debug;

fn main() {
    let x = 5u32;
    let a: &dyn Debug = &x;
    let b: &dyn Debug = &x;
    assert!(std::ptr::addr_eq(a, b)); // compares addresses only, ignores the vtable
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s03_addr_eq`

> `std::ptr::metadata` and `DynMetadata`, the typed way to pull a vtable out of a fat pointer, exist but are still unstable on 1.97: using them on stable fails with E0658 "use of unstable library feature `ptr\_metadata`".

### Pitfalls

- Calling `size_of_val(&boxed)` and getting 16. Deref first: `size_of_val(&*boxed)`.
- Using fat pointer equality to test object identity. Use `std::ptr::addr_eq`, or cast to a thin pointer first.
- Transmuting fat pointers to read vtables in real code. The layout is unspecified and can change between compiler versions.

<a id="s4"></a>

## Dyn compatibility

Not every trait can become a `dyn`. The Reference used to call this "object safety"; it is now called *dyn compatibility*, and that is how rustc 1.97 words error E0038. The underlying question is always the same: can the compiler build one vtable whose entries work for every implementing type, called through a pointer whose concrete type has been erased?

```rust
trait Visitor {
    fn visit<T: std::fmt::Debug>(&self, item: T);
}
fn run(v: &dyn Visitor) {}
```

▶ Must fail with E0038: [snippets/s04_generic_method_not_dyn_compatible.rs](snippets/s04_generic_method_not_dyn_compatible.rs)

```text
error[E0038]: the trait `Visitor` is not dyn compatible
note: for a trait to be dyn compatible it needs to allow building a vtable
2 |     fn visit<T: std::fmt::Debug>(&self, item: T);
  |        ^^^^^ ...because method `visit` has generic type parameters
```

A generic method would need one vtable slot per possible `T`, which is unbounded. Each rule below has the same flavour. The "because" text in the last column is what rustc 1.97 prints in the E0038 note.

| Trait contains | Why no vtable entry works | rustc says "...because" |
|---|---|---|
| `fn visit<T>(&self, t: T)` | unbounded set of instantiations | method `visit` has generic type parameters |
| `fn duplicate(&self) -> Self` | caller cannot know the size of the result | method `duplicate` references the `Self` type in its return type |
| `fn merge(&self, other: Self)` | caller cannot produce a value of the erased type | method `merge` references the `Self` type in this parameter |
| `fn create() -> u32` | no receiver, so nothing to find the vtable from | associated function `create` has no `self` parameter |
| `const MAX: u32;` | constants are not stored in vtables | it contains associated const `MAX` |
| `trait Shape: Clone` or `: Sized` | `dyn Shape` is never `Sized` | it requires `Self: Sized` |
| `fn items(&self) -> impl Iterator<Item = u32>` | the hidden return type differs per impl | method `items` references an `impl Trait` type in its return type |

`async fn` in a trait is blocked for the same reason, since it desugars to a method returning `impl Future`; rustc words that one as "...because method `fetch` is `async`". Associated types are fine, but a trait object must name them: `&mut dyn Iterator` alone is E0191 "the value of the associated type `Item` in `Iterator` must be specified", and `&mut dyn Iterator<Item = u32>` works.

**Quiz:** What does rustc say about this?

```rust
trait Visitor {
    fn visit<T: std::fmt::Debug>(&self, item: T);
}

fn run(v: &dyn Visitor) {
    v.visit(1);
}
```

- **A.** E0038: `Visitor` is not dyn compatible, because `visit` has generic type parameters.
- **B.** It compiles; `visit::<i32>` is monomorphized at the call site.
- **C.** It compiles, but `v.visit(1)` is rejected because it is generic.

<details>
<summary>Answer</summary>

**A.** E0038: `Visitor` is not dyn compatible, because `visit` has generic type parameters.

Right. The error fires on the type `&dyn Visitor` itself, before any call is considered. A generic method cannot have a vtable slot, so the whole trait is not dyn compatible unless the method opts out.

▶ Must fail with E0038: [snippets/quiz_s04_visitor_generic_method.rs](snippets/quiz_s04_visitor_generic_method.rs)

</details>

### The where Self: Sized escape hatch

A method with a `where Self: Sized` bound is left out of the vtable, and the dyn compatibility rules ignore it. Since `dyn Visitor` is never `Sized`, such methods are simply unavailable on trait objects, while concrete types keep them.

```rust
use std::fmt::Debug;

trait Visitor {
    fn name(&self) -> String;

    // Opted out of the vtable: callable on concrete types only.
    fn visit<T: Debug>(&self, item: T) -> String
    where
        Self: Sized,
    {
        format!("{} saw {item:?}", self.name())
    }

    fn duplicate(&self) -> Self
    where
        Self: Sized;

    fn new_default() -> Self
    where
        Self: Sized;
}

#[derive(Clone)]
struct Printer;
impl Visitor for Printer {
    fn name(&self) -> String { "printer".into() }
    fn duplicate(&self) -> Self { self.clone() }
    fn new_default() -> Self { Printer }
}

fn main() {
    let p = Printer::new_default();
    assert_eq!(p.visit(5), "printer saw 5");
    let _p2 = p.duplicate();
    let d: &dyn Visitor = &p;
    assert_eq!(d.name(), "printer");
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s04_where_self_sized`

This is how std keeps `Iterator` dyn compatible despite dozens of generic adapters: `map`, `filter` and `collect` all carry `where Self: Sized`. (They still work on a `Box<dyn Iterator>` because `Box<I>` itself implements `Iterator` and is sized.)

**Quiz:** Same opt-out, but now we call it through the trait object. What happens?

```rust
use std::fmt::Debug;
trait Visitor {
    fn name(&self) -> String;
    fn visit<T: Debug>(&self, item: T) -> String where Self: Sized {
        format!("{} saw {item:?}", self.name())
    }
}
struct Printer;
impl Visitor for Printer { fn name(&self) -> String { "printer".into() } }
fn main() {
    let d: &dyn Visitor = &Printer;
    d.visit(5);
}
```

- **A.** It compiles and would print `printer saw 5`.
- **B.** E0038 on `&dyn Visitor`.
- **C.** An error at the call: the `visit` method cannot be invoked on a trait object.

<details>
<summary>Answer</summary>

**C.** An error at the call: the `visit` method cannot be invoked on a trait object.

Right. The trait is dyn compatible, so `&dyn Visitor` is fine. The call is rejected with "the `visit` method cannot be invoked on a trait object", and rustc points at the `Sized` requirement. Note this error has no error code.

▶ Must fail to compile: [snippets/quiz_s04_sized_method_on_dyn.rs](snippets/quiz_s04_sized_method_on_dyn.rs)

</details>

### Receivers that are allowed

Dispatchable methods may take `&self`, `&mut self`, `self: Box<Self>`, `self: Rc<Self>`, `self: Arc<Self>` or `Pin` around one of those, such as `self: Pin<&mut Self>`. All of these compile as one dyn compatible trait:

```rust
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;

trait Job {
    fn by_ref(&self) -> u32;
    fn by_mut(&mut self) -> u32;
    fn by_box(self: Box<Self>) -> u32;
    fn by_rc(self: Rc<Self>) -> u32;
    fn by_arc(self: Arc<Self>) -> u32;
    fn by_pin(self: Pin<&mut Self>) -> u32;
    fn by_pin_box(self: Pin<Box<Self>>) -> u32;
}

fn _uses_dyn(_j: &dyn Job) {} // proves the trait is dyn compatible
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s04_allowed_receivers`

Plain `self` by value is also allowed in the declaration, but calling it on a `Box<dyn Consume>` fails with E0161 "cannot move a value of type `dyn Consume`". Use `self: Box<Self>` instead; that is the shape of `FnOnce` for boxed closures.

### Clone and the clone\_box pattern

**Quiz:** What happens here?

```rust
#[derive(Clone)]
struct Circle;

trait Shape: Clone {
    fn area(&self) -> f64;
}
impl Shape for Circle {
    fn area(&self) -> f64 { 3.0 }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Circle)];
    let _copy = shapes.clone();
}
```

- **A.** It compiles: `Shape: Clone` makes `Box<dyn Shape>` cloneable.
- **B.** E0038: `Shape` is not dyn compatible, because it requires `Self: Sized`.

<details>
<summary>Answer</summary>

**B.** E0038: `Shape` is not dyn compatible, because it requires `Self: Sized`.

Right. `Clone: Sized`, because `clone` returns `Self` by value. Making it a supertrait forces `Self: Sized` onto `Shape`, which no `dyn Shape` can satisfy.

▶ Must fail with E0038: [snippets/quiz_s04_clone_supertrait.rs](snippets/quiz_s04_clone_supertrait.rs)

</details>

The fix is to move cloning into a method that returns a box, supply it with a blanket impl, and implement `Clone` for the box by hand:

```rust
trait Shape: ShapeClone {
    fn area(&self) -> f64;
}

// Helper supertrait with a blanket impl: every Clone shape gets clone_box for free.
trait ShapeClone {
    fn clone_box(&self) -> Box<dyn Shape>;
}
impl<T: Shape + Clone + 'static> ShapeClone for T {
    fn clone_box(&self) -> Box<dyn Shape> {
        Box::new(self.clone())
    }
}
impl Clone for Box<dyn Shape> {
    fn clone(&self) -> Self {
        // (**self) names the dyn Shape explicitly, so the call goes through the vtable
        (**self).clone_box()
    }
}

#[derive(Clone)]
struct Circle { r: f64 }
impl Shape for Circle { fn area(&self) -> f64 { 3.0 * self.r * self.r } }

fn main() {
    let a: Box<dyn Shape> = Box::new(Circle { r: 2.0 });
    let b = a.clone();
    assert_eq!(b.area(), 12.0);
    let v: Vec<Box<dyn Shape>> = vec![a, b];
    let w = v.clone();
    assert_eq!(w.len(), 2);
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s04_clone_box`

The helper trait `ShapeClone` is dyn compatible (it returns `Box<dyn Shape>`, not `Self`), and the blanket impl means implementors only write `#[derive(Clone)]`. The `'static` bound is needed because a bare `Box<dyn Shape>` means `Box<dyn Shape + 'static>` (section 6). The `dyn-clone` crate packages the same idea as a macro.

### Pitfalls

- Adding one generic convenience method to a published trait and silently breaking every downstream `dyn` user. Add `where Self: Sized` to it, or put it in an extension trait with a blanket impl.
- Putting `Clone`, `Default`, `PartialEq` or `Hash` as supertraits of a trait you intend to use as `dyn`. Each one mentions `Self` by value or requires `Sized`.
- Implementing `Clone for Box<dyn Trait>` with a call that resolves back to itself. Name the trait object explicitly with `(**self).clone_box()`.

<a id="s5"></a>

## impl Trait or Box<dyn Trait>

Return-position `impl Trait` is an opaque type: one concrete type, chosen by the function body, hidden from the caller. It costs nothing at run time and can name types you cannot write, like closures and iterator chains. The "one" is the catch.

```rust
use std::fmt::Display;

fn label(verbose: bool) -> impl Display {
    if verbose {
        String::from("a long label")
    } else {
        42
    }
}
fn main() { println!("{}", label(true)); }
```

▶ Must fail with E0308: [snippets/s05_impl_trait_two_types.rs](snippets/s05_impl_trait_two_types.rs)

```text
error[E0308]: `if` and `else` have incompatible types
help: you could change the return type to be a boxed trait object
```

With an early `return` instead of `if`/`else`, the error is still E0308 but worded "mismatched types", with the note "expected a single type implementing `Display` because of return type". In both cases rustc suggests the fix.

**Quiz:** Here is the boxed version. What happens?

```rust
use std::fmt::Display;

fn label(verbose: bool) -> Box<dyn Display> {
    if verbose {
        Box::new(String::from("a long label"))
    } else {
        Box::new(42)
    }
}

fn main() {
    println!("{} / {}", label(true), label(false));
}
```

- **A.** E0308: `if` and `else` have incompatible types (`Box<String>` vs `Box<i32>`).
- **B.** E0277: `dyn Display` is not `Sized`.
- **C.** It compiles and prints `a long label / 42`.

<details>
<summary>Answer</summary>

**C.** It compiles and prints `a long label / 42`.

Right. The return type is an expectation that flows into both branches, so each `Box::new(..)` is coerced to `Box<dyn Display>` on its own before the branches are unified.

▶ Run: `cargo run -p advanced-03-trait-objects --example quiz_s05_boxed_return`

</details>

When the set of types is closed, an enum is often better than a box: no allocation, no vtable, and the caller can match on it.

```rust
use std::fmt;

enum Label {
    Text(String),
    Code(u32),
}

impl fmt::Display for Label {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Label::Text(s) => write!(f, "{s}"),
            Label::Code(n) => write!(f, "{n}"),
        }
    }
}

fn label(verbose: bool) -> Label {
    if verbose { Label::Text("a long label".into()) } else { Label::Code(42) }
}

fn main() {
    assert_eq!(label(true).to_string(), "a long label");
    assert_eq!(label(false).to_string(), "42");
    assert_eq!(std::mem::size_of::<Label>(), 24);
    println!("{}", std::mem::size_of::<Label>());
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s05_enum_instead_of_box`

On a 64-bit target `Label` is 24 bytes, the same as the `String` inside it (the discriminant fits in a niche).

### impl Trait still wins for a single type

```rust
// impl Trait return is ideal when there is exactly one concrete type, even an unnameable one
fn evens(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|n| n % 2 == 0)
}

fn evens_boxed(limit: u32, rev: bool) -> Box<dyn Iterator<Item = u32>> {
    if rev {
        Box::new((0..limit).rev().filter(|n| n % 2 == 0))
    } else {
        Box::new((0..limit).filter(|n| n % 2 == 0))
    }
}

fn main() {
    assert_eq!(evens(7).collect::<Vec<_>>(), vec![0, 2, 4, 6]);
    assert_eq!(evens_boxed(7, true).collect::<Vec<_>>(), vec![6, 4, 2, 0]);
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s05_impl_iterator_return`

`evens` returns an unnameable `Filter<Range<u32>, {closure}>` with zero overhead. `evens_boxed` needs the box because the reversed and forward chains are different types.

### Argument position

As section 1 showed, `fn show_impl(x: &impl Display)` is a generic function. One practical difference from a named parameter follows.

**Quiz:** What happens?

```rust
use std::fmt::Display;
fn show_impl(x: &impl Display) -> String { format!("[{x}]") }
fn main() { show_impl::<u8>(&7); }
```

- **A.** E0107: the function takes 0 generic arguments but 1 was supplied.
- **B.** It compiles; the turbofish fills in the `impl Display` parameter.

<details>
<summary>Answer</summary>

**A.** E0107: the function takes 0 generic arguments but 1 was supplied.

Right. The anonymous parameter cannot be specified explicitly; rustc adds the note "`impl Trait` cannot be explicitly specified as a generic argument". For a public API where callers might need a turbofish, use a named type parameter.

▶ Must fail with E0107: [snippets/quiz_s05_turbofish_impl_arg.rs](snippets/quiz_s05_turbofish_impl_arg.rs)

</details>

### Trait objects in struct fields

The same choice appears in structs. A generic field makes the concrete type part of the struct's type; a boxed field erases it.

```rust
// Two ways to hold "some Logger" in a struct.
trait Logger {
    fn log(&mut self, msg: &str);
}

struct Memory(Vec<String>);
impl Logger for Memory {
    fn log(&mut self, msg: &str) { self.0.push(msg.to_string()); }
}

// Generic: the logger type is part of the service type. Zero-cost, but
// Service<Memory> and Service<Stdout> are different types.
struct Service<L: Logger> {
    logger: L,
}

// Dynamic: one Service type, the logger can be swapped at run time.
struct DynService {
    logger: Box<dyn Logger>,
}

impl<L: Logger> Service<L> {
    fn run(&mut self) { self.logger.log("generic"); }
}
impl DynService {
    fn run(&mut self) { self.logger.log("dyn"); }
}

fn main() {
    let mut s = Service { logger: Memory(vec![]) };
    s.run();
    assert_eq!(s.logger.0, vec!["generic"]);

    let mut d = DynService { logger: Box::new(Memory(vec![])) };
    d.run();
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s05_struct_fields`

Pick the generic form for libraries where users choose a type once and want zero cost. Pick the boxed form when the value is chosen at run time, swapped later, or stored alongside others of different types, or when the type parameter would leak through half your API.

### Pitfalls

- Writing `let b = if c { Box::new(a) } else { Box::new(b) };` with no annotation. With no expected type, rustc reports E0308 "`if` and `else` have incompatible types" (expected `Box<String>`, found `Box<{integer}>`). Annotate `let b: Box<dyn Display> = ...`.
- Boxing just to name a return type that has only one concrete type. Use `impl Trait`.
- Treating a switch between `impl Trait` and `Box<dyn Trait>` in a public return type as an internal detail. It is an API change: auto traits like `Send` leak through `impl Trait`, and `Box<dyn Trait>` is a nameable type callers can store and rely on.

<a id="s6"></a>

## Object lifetimes and auto traits

A trait object erases its concrete type, but the compiler still needs to know how long the hidden value may borrow things. So every trait object type has a lifetime bound: the full type is `dyn Trait + 'x`. When you leave it out, *object lifetime defaults* fill it in:

| You write | It means |
|---|---|
| `Box<dyn Trait>`, `Rc<dyn Trait>` | `Box<dyn Trait + 'static>`, and so on |
| `&'a dyn Trait`, `&'a mut dyn Trait` | `&'a (dyn Trait + 'a)`, `&'a mut (dyn Trait + 'a)` |
| `impl dyn Trait { .. }` | `impl dyn Trait + 'static` |

**Quiz:** What happens?

```rust
fn store(_f: Box<dyn Fn() -> usize>) {}

fn main() {
    let name = String::from("ferris");
    let r = &name;
    store(Box::new(move || r.len()));
}
```

- **A.** It compiles: the closure is called before `name` is dropped.
- **B.** E0597: `name` does not live long enough.

<details>
<summary>Answer</summary>

**B.** E0597: `name` does not live long enough.

Right. The parameter is `Box<dyn Fn() -> usize + 'static>`, so the closure may not borrow `name`. rustc even explains it: "due to object lifetime defaults, `Box<dyn Fn() -> usize>` actually means `Box<(dyn Fn() -> usize + 'static)>`".

▶ Must fail with E0597: [snippets/quiz_s06_box_dyn_static_default.rs](snippets/quiz_s06_box_dyn_static_default.rs)

</details>

If the callee does not need to keep the closure past a borrow, say so with an explicit bound:

```rust
// Box<dyn Fn() -> usize + 'a> lets the closure borrow locals
fn call_boxed<'a>(f: Box<dyn Fn() -> usize + 'a>) -> usize {
    f()
}

fn main() {
    let name = String::from("ferris");
    let r = &name;
    assert_eq!(call_boxed(Box::new(move || r.len())), 6);
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s06_explicit_object_lifetime`

References are more forgiving, because the default follows the reference's own lifetime. This compiles without any annotation, including inside a struct:

```rust
use std::fmt::Display;

// &'a dyn Display means &'a (dyn Display + 'a): no 'static needed
fn show(x: &dyn Display) -> String { x.to_string() }

struct Holder<'a> {
    // default object lifetime here is 'a too
    item: &'a dyn Display,
}

fn main() {
    let s = String::from("local");
    let r: &str = &s;
    assert_eq!(show(&r), "local");
    let h = Holder { item: &r };
    assert_eq!(h.item.to_string(), "local");
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s06_ref_object_lifetime`

A `Box<dyn Display>` field in that same struct would be `'static` again, regardless of the struct's `'a`, and storing `Box::new(r)` in it fails with the same E0597 note. Write `Box<dyn Display + 'a>` when a boxed field should be allowed to borrow.

### Auto traits with +

A trait object type may name exactly one non-auto trait (plus its supertraits), and any number of auto traits: `Send`, `Sync`, `Unpin`, `UnwindSafe`, `RefUnwindSafe`. Auto traits have no methods, so they add no vtable entries; they are pure compile-time facts about the erased type.

**Quiz:** What happens?

```rust
use std::fmt::{Debug, Display};
fn show(x: &(dyn Display + Debug)) -> String { format!("{x} {x:?}") }
fn main() { println!("{}", show(&1)); }
```

- **A.** E0225: only auto traits can be used as additional traits in a trait object.
- **B.** It compiles and prints `1 1`, with one vtable holding both traits' methods.

<details>
<summary>Answer</summary>

**A.** E0225: only auto traits can be used as additional traits in a trait object.

Right. A trait object has a single vtable pointer, so it can only describe one trait hierarchy. rustc suggests the standard workaround: "consider creating a new trait with all of these as supertraits".

▶ Must fail with E0225: [snippets/quiz_s06_two_non_auto_traits.rs](snippets/quiz_s06_two_non_auto_traits.rs)

</details>

```rust
use std::fmt::{Debug, Display};

// Workaround: a new trait with both as supertraits, plus a blanket impl
trait Both: Display + Debug {}
impl<T: Display + Debug + ?Sized> Both for T {}

fn show(x: &dyn Both) -> String { format!("{x} {x:?}") }

fn main() {
    assert_eq!(show(&"hi"), "hi \"hi\"");
    let boxed: Box<dyn Both + Send + Sync> = Box::new(7);
    assert_eq!(show(&*boxed), "7 7");
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s06_combined_trait`

The vtable for `dyn Both` includes the methods of both supertraits. The `?Sized` on the blanket impl lets `str` and other DSTs implement it too.

### Send and Sync on trait objects

Erasing the type erases what the compiler knows about thread safety. `Box<dyn Task>` is not `Send`, even if every implementor happens to be, so moving it into `thread::spawn` fails with E0277 "`dyn Task` cannot be sent between threads safely". Ask for it in the type:

```rust
use std::thread;

trait Task {
    fn run(&self) -> u32;
}
struct Add(u32, u32);
impl Task for Add { fn run(&self) -> u32 { self.0 + self.1 } }

fn main() {
    let tasks: Vec<Box<dyn Task + Send>> = vec![Box::new(Add(1, 2)), Box::new(Add(3, 4))];
    let handle = thread::spawn(move || tasks.iter().map(|t| t.run()).sum::<u32>());
    assert_eq!(handle.join().unwrap(), 10);
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s06_send_trait_objects`

The check then happens at the coercion: `Box::new(Shared(Rc::new(1)))` into `Box<dyn Task + Send>` fails with "`Rc<u32>` cannot be sent between threads safely". Coercions can drop auto traits (`Box<dyn Task + Send + Sync>` to `Box<dyn Task + Send>` to `Box<dyn Task>`), but never add them back: that is E0308 "expected trait `Task + Send`, found trait `Task`".

### Pitfalls

- Taking `Box<dyn Fn()>` in an API that never stores the closure, forcing callers to clone data into it. Use `&dyn Fn()`, a generic, or `Box<dyn Fn() + '_>`.
- Forgetting `+ Send` (and often `+ Sync`) on trait objects in a library type. Downstream users cannot add it later.
- Writing `impl dyn Trait { .. }` and then wondering why its methods demand `'static` objects. Write `impl dyn Trait + '_`.

<a id="s7"></a>

## Upcasting and downcasting

If `Pet: Animal`, the vtable for `(Dog, Pet)` also contains the `Animal` methods, so you can call `p.name()` on a `dyn Pet`. Since Rust 1.86 you can also *coerce* a `&dyn Pet` to a `&dyn Animal` (and the same for `Box`, `Rc`, `Arc` and raw pointers). This is trait upcasting; before 1.86 it needed an `as_animal(&self) -> &dyn Animal` helper method on every implementor.

**Quiz:** On rustc 1.97, what happens?

```rust
trait Animal {
    fn name(&self) -> String;
}
trait Pet: Animal {}

struct Dog;
impl Animal for Dog { fn name(&self) -> String { "dog".into() } }
impl Pet for Dog {}

fn greet(a: &dyn Animal) -> String { format!("hi {}", a.name()) }

fn main() {
    let p: &dyn Pet = &Dog;
    println!("{}", greet(p));
}
```

- **A.** E0308: expected trait `Animal`, found trait `Pet`.
- **B.** It compiles and prints `hi dog`.
- **C.** It only compiles with an explicit `p as &dyn Animal`.

<details>
<summary>Answer</summary>

**B.** It compiles and prints `hi dog`.

Right. Upcasting is an implicit coercion, so passing `p` where `&dyn Animal` is expected just works. The compiler swaps the `Pet` vtable pointer for the matching `Animal` vtable.

▶ Run: `cargo run -p advanced-03-trait-objects --example quiz_s07_implicit_upcast`

</details>

```rust
use std::fmt::Debug;

trait Animal: Debug {
    fn name(&self) -> String;
}
trait Pet: Animal {
    fn owner(&self) -> String;
}

#[derive(Debug)]
struct Dog;
impl Animal for Dog { fn name(&self) -> String { "dog".into() } }
impl Pet for Dog { fn owner(&self) -> String { "sam".into() } }

fn describe(a: &dyn Animal) -> String { a.name() }

fn main() {
    let p: Box<dyn Pet> = Box::new(Dog);
    // supertrait methods are callable directly
    assert_eq!(p.name(), "dog");
    assert_eq!(p.owner(), "sam");
    // upcasting coercions (stable since Rust 1.86)
    let a: &dyn Animal = &*p;
    assert_eq!(describe(a), "dog");
    let d: &dyn Debug = &*p;
    assert_eq!(format!("{d:?}"), "Dog");
    let boxed_animal: Box<dyn Animal> = p;
    assert_eq!(boxed_animal.name(), "dog");
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s07_upcasting`

### Any and downcasting

Going back from a trait object to a concrete type needs run-time type information. `std::any::Any` provides it: it has one method, `type_id`, and a blanket impl for every `T: 'static + ?Sized`. `dyn Any` then offers `is`, `downcast_ref` and `downcast_mut`, which compare the stored `TypeId` with the one you ask for, and `Box<dyn Any>` offers `downcast`, which moves the value out or hands the box back.

```rust
use std::any::{Any, TypeId};

fn describe(v: &dyn Any) -> String {
    if let Some(n) = v.downcast_ref::<i32>() {
        format!("i32 {n}")
    } else if let Some(s) = v.downcast_ref::<String>() {
        format!("String {s:?}")
    } else if v.is::<&str>() {
        "a &str".to_string()
    } else {
        "unknown".to_string()
    }
}

fn main() {
    assert_eq!(describe(&5i32), "i32 5");
    assert_eq!(describe(&String::from("x")), "String \"x\"");
    assert_eq!(describe(&"lit"), "a &str");
    assert_eq!(describe(&5u8), "unknown");

    // Box<dyn Any>::downcast moves the value out, or hands the box back on failure
    let b: Box<dyn Any> = Box::new(String::from("owned"));
    let b = match b.downcast::<i32>() {
        Ok(_) => unreachable!(),
        Err(original) => original,
    };
    let s: Box<String> = b.downcast::<String>().unwrap();
    assert_eq!(*s, "owned");

    assert_ne!(TypeId::of::<i32>(), TypeId::of::<u32>());
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s07_any_downcast`

**Quiz:** What does this print?

```rust
use std::any::Any;

fn main() {
    let b: Box<dyn Any> = Box::new(5);
    println!("{:?}", b.downcast_ref::<i64>());
}
```

- **A.** `Some(5)`
- **B.** Nothing; it fails to compile because the literal type is ambiguous.
- **C.** `None`

<details>
<summary>Answer</summary>

**C.** `None`

Right. Nothing constrains the literal, so it defaults to `i32` before it is erased. Downcasting compares exact `TypeId`s, and `i32` is not `i64`. There are no numeric conversions in `Any`.

▶ Run: `cargo run -p advanced-03-trait-objects --example quiz_s07_downcast_literal_type`

</details>

**Quiz:** What does this print?

```rust
use std::any::{Any, TypeId};

fn main() {
    let b: Box<dyn Any> = Box::new(5i32);
    println!("{}", b.type_id() == TypeId::of::<i32>());
}
```

- **A.** `false`
- **B.** `true`

<details>
<summary>Answer</summary>

**A.** `false`

Right. `Box<dyn Any>` is itself `'static`, so it implements `Any` through the blanket impl. Method resolution finds that impl on the box first and returns the `TypeId` of `Box<dyn Any>`. Write `(*b).type_id()` to dispatch through the vtable.

▶ Run: `cargo run -p advanced-03-trait-objects --example quiz_s07_type_id_of_box`

</details>

### Why Any requires 'static

`TypeId` does not encode lifetimes: `&'a str` and `&'static str` have the same id. If a non-`'static` type could become `dyn Any`, you could erase a short-lived reference and downcast it back as `&'static str`, which is unsound. So coercing `&r` to `&dyn Any`, where `r: &str` borrows a local, fails with E0597 ("coercion requires that `s` is borrowed for `'static`"), and a generic `fn erase<T>(x: &T) -> &dyn Any` fails with E0310 "the parameter type `T` may not live long enough" until you add `T: 'static`.

### Downcasting your own trait objects

Upcasting removes the old `as_any` boilerplate. Make `Any` a supertrait, then upcast to `dyn Any` and downcast from there:

```rust
use std::any::Any;

// With upcasting, a trait with an Any supertrait can be downcast without an as_any helper.
trait Component: Any {
    fn tick(&mut self);
}

struct Health(u32);
impl Component for Health { fn tick(&mut self) { self.0 -= 1; } }
struct Position(i32);
impl Component for Position { fn tick(&mut self) { self.0 += 1; } }

fn main() {
    let mut parts: Vec<Box<dyn Component>> = vec![Box::new(Health(10)), Box::new(Position(0))];
    for p in parts.iter_mut() { p.tick(); }

    let first: &dyn Any = &*parts[0];   // upcast dyn Component to dyn Any
    assert_eq!(first.downcast_ref::<Health>().map(|h| h.0), Some(9));

    let second: &mut dyn Any = &mut *parts[1];
    if let Some(pos) = second.downcast_mut::<Position>() { pos.0 = 100; }

    let owned: Box<dyn Any> = parts.pop().unwrap();
    let pos = owned.downcast::<Position>().unwrap();
    assert_eq!(pos.0, 100);
    println!("ok");
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s07_downcast_own_trait`

### Pitfalls

- Calling `.type_id()` on a `Box<dyn Any>` or `&Box<dyn Any>`. Deref to the `dyn Any` first. Clippy catches the `Box<dyn Any>` case with its default lint `clippy::type_id_on_box`.
- Expecting `downcast_ref::<dyn OtherTrait>()` to work. The target must be `Sized`, so rustc rejects it with E0277; `Any` only recovers concrete types.
- Using `Any` as a substitute for a proper trait or enum. Each downcast is a type test that the compiler cannot check for exhaustiveness.

<a id="s8"></a>

## Errors as trait objects, and enum dispatch

The most common trait object in real code is `Box<dyn Error + Send + Sync + 'static>`. std provides `impl<'a, E: Error + Send + Sync + 'a> From<E> for Box<dyn Error + Send + Sync + 'a>` (plus versions without `Send + Sync`, and `From<&str>` and `From<String>`), and `?` calls `From::from` on the error. So any concrete error flows into the box with no `map_err`.

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

type BoxError = Box<dyn Error + Send + Sync + 'static>;

#[derive(Debug)]
struct ConfigError {
    key: String,
    source: ParseIntError,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad value for {}", self.key)
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

fn parse_port(s: &str) -> Result<u16, BoxError> {
    let n: u16 = s.parse()?; // ParseIntError -> BoxError via From
    if n == 0 {
        return Err("port must be non-zero".into()); // &str -> BoxError via From
    }
    Ok(n)
}

fn load(key: &str, raw: &str) -> Result<u32, BoxError> {
    let v = raw.parse::<u32>().map_err(|e| ConfigError { key: key.into(), source: e })?;
    Ok(v)
}

fn chain(e: &(dyn Error + 'static)) -> Vec<String> {
    let mut out = vec![e.to_string()];
    let mut cur = e.source();
    while let Some(inner) = cur {
        out.push(inner.to_string());
        cur = inner.source();
    }
    out
}

fn main() {
    assert_eq!(parse_port("8080").unwrap(), 8080);

    let e = parse_port("http").unwrap_err();
    assert!(e.downcast_ref::<ParseIntError>().is_some());
    println!("{e}");

    let e = parse_port("0").unwrap_err();
    assert!(e.downcast_ref::<ParseIntError>().is_none());
    println!("{e}");

    let e = load("timeout", "ten").unwrap_err();
    let lines = chain(&*e);
    println!("{lines:?}");
    assert_eq!(lines, vec!["bad value for timeout", "invalid digit found in string"]);

    // owned downcast hands back the concrete error
    let concrete: Box<ConfigError> = e.downcast::<ConfigError>().unwrap();
    assert_eq!(concrete.key, "timeout");

    // BoxError can cross threads because of Send + Sync
    let h = std::thread::spawn(|| parse_port("x").map_err(|e| e.to_string()));
    assert!(h.join().unwrap().is_err());
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s08_box_dyn_error`

Things to notice:

- `?` boxed a `ParseIntError`, and `.into()` boxed a string into a private std error type that implements `Error`.
- `downcast_ref` and `downcast` work on `dyn Error` exactly like on `dyn Any`, which is why the boxed error must be `'static`.
- `source()` returns `Option<&(dyn Error + 'static)>`, a trait object you can walk as a chain of causes.
- `Send + Sync` lets the error cross threads and live inside `Arc`. A plain `Box<dyn Error>` cannot leave the thread.

**Quiz:** What does this print?

```rust
use std::error::Error;
use std::num::ParseIntError;

fn parse_port(s: &str) -> Result<u16, Box<dyn Error + Send + Sync>> {
    let n: u16 = s.parse()?;
    if n == 0 {
        return Err("port must be non-zero".into());
    }
    Ok(n)
}

fn main() {
    let a = parse_port("http").unwrap_err();
    let b = parse_port("0").unwrap_err();
    println!(
        "{} {}",
        a.downcast_ref::<ParseIntError>().is_some(),
        b.downcast_ref::<ParseIntError>().is_some()
    );
}
```

- **A.** `true true`
- **B.** `true false`
- **C.** `false false`

<details>
<summary>Answer</summary>

**B.** `true false`

Right. The first error came from `?` on a `ParseIntError`, so the box holds exactly that type. The second was built from a `&str`; its concrete type is a private std wrapper, so the downcast fails even though its `Display` output is fine.

▶ Run: `cargo run -p advanced-03-trait-objects --example quiz_s08_downcast_boxed_error`

</details>

### Two edges worth knowing

`main` can return `Result<(), Box<dyn Error>>`. On error, the runtime prints the error with its `Debug` format, not `Display`, and exits with status 1:

```rust
use std::error::Error;
fn main() -> Result<(), Box<dyn Error>> {
    let _n: i32 = "forty".parse()?;
    Ok(())
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s08_main_returns_result` (it exits with status 1 on purpose, so the checker only builds it)

```text
Error: ParseIntError { kind: InvalidDigit }
```

And `Box<dyn Error>` does not itself implement `Error`. std's `impl<E: Error> Error for Box<E>` carries the implicit `E: Sized` bound (a `?Sized` version would make the `From<E>` impl above overlap with the reflexive `impl<T> From<T> for T`), so passing one to `fn takes_error<E: Error>` fails with E0277 "the size for values of type `dyn std::error::Error` cannot be known at compilation time". This is also why error crates define their own boxed error type instead of using `Box<dyn Error>` directly.

### Enum dispatch

When the set of implementors is closed and known to you, an enum that forwards to each variant is the static alternative to a trait object:

```rust
// Enum dispatch: a closed set of variants, matched statically.
trait Shape { fn area(&self) -> f64; }

struct Circle { r: f64 }
struct Square { side: f64 }
impl Shape for Circle { fn area(&self) -> f64 { 3.0 * self.r * self.r } }
impl Shape for Square { fn area(&self) -> f64 { self.side * self.side } }

enum AnyShape {
    Circle(Circle),
    Square(Square),
}

impl Shape for AnyShape {
    fn area(&self) -> f64 {
        match self {
            AnyShape::Circle(c) => c.area(),
            AnyShape::Square(s) => s.area(),
        }
    }
}

fn main() {
    // stored inline, no Box, no vtable
    let shapes = vec![
        AnyShape::Circle(Circle { r: 1.0 }),
        AnyShape::Square(Square { side: 2.0 }),
    ];
    let total: f64 = shapes.iter().map(Shape::area).sum();
    assert_eq!(total, 7.0);
    println!("{} {}", std::mem::size_of::<AnyShape>(), std::mem::size_of::<Box<dyn Shape>>());
    assert_eq!(std::mem::size_of::<AnyShape>(), 16);
}
```

▶ Run: `cargo run -p advanced-03-trait-objects --example s08_enum_dispatch`

Here `AnyShape` is 16 bytes on a 64-bit target and lives inline in the `Vec`: no allocation per element, no pointer chasing, and a `match` the optimizer can inline through. Enum dispatch wins when the variants are few and closed, when you call methods in hot loops, and when you want exhaustive matching. Trait objects win when downstream crates must add their own implementations, when variants differ wildly in size (the enum is as big as its largest variant), or when the set is open-ended, like plugins.

### Pitfalls

- Returning `Box<dyn Error>` from a library. Callers can only downcast by guessing types. Prefer a concrete error enum, and keep boxed errors for applications and for a `source` field.
- Dropping `Send + Sync` from a boxed error type. It then cannot cross threads, which bites as soon as async or thread pools appear.
- Converting a typed error to a string with `.into()` early. The type, and with it any chance to downcast, is gone.

<a id="s9"></a>

## Exercises

Ordered from warm-up to harder. Work in [`src/exercises.rs`](src/exercises.rs): each exercise is a module (`ex1_plugins`, `ex2_store`, `ex3_dyn_eq`, `ex4_event_bus`) whose bodies are `todo!()`. Check your work with `cargo test -p advanced-03-trait-objects`. The reference solution is [`src/solutions.rs`](src/solutions.rs) (`cargo test -p advanced-03-trait-objects --features solutions`), and the solution blocks below show the same code.

### 1. A plugin pipeline [Level 1]

Define a trait `Plugin` with `fn name(&self) -> &str` and `fn apply(&mut self, input: String) -> String`. Build a `Pipeline` holding `Vec<Box<dyn Plugin>>` with a chaining `add` method that accepts any plugin by value, and a `run` method that feeds the string through every plugin in order. Include one plugin with internal state (a call counter) to show `&mut self` works through the vtable.

<details>
<summary>Hint</summary>

Let `add` take `p: impl Plugin + 'static` and box it inside, so callers never write `Box::new`. The `'static` is required because the field is `Box<dyn Plugin>`. Iterate with `iter_mut()` so each plugin can mutate itself.

</details>

<details>
<summary>Show solution</summary>

```rust
/// A string transformation step. `apply` takes `&mut self` so a plugin can keep state.
pub trait Plugin {
    fn name(&self) -> &str;
    fn apply(&mut self, input: String) -> String;
}

/// Uppercases its input.
pub struct Upper;
impl Plugin for Upper {
    fn name(&self) -> &str {
        "upper"
    }
    fn apply(&mut self, input: String) -> String {
        input.to_uppercase()
    }
}

/// Appends a fixed suffix.
pub struct Suffix(pub &'static str);
impl Plugin for Suffix {
    fn name(&self) -> &str {
        "suffix"
    }
    fn apply(&mut self, input: String) -> String {
        input + self.0
    }
}

/// Appends `#n`, where `n` counts how many times this plugin has run.
pub struct Counter {
    pub calls: u32,
}
impl Plugin for Counter {
    fn name(&self) -> &str {
        "counter"
    }
    fn apply(&mut self, input: String) -> String {
        self.calls += 1;
        format!("{input}#{}", self.calls)
    }
}

/// Runs a string through every plugin, in the order they were added.
#[derive(Default)]
pub struct Pipeline {
    plugins: Vec<Box<dyn Plugin>>,
}

impl Pipeline {
    pub fn new() -> Self {
        Pipeline {
            plugins: Vec::new(),
        }
    }

    /// Adds a plugin by value (boxing is an internal detail) and allows chaining.
    pub fn add(&mut self, p: impl Plugin + 'static) -> &mut Self {
        self.plugins.push(Box::new(p));
        self
    }

    /// Feeds `input` through every plugin in order.
    pub fn run(&mut self, input: &str) -> String {
        let mut s = input.to_string();
        for p in self.plugins.iter_mut() {
            s = p.apply(s);
        }
        s
    }

    /// The plugin names, in order.
    pub fn names(&self) -> Vec<&str> {
        self.plugins.iter().map(|p| p.name()).collect()
    }
}
```

▶ Checked by `cargo test -p advanced-03-trait-objects --features solutions`: this is module `ex1_plugins` in [src/solutions.rs](src/solutions.rs).

Each element of the `Vec` is a fat pointer to a different concrete type, and `p.apply(s)` goes through that element's vtable, including the mutable access to `Counter`'s state. Taking `impl Plugin + 'static` in `add` keeps the boxing an internal detail.

</details>

### 2. Rescue a trait that is not dyn compatible [Level 2]

This trait cannot be used as `&dyn Store`:

```rust
use std::str::FromStr;

trait Store {
    fn raw(&self, key: &str) -> Option<String>;
    fn empty() -> Self;
    fn get<T: FromStr>(&self, key: &str) -> Option<T> {
        self.raw(key)?.parse().ok()
    }
}

fn _use(_s: &dyn Store) {}
```

▶ Must fail with E0038: [snippets/s09_ex2_store_not_dyn_compatible.rs](snippets/s09_ex2_store_not_dyn_compatible.rs)

Make it dyn compatible without deleting either method, so that concrete stores still have `empty()` and `get::<T>()`. Then give trait objects a typed getter too, called `get_as::<T>()`, that also works for a store that borrows local data.

In `src/exercises.rs` the signatures of `ex2_store` already carry the fix, because the tests could not compile without it. Implement the bodies, then take the fix apart: delete one `where Self: Sized` and the crate fails with E0038; change `impl dyn Store + '_` to `impl dyn Store` and the test with the borrowing store fails with E0597.

<details>
<summary>Hint</summary>

Two different reasons block it (look at the two "because" notes). Both are solved by the same bound. For the trait object side, remember you can write an inherent impl block on a trait object type, and think about what lifetime `impl dyn Store` implies.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::collections::HashMap;
use std::str::FromStr;

/// A key/value store. `empty` and `get` are opted out of the vtable with
/// `where Self: Sized`, so `dyn Store` is allowed while concrete stores keep both.
pub trait Store {
    fn raw(&self, key: &str) -> Option<String>;

    fn empty() -> Self
    where
        Self: Sized;

    fn get<T: FromStr>(&self, key: &str) -> Option<T>
    where
        Self: Sized,
    {
        self.raw(key)?.parse().ok()
    }
}

// A generic helper for trait objects: an inherent method on the trait object type.
// `+ '_` makes it available on non-'static objects too.
impl dyn Store + '_ {
    pub fn get_as<T: FromStr>(&self, key: &str) -> Option<T> {
        self.raw(key)?.parse().ok()
    }
}

/// A store backed by a `HashMap`.
pub struct MapStore(pub HashMap<String, String>);

impl Store for MapStore {
    fn raw(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }
    fn empty() -> Self {
        MapStore(HashMap::new())
    }
}

/// A store that borrows local data and answers every key with it.
pub struct Borrowing<'a>(pub &'a str);

impl Store for Borrowing<'_> {
    fn raw(&self, _key: &str) -> Option<String> {
        Some(self.0.to_string())
    }
    fn empty() -> Self {
        Borrowing("")
    }
}
```

▶ Checked by `cargo test -p advanced-03-trait-objects --features solutions`: this is module `ex2_store` in [src/solutions.rs](src/solutions.rs).

`where Self: Sized` removes `empty` and `get` from the vtable, which makes the trait dyn compatible while concrete types keep both. The inherent `impl dyn Store + '_` adds a generic method to the trait object type itself; it is generic, but it is not a vtable entry, so that is allowed. Without `+ '_` the block would mean `impl dyn Store + 'static`, and calling `get_as` on the borrowing store fails with E0597 ("argument requires that `local` is borrowed for `'static`").

▶ Must fail with E0597: [snippets/s09_ex2_impl_dyn_without_lifetime.rs](snippets/s09_ex2_impl_dyn_without_lifetime.rs)

</details>

### 3. Equality across trait objects [Level 3]

Section 4 showed `clone_box`. Use the same helper-trait idea to implement `PartialEq for dyn Shape`, where two shapes are equal only if they have the same concrete type and that type's `PartialEq` says so. Implementors should only need `#[derive(PartialEq)]`. A circle must never equal a square, and `Vec<Box<dyn Shape>>` should support `assert_eq!`.

<details>
<summary>Hint</summary>

Give the helper trait a method `fn dyn_eq(&self, other: &dyn Shape) -> bool` with a blanket impl for `T: Shape + PartialEq`. Inside, upcast `other` to `&dyn Any` (that needs `Any` somewhere in the supertraits) and try `downcast_ref::<T>()`.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::any::Any;
use std::fmt::Debug;

pub trait Shape: DynEq + Debug {
    fn area(&self) -> f64;
}

/// Helper supertrait with a blanket impl, the same trick as `clone_box`.
pub trait DynEq: Any {
    fn dyn_eq(&self, other: &dyn Shape) -> bool;
}

impl<T: Shape + PartialEq> DynEq for T {
    fn dyn_eq(&self, other: &dyn Shape) -> bool {
        // Upcast dyn Shape to dyn Any, then try to recover a &T.
        let other: &dyn Any = other;
        other.downcast_ref::<T>().is_some_and(|o| self == o)
    }
}

impl PartialEq for dyn Shape {
    fn eq(&self, other: &Self) -> bool {
        self.dyn_eq(other)
    }
}

#[derive(Debug, PartialEq)]
pub struct Circle {
    pub r: f64,
}

#[derive(Debug, PartialEq)]
pub struct Square {
    pub side: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.r * self.r
    }
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}
```

▶ Checked by `cargo test -p advanced-03-trait-objects --features solutions`: this is module `ex3_dyn_eq` in [src/solutions.rs](src/solutions.rs).

The blanket impl knows the concrete `T` for `self`, and upcasting plus `downcast_ref::<T>` checks that `other` has the same type before delegating to `T::eq`. Comparing `*a == *b` (as the tests do) calls the impl on `dyn Shape` directly. Be aware that writing `a == b` on two `Box<dyn Shape>` values compiles but moves `b` on rustc 1.97 (a later use is E0382), so compare the derefs or references. The `Vec` comparison works because `Box<T: ?Sized + PartialEq>` forwards to the `dyn Shape` impl.

▶ Must fail with E0382: [snippets/s09_ex3_box_eq_moves_rhs.rs](snippets/s09_ex3_box_eq_moves_rhs.rs)

</details>

### 4. A typed event bus [Level 4]

Build an `EventBus` where handlers for any event type can be registered and published with full static typing at the API, while the storage is a single `HashMap`. `subscribe::<E>(f)` takes any `Fn(&E)`; `publish(&event)` calls every handler registered for exactly that event type, in registration order, and returns how many ran. Publishing a type with no handlers returns 0.

<details>
<summary>Hint</summary>

Key the map by `TypeId::of::<E>()` and store `Vec<Box<dyn Fn(&dyn Any)>>`. In `subscribe`, wrap the typed closure in an untyped one that downcasts its `&dyn Any` argument to `&E`. Both `E` and the closure need `'static`, for different reasons.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::any::{Any, TypeId};
use std::collections::HashMap;

type Handler = Box<dyn Fn(&dyn Any)>;

#[derive(Default)]
pub struct EventBus {
    handlers: HashMap<TypeId, Vec<Handler>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a handler for events of type `E`.
    pub fn subscribe<E: 'static>(&mut self, f: impl Fn(&E) + 'static) {
        let wrapped: Handler = Box::new(move |ev: &dyn Any| {
            // Keyed by TypeId::of::<E>(), so this downcast cannot fail.
            if let Some(e) = ev.downcast_ref::<E>() {
                f(e);
            }
        });
        self.handlers
            .entry(TypeId::of::<E>())
            .or_default()
            .push(wrapped);
    }

    /// Calls every handler registered for exactly `E`, in registration order,
    /// and returns how many ran.
    pub fn publish<E: 'static>(&self, event: &E) -> usize {
        match self.handlers.get(&TypeId::of::<E>()) {
            Some(list) => {
                for h in list {
                    h(event); // &E coerces to &dyn Any
                }
                list.len()
            }
            None => 0,
        }
    }
}
```

▶ Checked by `cargo test -p advanced-03-trait-objects --features solutions`: this is module `ex4_event_bus` in [src/solutions.rs](src/solutions.rs).

Type erasure happens in exactly one place, the wrapper closure, and the `TypeId` key guarantees the downcast inside it always succeeds, so the public API stays fully typed. `E: 'static` is required by `Any` and `TypeId::of`, and the closure must be `'static` because it is stored in a `Box<dyn Fn(&dyn Any)>`, which defaults to `+ 'static`.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **Dispatch:** generics and `impl Trait` are monomorphized (direct, inlinable calls, more code); `dyn Trait` is one copy with indirect calls through a vtable.
- **Layout:** any pointer to `dyn Trait` is two words on a 64-bit target: data pointer plus vtable pointer. The vtable holds drop glue, size, align, then methods.
- **Unsized:** `dyn Trait` is a DST. Never by value; use `?Sized` on generic parameters that should accept it.
- **Dyn compatibility:** no generic methods, no `Self` by value in signatures, no associated consts or receiver-less functions, no `Sized` supertrait (so no `Clone`). Opt individual methods out with `where Self: Sized`.
- **Returns:** `impl Trait` for one hidden type; `Box<dyn Trait>` or an enum when branches differ.
- **Lifetimes:** `Box<dyn T>` means `+ 'static`; `&'a dyn T` means `+ 'a`. Write `+ '_` or `+ 'a` to allow borrowing.
- **Auto traits:** only auto traits can be added with `+` (E0225 otherwise). Coercions can drop them, never add them.
- **Casting:** upcasting `dyn Sub` to `dyn Super` is an implicit coercion since 1.86; downcasting goes through `Any`, which needs `'static`.
- **Errors:** `Box<dyn Error + Send + Sync + 'static>` absorbs any error via `?` and can be downcast back.

| Error | Main line (rustc 1.97) | Usual fix |
|---|---|---|
| E0038 | the trait `X` is not dyn compatible | `where Self: Sized` on the offending method, or split the trait |
| E0277 | the size for values of type `dyn X` cannot be known at compilation time | put it behind a pointer, or add `?Sized` |
| E0308 | `if` and `else` have incompatible types | return `Box<dyn X>` or an enum, or annotate the binding |
| E0225 | only auto traits can be used as additional traits in a trait object | a combined trait with a blanket impl |
| E0597 | `x` does not live long enough (note: due to object lifetime defaults...) | `Box<dyn X + 'a>` or `&dyn X` |
| E0191 | the value of the associated type `Item` in `Iterator` must be specified | `dyn Iterator<Item = T>` |
| E0161 | cannot move a value of type `dyn X` | use `self: Box<Self>` |
| no code | the `m` method cannot be invoked on a trait object | call it on a concrete type, or add a dispatchable variant |

**Quiz:** Final check. What does this print?

```rust
fn main() {
    let ops: Vec<Box<dyn Fn(i32) -> i32>> = vec![Box::new(|x| x + 1), Box::new(|x| x * 2)];
    let r = ops.iter().fold(5, |acc, f| f(acc));
    println!("{r}");
}
```

- **A.** `11`
- **B.** Nothing; it fails with E0308 because no two closures have the same type.
- **C.** `12`

<details>
<summary>Answer</summary>

**C.** `12`

Right. The annotation gives `vec!` an expected element type, so each boxed closure coerces to `Box<dyn Fn(i32) -> i32>` and the closure parameter types are inferred from it. The fold applies them in order: (5 + 1) \* 2 = 12.

▶ Run: `cargo run -p advanced-03-trait-objects --example quiz_s10_fold_boxed_closures`

</details>

---

Further reading: [The Book: trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html) · [Reference: trait object types](https://doc.rust-lang.org/reference/types/trait-object.html) · [Reference: dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility) · [Reference: default trait object lifetimes](https://doc.rust-lang.org/reference/lifetime-elision.html#default-trait-object-lifetimes) · [std::any](https://doc.rust-lang.org/std/any/index.html) · [std::error::Error](https://doc.rust-lang.org/std/error/trait.Error.html) · [Error index: E0038](https://doc.rust-lang.org/error_codes/E0038.html)

[Back to the Advanced Rust overview](../README.md)

[Next: Closures and iterators](../04-closures-iterators/README.md)
