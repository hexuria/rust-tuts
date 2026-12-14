*Advanced Rust · Deep dive 4 of 12*

# Closures and iterators, from the inside

How a closure becomes a struct, how the compiler picks its captures and its Fn trait, and how a chain of iterator adapters becomes one concrete type the optimizer can flatten into a loop. Every code block below is checked with rustc 1.97 on the 2024 edition by this repository's checker; you can also paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This directory is the Cargo package `advanced-04-closures-iterators`.

- Every runnable block is a program in [`examples/`](examples/). The line under the block gives the command, for example `cargo run -p advanced-04-closures-iterators --example s01_closure_sizes`. Blocks that are fragments in the text (no `fn main`) are wrapped in a `main` in the example file.
- Every block that is meant to fail (or warn) is in [`snippets/`](snippets/), with the expected error or warning on its first lines. Try `rustc --edition 2024 snippets/<name>.rs` to see the full message.
- Quiz answers link to the program that proves them, inside the Answer block.
- The exercises in section 9 live in [`src/exercises.rs`](src/exercises.rs): `cargo test -p advanced-04-closures-iterators` runs the tests in [`tests/exercises.rs`](tests/exercises.rs) against your code, and `cargo test -p advanced-04-closures-iterators --features solutions` runs them against [`src/solutions.rs`](src/solutions.rs).
- `cargo xtask check course/02-advanced/04-closures-iterators` checks everything at once.

**Sections:** [1 · What a closure is](#s1) · [2 · Capture modes](#s2) · [3 · Fn, FnMut, FnOnce](#s3) · [4 · move closures](#s4) · [5 · Returning and storing](#s5) · [6 · The Iterator trait](#s6) · [7 · Custom iterators](#s7) · [8 · Collecting and folding](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## What a closure really is

A closure expression evaluates to a value of a fresh, anonymous type that only the compiler can name. That type is a struct with one field per captured variable, plus compiler-written impls of some of `FnOnce`, `FnMut` and `Fn`. Calling the closure calls a method on that struct.

You cannot implement the `Fn` traits yourself on stable Rust (rustc reports `` error[E0183]: manual implementations of `FnOnce` are experimental ``), so the hand-written version below uses an inherent method. It is still a faithful picture of what `|x| x + n` becomes when `n` is captured by shared reference.

```rust
// What the compiler generates, written out by hand.
struct AddN<'a> {
    n: &'a i32, // captured by shared reference
}

impl<'a> AddN<'a> {
    // the real closure gets `impl Fn(i32) -> i32`, whose method takes &self
    fn call(&self, x: i32) -> i32 {
        x + *self.n
    }
}

fn main() {
    let n = 10;
    let add_n = |x: i32| x + n;
    let manual = AddN { n: &n };
    assert_eq!(add_n(1), 11);
    assert_eq!(manual.call(1), 11);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s01_closure_as_struct`

The parenthesized form `Fn(i32) -> i32` is sugar for a generic trait whose argument list is a tuple. Writing the tuple form yourself is still unstable:

```rust
fn call<F: Fn<(i32,), Output = i32>>(f: F) -> i32 {
    // error[E0658]: the precise format of `Fn`-family traits' type parameters is subject to change
    f(1)
}
```

▶ Must fail with E0658: [snippets/s01_fn_tuple_form_unstable.rs](snippets/s01_fn_tuple_form_unstable.rs)

### A closure is exactly as big as its captures

Because the closure is a struct of captures, `size_of_val` tells you what it captured and how. The numbers below are for a 64-bit target.

```rust
use std::mem::size_of_val;

fn main() {
    let a = 1u8;
    let b = 2u64;
    let s = String::from("hi");

    let none = || 42;                 // captures nothing
    let by_ref = || a + 1;            // captures &u8
    let by_val = move || a + 1;       // captures u8
    let two = move || b + a as u64;   // captures u64 and u8
    let owns = move || s.len();       // captures String

    println!("{}", size_of_val(&none));   // 0
    println!("{}", size_of_val(&by_ref)); // 8
    println!("{}", size_of_val(&by_val)); // 1
    println!("{}", size_of_val(&two));    // 16 (u64 + u8, padded to alignment 8)
    println!("{}", size_of_val(&owns));   // 24 (pointer, capacity, length)
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s01_closure_sizes`

**Quiz:** Predict: on a 64-bit target, what does this print?

```rust
let a = 1u8;
let by_ref = || a + 1;
println!("{}", std::mem::size_of_val(&by_ref));
```

- **A.** 0, because the closure is a function and functions take no space
- **B.** 1, because it holds a copy of the u8
- **C.** 8, because it holds a reference to `a`

<details>
<summary>Answer</summary>

**C.** 8, because it holds a reference to `a`

Right. Without `move`, the body only reads `a`, so the closure captures `&a`: one pointer, 8 bytes. Copying the value out happens inside the call, through the reference.

▶ Run: `cargo run -p advanced-04-closures-iterators --example quiz_s01_size_of_ref_capture`

</details>

### Non-capturing closures coerce to fn pointers

A closure with no captures has no state, so it can coerce to a plain function pointer type such as `fn(i32) -> i32`. A capturing closure cannot, because a function pointer has nowhere to keep the captured data.

```rust
fn apply(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

fn main() {
    let double: fn(i32) -> i32 = |x| x * 2; // no captures: coerces
    assert_eq!(apply(double, 4), 8);
    assert_eq!(apply(|x| x + 1, 4), 5);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s01_coerce_to_fn_pointer`

```rust
let k = 3;
let f: fn(i32) -> i32 = |x| x * k;
// error[E0308]: mismatched types
// note: closures can only be coerced to `fn` types if they do not capture any variables
```

▶ Must fail with E0308: [snippets/s01_capturing_closure_not_fn_pointer.rs](snippets/s01_capturing_closure_not_fn_pointer.rs)

### Every closure has its own type

Two closures never share a type, even if their source text is identical. Putting two capturing closures into one `Vec` fails, and rustc tells you why in a note:

```rust
let x = 1;
let fs = vec![move || x, move || x + 1];
// error[E0308]: mismatched types
// note: no two closures, even if identical, have the same type
// help: consider boxing your closure and/or using it as a trait object
```

▶ Must fail with E0308: [snippets/s01_two_closures_two_types.rs](snippets/s01_two_closures_two_types.rs)

**Quiz:** Predict: does this compile?

```rust
let fs = [|| 1, || 2];
let total: i32 = fs.iter().map(|f| f()).sum();
```

- **A.** Yes, and `total` is 3
- **B.** No, E0308: no two closures have the same type

<details>
<summary>Answer</summary>

**A.** Yes, and `total` is 3

Right. When the compiler needs a common type for two different closure types (array elements, `if` and `else` arms, `match` arms), it can coerce non-capturing closures to the shared fn pointer type `fn() -> i32`. The array has type `[fn() -> i32; 2]`.

▶ Run: `cargo run -p advanced-04-closures-iterators --example quiz_s01_array_of_closures`

</details>

### Pitfalls

- Assuming a closure is "a function". It is a struct; its size, its `Send` and `Sync`-ness, and its `Clone`-ness all follow from its captures.
- Expecting a capturing closure to fit a `fn` pointer parameter. Accept a generic `F: Fn(..)` instead, which takes both closures and functions.
- Trying to name a closure's type in a struct field or a `let` annotation. You cannot; use a generic parameter, `impl Trait`, or `Box<dyn Fn..>`.

<a id="s2"></a>

## Capture modes and disjoint fields

Without `move`, the compiler looks at how the body uses each captured place and picks the weakest capture that works, separately for each one:

- **Shared borrow** if the body only reads it (including copying a `Copy` value out of it).
- **Mutable borrow** if the body assigns to it or calls a `&mut self` method on it.
- **By value** if the body moves it out (passes it by value, returns it, drops it).

```rust
fn main() {
    // shared borrow: the body only reads `s`
    let s = String::from("hello");
    let show = || println!("{s}");
    println!("still usable: {s}");
    show();

    // mutable borrow: the body mutates `n`
    let mut n = 0;
    let mut inc = || n += 1;
    inc();
    inc();
    println!("n = {n}"); // fine: the borrow ended at the last use of `inc`
    assert_eq!(n, 2);

    // by value: the body consumes `v`
    let v = vec![1, 2, 3];
    let consume = || drop(v);
    consume();
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s02_capture_modes`

A capture is an ordinary borrow held inside the closure value, so it lasts until the closure's last use. While a mutably capturing closure is alive, the usual borrow errors apply. Which error you get depends on what you do to the captured variable:

```rust
let mut n = 0;
let mut inc = || n += 1;
println!("{n}");
// error[E0502]: cannot borrow `n` as immutable because it is also borrowed as mutable
inc();
```

▶ Must fail with E0502: [snippets/s02_read_while_mut_captured.rs](snippets/s02_read_while_mut_captured.rs)

```rust
let mut n = 0;
let mut add1 = || n += 1;
let mut add2 = || n += 2;
// error[E0499]: cannot borrow `n` as mutable more than once at a time
add1();
add2();
```

▶ Must fail with E0499: [snippets/s02_two_mut_captures.rs](snippets/s02_two_mut_captures.rs)

```rust
let mut n = 0;
let peek = || n + 1;
n = 5;
// error[E0506]: cannot assign to `n` because it is borrowed
println!("{}", peek());
```

▶ Must fail with E0506: [snippets/s02_assign_while_captured.rs](snippets/s02_assign_while_captured.rs)

A by-value capture moves the variable into the closure when the closure is created, not when it is called. Using the variable afterwards is E0382 even if the closure never runs:

```rust
let v = vec![1, 2, 3];
let consume = || drop(v);
println!("{v:?}");
// error[E0382]: borrow of moved value: `v`
consume();
```

▶ Must fail with E0382: [snippets/s02_by_value_capture_at_creation.rs](snippets/s02_by_value_capture_at_creation.rs)

### Disjoint field capture (edition 2021 and later)

Since edition 2021, closures capture *places* (paths like `p.score`), not whole variables. A closure that touches one field leaves the other fields free:

```rust
struct Player {
    name: String,
    score: u32,
}

fn main() {
    let mut p = Player { name: String::from("ferris"), score: 0 };
    let mut bump = || p.score += 10; // captures only `p.score`, mutably
    println!("{}", p.name);          // `p.name` is still free
    bump();
    assert_eq!(p.score, 10);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s02_disjoint_field_capture`

The same program on edition 2018 fails with `` error[E0502]: cannot borrow `p.name` as immutable because it is also borrowed as mutable ``, because the closure captured all of `p`. The change can also move the point where captured fields are dropped, which is why `cargo fix --edition` uses the `rust_2021_incompatible_closure_captures` lint to insert `let _ = &p;` where whole-variable capture mattered.

**Quiz:** Predict: `Player` now implements `Drop`. What happens?

```rust
struct Player {
    name: String,
    score: u32,
}
impl Drop for Player {
    fn drop(&mut self) {}
}

fn main() {
    let p = Player { name: String::from("ferris"), score: 7 };
    let greet = move || println!("hi {}", p.name);
    println!("score {}", p.score);
    greet();
}
```

- **A.** It compiles and prints `score 7`, then `hi ferris`
- **B.** E0382: borrow of moved value: `p`
- **C.** E0509: cannot move out of a type that implements `Drop`

<details>
<summary>Answer</summary>

**B.** E0382: borrow of moved value: `p`

Right. You may not move a field out of a value whose type implements `Drop`, so the capture analysis does not capture `p.name` on its own; it widens the capture to the whole of `p`, by value. Then `p.score` is a use after move. Remove the `Drop` impl and the program compiles and prints `score 7`, then `hi ferris`.

▶ Run the version without `Drop`: `cargo run -p advanced-04-closures-iterators --example quiz_s02_disjoint_capture_without_drop`

▶ Must fail with E0382: [snippets/quiz_s02_drop_widens_capture.rs](snippets/quiz_s02_drop_widens_capture.rs)

</details>

**Quiz:** Predict: `r` is not declared `mut`. Does this compile?

```rust
let mut v = vec![1];
let r = &mut v;
let mut push = || r.push(2);
push();
push();
assert_eq!(v, [1, 2, 2]);
```

- **A.** Yes
- **B.** No, E0596: cannot borrow `r` as mutable

<details>
<summary>Answer</summary>

**A.** Yes

Right. The closure needs to mutate `*r`, not `r` itself. It takes what the Reference calls a unique immutable borrow of `r`: it cannot reassign `r`, but nobody else may use `r` while the closure is alive, which is enough to reborrow `*r` mutably.

▶ Run: `cargo run -p advanced-04-closures-iterators --example quiz_s02_unique_immutable_borrow`

</details>

### Pitfalls

- Reading E0502 or E0499 as "closures are weird". They are ordinary borrows held by the closure value; end the closure's life earlier (or narrow what it touches) and the error goes away.
- Expecting disjoint capture through a type with `Drop`: moving a field captures the whole value instead.
- Forgetting that a by-value capture happens at closure creation. Clone before creating the closure if you still need the original.

<a id="s3"></a>

## Fn, FnMut and FnOnce

The three traits form a hierarchy. Simplified from `core::ops`:

```rust
pub trait FnOnce<Args> {
    type Output;
    fn call_once(self, args: Args) -> Self::Output;
}

pub trait FnMut<Args>: FnOnce<Args> {
    fn call_mut(&mut self, args: Args) -> Self::Output;
}

pub trait Fn<Args>: FnMut<Args> {
    fn call(&self, args: Args) -> Self::Output;
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s03_fn_traits_simplified`

Every `Fn` is a `FnMut`, and every `FnMut` is a `FnOnce`. The receiver types say why: `call_once` consumes the closure struct, `call_mut` borrows it mutably, `call` borrows it shared.

The compiler picks the traits from what the body does to the captured state, not from how it was captured:

- Every closure implements `FnOnce`.
- If the body does not move anything out of the captures, it also implements `FnMut`.
- If the body also does not mutate the captures, it also implements `Fn`.

```rust
fn call_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}
fn call_mut<F: FnMut()>(mut f: F) {
    f();
    f();
}
fn call_fn<F: Fn() -> usize>(f: F) -> usize {
    f() + f()
}

fn main() {
    let s = String::from("abc");
    // an Fn closure satisfies all three bounds
    assert_eq!(call_fn(|| s.len()), 6);
    call_mut(|| { let _ = s.len(); });
    assert_eq!(call_once(|| s.clone()), "abc");

    // a closure that moves out of its captures is only FnOnce
    let owned = String::from("xyz");
    assert_eq!(call_once(move || owned), "xyz");

    // lend a FnMut closure to reuse it: &mut F is FnMut too
    let mut count = 0;
    let mut bump = || count += 1;
    call_mut(&mut bump);
    call_mut(&mut bump);
    assert_eq!(count, 4);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s03_fn_trait_bounds`

**Quiz:** Predict: which traits does `get` implement?

```rust
let x = 5;
let get = move || x;
```

- **A.** Only `FnOnce`, because the body returns a captured value by value
- **B.** `FnMut` and `FnOnce`, because of `move`
- **C.** All three: `Fn`, `FnMut` and `FnOnce`

<details>
<summary>Answer</summary>

**C.** All three: `Fn`, `FnMut` and `FnOnce`

Right. Returning `x` copies it, because `i32` is `Copy`; nothing is moved out of the closure's state and nothing is mutated, so it is `Fn`. With `let s = String::from("a"); move || s` the body moves the field out, and that closure is only `FnOnce`.

▶ Run: `cargo run -p advanced-04-closures-iterators --example quiz_s03_move_copy_is_fn`

</details>

### The errors, and what they mean

Calling a `FnOnce`-only closure twice moves the closure itself, so the second call is a use after move. rustc explains the cause in a note:

```rust
let s = String::from("token");
let take = move || s;
let a = take();
let b = take();
// error[E0382]: use of moved value: `take`
// note: closure cannot be invoked more than once because it moves the variable `s` out of its environment
```

▶ Must fail with E0382: [snippets/s03_fnonce_called_twice.rs](snippets/s03_fnonce_called_twice.rs)

Calling a `FnMut` closure needs `&mut` access to it, so the binding (or parameter) must be `mut`:

```rust
let mut n = 0;
let inc = || n += 1;
inc();
// error[E0596]: cannot borrow `inc` as mutable, as it is not declared as mutable
```

▶ Must fail with E0596: [snippets/s03_fnmut_binding_not_mut.rs](snippets/s03_fnmut_binding_not_mut.rs)

```rust
fn call_twice<F: FnMut()>(f: F) {
    f();
    // error[E0596]: cannot borrow `f` as mutable, as it is not declared as mutable
    f();
}
```

▶ Must fail with E0596: [snippets/s03_fnmut_param_not_mut.rs](snippets/s03_fnmut_param_not_mut.rs)

Passing a closure that is "too weak" for the bound is E0525, when the closure was created first and passed later:

```rust
fn call_twice<F: Fn()>(f: F) {
    f();
    f();
}

fn main() {
    let mut n = 0;
    let inc = || n += 1;
    call_twice(inc);
    // error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`
}
```

▶ Must fail with E0525: [snippets/s03_closure_too_weak_for_bound.rs](snippets/s03_closure_too_weak_for_bound.rs)

**Quiz:** Predict: the same closure, but written inline at the call. Which error do you get?

```rust
fn call_twice<F: Fn()>(f: F) {
    f();
    f();
}

fn main() {
    let mut n = 0;
    call_twice(|| n += 1);
}
```

- **A.** E0525, exactly as before
- **B.** E0594: cannot assign to `n`, as it is a captured variable in a `Fn` closure

<details>
<summary>Answer</summary>

**B.** E0594: cannot assign to `n`, as it is a captured variable in a `Fn` closure

Right. When a closure is written where an `Fn` bound is expected, the compiler uses that bound to decide the closure's kind up front. The closure is then checked as an `Fn` closure, and the assignment inside it is the error. The equivalent for moving out is E0507, cannot move out of `s`, a captured variable in an `Fn` closure.

▶ Must fail with E0594: [snippets/quiz_s03_inline_closure_at_fn_bound.rs](snippets/quiz_s03_inline_closure_at_fn_bound.rs)

</details>

### Which bound should your API take?

The bound is a contract in both directions. A weaker requirement on the caller (`FnOnce`) gives you fewer powers in the body. Pick the most permissive bound your body can live with:

- Call it at most once: `FnOnce`. Callers can pass anything, including closures that move captured values out.
- Call it several times, one call at a time: `FnMut`. Callers can pass counters and accumulators.
- Call it through a shared reference, from several threads, or re-entrantly: `Fn`.

```rust
fn with_default<T, F: FnOnce() -> T>(opt: Option<T>, make: F) -> T {
    match opt {
        Some(v) => v,
        None => make(), // called at most once
    }
}

fn retain_where<T, P: FnMut(&T) -> bool>(v: &mut Vec<T>, mut keep: P) {
    let mut i = 0;
    while i < v.len() {
        if keep(&v[i]) { i += 1; } else { v.remove(i); }
    }
}

fn main() {
    let fallback = String::from("default");
    assert_eq!(with_default(None, move || fallback), "default");

    let mut seen = 0;
    let mut v = vec![1, 2, 3, 4, 5];
    retain_where(&mut v, |x| { seen += 1; x % 2 == 1 });
    assert_eq!(v, [1, 3, 5]);
    assert_eq!(seen, 5);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s03_choosing_bounds`

> This is why std's `Option::unwrap_or_else` takes `FnOnce`, `Iterator::map` takes `FnMut`, and `thread::spawn` takes `FnOnce`: each takes the weakest bound its body allows.

### Pitfalls

- Demanding `Fn` by habit. It rejects every closure that keeps a counter or pushes to a `Vec`.
- Forgetting `mut f: F` on a `FnMut` parameter (E0596).
- Passing a `FnMut` closure by value to a helper and then wanting it back. Pass `&mut closure` instead; `&mut F` implements `FnMut`.

<a id="s4"></a>

## move closures

`move` changes one thing: every captured place is captured by value instead of by the weakest borrow. It does not change which `Fn` traits the closure implements, because that depends on what the body does with its state.

```rust
fn call_fn<F: Fn() -> usize>(f: &F) -> usize {
    f()
}

fn main() {
    let s = String::from("hello");
    let len = move || s.len(); // owns `s`, but only reads it: still Fn
    assert_eq!(call_fn(&len), 5);
    assert_eq!(call_fn(&len), 5);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s04_move_still_fn`

After the move, the original variable is gone, and rustc suggests the usual fix:

```rust
let s = String::from("hello");
let len = move || s.len();
println!("{s}");
// error[E0382]: borrow of moved value: `s`
// help: consider cloning the value before moving it into the closure
len();
```

▶ Must fail with E0382: [snippets/s04_use_after_move_into_closure.rs](snippets/s04_use_after_move_into_closure.rs)

**Quiz:** Predict: what does the last line print?

```rust
let mut n = 0;
let mut inc = move || {
    n += 1;
    n
};
assert_eq!(inc(), 1);
assert_eq!(inc(), 2);
println!("outer n = {n}");
```

- **A.** `outer n = 0`
- **B.** `outer n = 2`
- **C.** It does not compile: `n` was moved

<details>
<summary>Answer</summary>

**A.** `outer n = 0`

Right. `i32` is `Copy`, so `move` copies `n` into the closure. The closure mutates its own field; the outer `n` never changes, and it stays usable because a copy is not a move.

▶ Run: `cargo run -p advanced-04-closures-iterators --example quiz_s04_move_copies_counter`

</details>

### Moving a reference moves only the reference

If the captured variable is itself a reference, `move` copies the reference. The data stays where it was, and the closure keeps borrowing it.

**Quiz:** Predict: does this compile?

```rust
let s = String::from("hello");
let r = &s;
let len = move || r.len();
println!("{s}");
assert_eq!(len(), 5);
```

- **A.** No: `move` moved `s` into the closure
- **B.** Yes: the closure owns a copy of `r`, and `s` is only borrowed

<details>
<summary>Answer</summary>

**B.** Yes: the closure owns a copy of `r`, and `s` is only borrowed

Right. The body mentions `r`, not `s`, so `r` (a `&String`, which is `Copy`) is what gets moved. This is a handy trick: create references first, then `move` them, to pick per variable which ones are borrowed and which are owned.

▶ Run: `cargo run -p advanced-04-closures-iterators --example quiz_s04_move_a_reference`

</details>

### Threads need owned, 'static captures

`thread::spawn` requires `F: FnOnce() -> T + Send + 'static`, since the thread may outlive the caller. A borrowing closure fails:

```rust
use std::thread;

fn main() {
    let v = vec![1, 2, 3];
    let h = thread::spawn(|| println!("{v:?}"));
    // error[E0373]: closure may outlive the current function, but it borrows `v`, which is owned by the current function
    h.join().unwrap();
}
```

▶ Must fail with E0373: [snippets/s04_thread_borrows_local.rs](snippets/s04_thread_borrows_local.rs)

For shared data, clone a handle before each `move`, in a block, so the closure owns its own `Arc`:

```rust
use std::sync::Arc;
use std::thread;

fn main() {
    let data = Arc::new(vec![10, 20, 30]);
    let handles: Vec<_> = (0..3)
        .map(|i| {
            let data = Arc::clone(&data); // shadow: a new handle per thread
            thread::spawn(move || data[i] * 2)
        })
        .collect();
    let out: Vec<i32> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(out, [20, 40, 60]);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s04_arc_clone_per_thread`

If the threads end before the data does, `thread::scope` lifts the `'static` requirement and plain borrowing works:

```rust
use std::thread;

fn main() {
    let mut v = vec![1, 2, 3];
    let total = thread::scope(|s| {
        let h = s.spawn(|| v.iter().sum::<i32>()); // borrows `v`, no move
        h.join().unwrap()
    });
    v.push(total);
    assert_eq!(v, [1, 2, 3, 6]);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s04_scoped_threads`

The [concurrency deep dive](../06-concurrency/README.md) goes further into `Send`, `Sync` and scoped threads.

### Pitfalls

- Adding `move` to "fix" a counter and then reading the outer variable: you get the stale copy.
- Thinking `move` makes a closure `FnOnce`. Only moving out in the body does that.
- Cloning inside the closure (`move || data.clone()`) instead of before it. The closure has already taken `data` by then.

<a id="s5"></a>

## Returning and storing closures

Because the closure type has no name, a function returns it as `impl Fn..` (one concrete, statically known type) or as `Box<dyn Fn..>` (a trait object, as in the [dispatch deep dive](../03-trait-objects/README.md)). A returned closure must own what it uses, so it nearly always needs `move`:

```rust
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    |x| x + n
    // error[E0373]: closure may outlive the current function, but it borrows `n`, which is owned by the current function
}
```

▶ Must fail with E0373: [snippets/s05_returned_closure_borrows.rs](snippets/s05_returned_closure_borrows.rs)

```rust
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn make_counter() -> impl FnMut() -> u32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

fn main() {
    let add5 = make_adder(5);
    assert_eq!(add5(1), 6);

    let mut c = make_counter(); // FnMut: the binding must be mut
    assert_eq!((c(), c(), c()), (1, 2, 3));
    println!("{}", std::mem::size_of_val(&add5)); // 4: one captured i32
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s05_make_adder_and_counter`

To keep different closures together, box them. A function item fits too, since functions implement the `Fn` traits:

```rust
fn add_one(x: i32) -> i32 {
    x + 1
}

fn main() {
    let k = 10;
    let ops: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(move |x| x + k),
        Box::new(|x| x * x),
        Box::new(add_one),
    ];
    let results: Vec<i32> = ops.iter().map(|f| f(3)).collect();
    assert_eq!(results, [13, 9, 4]);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s05_boxed_closures`

To store a single closure without boxing, make the struct generic. Note the parentheses needed to call a field:

```rust
struct Retry<F: Fn(u32) -> bool> {
    attempts: u32,
    check: F,
}

impl<F: Fn(u32) -> bool> Retry<F> {
    fn run(&self) -> Option<u32> {
        // `self.check(n)` is E0599: no method named `check` found
        (1..=self.attempts).find(|&n| (self.check)(n))
    }
}

fn main() {
    let r = Retry { attempts: 5, check: |n| n * n > 10 };
    assert_eq!(r.run(), Some(4));
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s05_generic_closure_field`

### Function items, fn pointers and closures

Each `fn` also has its own zero-sized type, the function item type. It becomes a pointer only when coerced to a `fn` pointer type. On a 64-bit target:

```rust
use std::mem::size_of_val;

fn add_one(x: i32) -> i32 {
    x + 1
}

fn main() {
    let item = add_one;                // function item: zero-sized
    let ptr: fn(i32) -> i32 = add_one; // function pointer: one machine word
    println!("{} {}", size_of_val(&item), size_of_val(&ptr)); // 0 8
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s05_fn_item_vs_pointer_size`

So two functions with the same signature still have different types until you coerce them:

```rust
fn a() -> i32 { 1 }
fn b() -> i32 { 2 }

fn main() {
    let mut f = a;
    f = b;
    // error[E0308]: mismatched types
    // note: different fn items have unique types, even if their signatures are the same
}
```

▶ Must fail with E0308: [snippets/s05_fn_items_unique_types.rs](snippets/s05_fn_items_unique_types.rs)

Zero-sized function items and non-capturing closures are why passing `add_one` or `|x| x + 1` to a generic `F: Fn` parameter costs nothing at runtime: the callee is known from the type and is usually inlined.

Returning one of two capturing closures from an `if` fails, because `impl Trait` still means exactly one concrete type:

```rust
fn pick(double: bool, k: i32) -> impl Fn(i32) -> i32 {
    if double { move |x| x * k } else { move |x| x + k }
    // error[E0308]: `if` and `else` have incompatible types
}
```

▶ Must fail with E0308: [snippets/s05_impl_fn_two_closures.rs](snippets/s05_impl_fn_two_closures.rs)

rustc's own suggestion is to return `Box<dyn Fn(i32) -> i32>` and box both arms.

**Quiz:** Predict: the arms no longer capture anything. Does this compile?

```rust
fn pick(double: bool) -> impl Fn(i32) -> i32 {
    if double { |x| x * 2 } else { |x| x + 2 }
}
```

- **A.** No, same E0308: the two closures have different types
- **B.** No, E0282: the type of `x` cannot be inferred
- **C.** Yes: the `if` has type `fn(i32) -> i32`, which implements `Fn(i32) -> i32`

<details>
<summary>Answer</summary>

**C.** Yes: the `if` has type `fn(i32) -> i32`, which implements `Fn(i32) -> i32`

Right. Just as with the array in section 1, the two non-capturing closures coerce to a common fn pointer type, so the hidden return type is `fn(i32) -> i32`. The cost is a call through a function pointer, which a direct closure type would not need (unless the optimizer sees through it).

▶ Run: `cargo run -p advanced-04-closures-iterators --example quiz_s05_non_capturing_arms`

</details>

### Edition 2024: returned closures capture lifetimes automatically

In edition 2024, a return-position `impl Trait` captures all in-scope generic parameters, lifetimes included. A closure that borrows from an argument therefore needs no extra annotation:

```rust
fn len_getter(v: &[i32]) -> impl Fn() -> usize {
    move || v.len() // `move` copies the slice reference in
}

fn main() {
    let data = vec![1, 2, 3];
    let get = len_getter(&data);
    assert_eq!(get(), 3);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s05_edition_2024_capture`

On edition 2021 the same function fails with `` error[E0700]: hidden type for `impl Fn() -> usize` captures lifetime that does not appear in bounds ``, and rustc suggests adding `+ use<'_>`. In 2024, use `+ use<..>` the other way round, to capture *fewer* parameters when you need to.

### Pitfalls

- Calling a closure field as `self.check(n)`. Write `(self.check)(n)`.
- Forgetting `move` on a returned closure (E0373).
- Reaching for `Box<dyn Fn>` when one concrete type would do. `impl Fn` and generics avoid the allocation and keep calls inlinable.

<a id="s6"></a>

## The Iterator trait and laziness

The whole trait hangs off one required method. Simplified:

```rust
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
    // plus many provided methods: map, filter, fold, collect, ...
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s06_iterator_trait_simplified`

Adapters such as `map` and `filter` take `self` and return a new iterator struct that wraps the old one and the closure. Nothing runs until a consumer (`collect`, `sum`, `for_each`, `find`, a `for` loop) starts calling `next`. An unused adapter chain does nothing at all, and rustc warns:

```rust
let v = vec![1, 2, 3];
v.iter().map(|x| x * 2);
// warning: unused `Map` that must be used
// note: iterators are lazy and do nothing unless consumed
```

▶ Compiles with a warning: [snippets/s06_unused_adapter_warning.rs](snippets/s06_unused_adapter_warning.rs)

If the closure returns `()`, as with `map(|x| println!("{x}"))`, you also get the `map_unit_fn` lint, which suggests `for_each`.

▶ Compiles with a warning: [snippets/s06_map_unit_fn_warning.rs](snippets/s06_map_unit_fn_warning.rs)

**Quiz:** Predict: what are the first three lines printed?

```rust
let out: Vec<i32> = [1, 2, 3]
    .into_iter()
    .map(|x| { println!("map {x}"); x * 10 })
    .filter(|x| { println!("filter {x}"); *x != 20 })
    .collect();
```

- **A.** `map 1`, `filter 10`, `map 2`
- **B.** `map 1`, `map 2`, `map 3`

<details>
<summary>Answer</summary>

**A.** `map 1`, `filter 10`, `map 2`

Right. `collect` pulls one item at a time through the whole chain: `filter` asks `map` for an item, `map` asks the array iterator, and the item flows back up. There is no intermediate collection between stages. `out` ends up as `[10, 30]`.

▶ Run: `cargo run -p advanced-04-closures-iterators --example quiz_s06_pull_order`

</details>

### What a for loop calls

A `for` loop calls `IntoIterator::into_iter` on its expression and then `next` until `None`. The three impls on `Vec<T>` give you the three iteration modes:

```rust
fn main() {
    let v = vec![String::from("a"), String::from("b")];

    for s in &v {          // IntoIterator for &Vec<T>: yields &String
        let _: &String = s;
    }
    let mut w = v.clone();
    for s in &mut w {      // IntoIterator for &mut Vec<T>: yields &mut String
        s.push('!');
    }
    assert_eq!(w, ["a!", "b!"]);
    for s in v {           // IntoIterator for Vec<T>: yields String, consumes v
        let _: String = s;
    }

    // roughly what `for x in &data { sum += x }` expands to
    let data = vec![1, 2, 3];
    let mut iter = IntoIterator::into_iter(&data);
    let mut sum = 0;
    while let Some(x) = iter.next() {
        sum += x;
    }
    assert_eq!(sum, 6);

    // arrays iterate by value on edition 2021 and later
    let arr = [String::from("x"), String::from("y")];
    let owned: Vec<String> = arr.into_iter().collect();
    assert_eq!(owned, ["x", "y"]);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s06_for_loop_modes`

`v.iter()`, `v.iter_mut()` and `v.into_iter()` are the method-call equivalents of `&v`, `&mut v` and `v`.

### The adapter toolbox

```rust
fn main() {
    let v = [1, 2, 3, 4, 5, 6];

    // windows and chunks are slice methods, not iterator adapters
    let diffs: Vec<i32> = v.windows(2).map(|p| p[1] - p[0]).collect();
    assert_eq!(diffs, [1, 1, 1, 1, 1]);
    let c: Vec<&[i32]> = v.chunks(4).collect();
    assert_eq!(c, [&[1, 2, 3, 4][..], &[5, 6][..]]);

    // zip stops at the shorter side; enumerate counts from 0
    let z: Vec<(char, i32)> = "abc".chars().zip(v).collect();
    assert_eq!(z, [('a', 1), ('b', 2), ('c', 3)]);
    let e: Vec<(usize, char)> = "hey".chars().enumerate().collect();
    assert_eq!(e, [(0, 'h'), (1, 'e'), (2, 'y')]);

    // chain, then rev (needs DoubleEndedIterator)
    let cr: Vec<i32> = (1..3).chain(7..9).rev().collect();
    assert_eq!(cr, [8, 7, 2, 1]);

    // step_by always yields the first element
    let sb: Vec<i32> = (0..10).step_by(4).collect();
    assert_eq!(sb, [0, 4, 8]);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s06_adapters_basic`

```rust
fn main() {
    let v = [1, 2, 3, 4, 5, 6];

    // flat_map, and flatten over nested iterables or Options
    let fm: String = ["hi", "yo"].iter().flat_map(|w| w.chars()).collect();
    assert_eq!(fm, "hiyo");
    let flat: Vec<i32> = vec![vec![1], vec![], vec![2, 3]].into_iter().flatten().collect();
    assert_eq!(flat, [1, 2, 3]);
    let somes: Vec<i32> = [Some(1), None, Some(3)].into_iter().flatten().collect();
    assert_eq!(somes, [1, 3]);

    // scan threads state through; returning None would stop it
    let running: Vec<i32> = v.iter().scan(0, |acc, &x| { *acc += x; Some(*acc) }).collect();
    assert_eq!(running, [1, 3, 6, 10, 15, 21]);

    // take_while and skip_while
    let tw: Vec<i32> = v.iter().copied().take_while(|&x| x < 3).collect();
    assert_eq!(tw, [1, 2]);
    let sw: Vec<i32> = v.iter().copied().skip_while(|&x| x < 5).collect();
    assert_eq!(sw, [5, 6]);

    // peekable: look at the next item without consuming it (run-length encoding)
    let mut it = [1, 1, 2, 3, 3, 3].into_iter().peekable();
    let mut runs = Vec::new();
    while let Some(x) = it.next() {
        let mut n = 1;
        while it.peek() == Some(&x) {
            it.next();
            n += 1;
        }
        runs.push((x, n));
    }
    assert_eq!(runs, [(1, 2), (2, 1), (3, 3)]);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s06_adapters_more`

### by\_ref: consume part of an iterator, keep the rest

Adapters take the iterator by value. `by_ref()` hands them `&mut I` instead (which is itself an iterator), so the original survives:

```rust
let mut it = 1..=5;
let first: Vec<i32> = it.by_ref().take(2).collect();
let tail: Vec<i32> = it.collect();
assert_eq!(first, [1, 2]);
assert_eq!(tail, [3, 4, 5]);
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s06_by_ref`

**Quiz:** Predict: what is `rest`?

```rust
let mut it = [1, 2, 3, 4, 1].into_iter();
let small: Vec<i32> = it.by_ref().take_while(|&x| x < 3).collect();
let rest: Vec<i32> = it.collect();
```

- **A.** `[3, 4, 1]`
- **B.** `[4, 1]`
- **C.** `[]`, because `take_while` consumed everything

<details>
<summary>Answer</summary>

**B.** `[4, 1]`

Right. To find out that 3 fails the predicate, `take_while` has to pull it out of the underlying iterator, and it has nowhere to put it back. `small` is `[1, 2]`, the 3 is lost, and `rest` is `[4, 1]`. If you need the boundary element, use `peekable` with `next_if` or a manual loop.

▶ Run: `cargo run -p advanced-04-closures-iterators --example quiz_s06_take_while_loses_boundary`

</details>

### Pitfalls

- Using `map` for side effects and never consuming it. Use a `for` loop or `for_each`.
- Losing the boundary element after `take_while` on a `by_ref` iterator.
- Relying on side effects in the second iterator of a `zip`. The docs only promise that when the first iterator returns `None`, `next` is not called on the second.

<a id="s7"></a>

## Implementing your own iterators

Implement `next`, and every adapter and consumer comes for free. Add the extra traits when you can uphold their contracts:

- `size_hint` returns a lower bound and an optional upper bound on the remaining items. `collect` uses it to preallocate. An incorrect value is a logic bug; unsafe code must not trust it.
- `ExactSizeIterator` provides `len()`, computed from `size_hint`, which must then be exact.
- `DoubleEndedIterator` adds `next_back`, which enables `rev` and `rfold`.
- `FusedIterator` is a marker promising `None` forever after the first `None`, which lets `fuse()` skip its bookkeeping.

```rust
use std::iter::FusedIterator;

/// Counts down from `from` to 1.
struct Countdown {
    from: u32,
    to: u32, // exclusive lower end, moved up by next_back
}

impl Countdown {
    fn new(from: u32) -> Self {
        Countdown { from, to: 0 }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.from > self.to {
            let v = self.from;
            self.from -= 1;
            Some(v)
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = (self.from - self.to) as usize;
        (n, Some(n))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.from > self.to {
            self.to += 1;
            Some(self.to)
        } else {
            None
        }
    }
}

impl ExactSizeIterator for Countdown {}
impl FusedIterator for Countdown {}

fn main() {
    assert_eq!(Countdown::new(3).collect::<Vec<_>>(), [3, 2, 1]);
    assert_eq!(Countdown::new(3).rev().collect::<Vec<_>>(), [1, 2, 3]);

    let mut c = Countdown::new(4);
    assert_eq!(c.len(), 4);
    assert_eq!(c.next(), Some(4));
    assert_eq!(c.next_back(), Some(1));
    assert_eq!(c.len(), 2);

    let s: u32 = Countdown::new(10).filter(|n| n % 2 == 0).map(|n| n * n).sum();
    assert_eq!(s, 220);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s07_countdown`

### IntoIterator for your collection

To make `for x in coll`, `for x in &coll` and `for x in &mut coll` all work, implement `IntoIterator` three times. Delegating to the inner `Vec`'s iterator types is the common case:

```rust
struct Playlist {
    songs: Vec<String>,
}

impl IntoIterator for Playlist {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;
    fn into_iter(self) -> Self::IntoIter {
        self.songs.into_iter()
    }
}

impl<'a> IntoIterator for &'a Playlist {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;
    fn into_iter(self) -> Self::IntoIter {
        self.songs.iter()
    }
}

impl<'a> IntoIterator for &'a mut Playlist {
    type Item = &'a mut String;
    type IntoIter = std::slice::IterMut<'a, String>;
    fn into_iter(self) -> Self::IntoIter {
        self.songs.iter_mut()
    }
}

fn main() {
    let mut p = Playlist { songs: vec!["one".into(), "two".into()] };
    for s in &p {
        println!("{s}");
    }
    for s in &mut p {
        s.make_ascii_uppercase();
    }
    let all: Vec<String> = p.into_iter().collect();
    assert_eq!(all, ["ONE", "TWO"]);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s07_into_iterator_playlist`

### Iterators without a struct

For one-off iterators, a closure can be the state machine. `from_fn` calls a `FnMut() -> Option<T>`; `successors` computes each item from the previous one:

```rust
use std::iter;

fn main() {
    let mut n = 0;
    let evens: Vec<u32> = iter::from_fn(|| {
        n += 2;
        if n <= 8 { Some(n) } else { None }
    })
    .collect();
    assert_eq!(evens, [2, 4, 6, 8]);

    // stops when checked_mul overflows u32 and returns None
    let powers: Vec<u32> = iter::successors(Some(1u32), |&x| x.checked_mul(10)).collect();
    assert_eq!(powers.len(), 10);
    assert_eq!(*powers.last().unwrap(), 1_000_000_000);

    let mut k = 0;
    let squares: Vec<i32> = iter::repeat_with(|| { k += 1; k * k }).take(4).collect();
    assert_eq!(squares, [1, 4, 9, 16]);
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s07_from_fn_successors`

**Quiz:** Predict: this iterator is not fused. What is `b`?

```rust
struct Flicker {
    n: u32,
}

impl Iterator for Flicker {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.n += 1;
        if self.n % 2 == 0 { None } else { Some(self.n) }
    }
}

fn main() {
    let mut fused = Flicker { n: 0 }.fuse();
    let b = (fused.next(), fused.next(), fused.next());
    println!("{b:?}");
}
```

- **A.** `(Some(1), None, Some(3))`
- **B.** `(Some(1), Some(3), Some(5))`
- **C.** `(Some(1), None, None)`

<details>
<summary>Answer</summary>

**C.** `(Some(1), None, None)`

Right. `Iterator::next` may legally return `Some` again after `None`; the raw `Flicker` gives `(Some(1), None, Some(3))`. `fuse()` remembers the first `None` and returns `None` from then on. A `for` loop or `collect` stops at the first `None` anyway, so `Flicker` collects to `[1]`.

▶ Run: `cargo run -p advanced-04-closures-iterators --example quiz_s07_fuse`

</details>

### Pitfalls

- Implementing `ExactSizeIterator` without overriding `size_hint`. The default hint is `(0, None)`, and `len()` asserts that the two bounds agree, so it panics.
- Calling `next` after `None` in generic code without `fuse()`.
- Writing three hand-rolled iterator structs when the inner collection's iterator types (`std::slice::Iter` and friends) can be returned directly.

<a id="s8"></a>

## Collecting, folding and performance

`collect` is generic over its return type: `fn collect<B: FromIterator<Self::Item>>(self) -> B`. The annotation picks the `FromIterator` impl:

```rust
use std::collections::{BTreeMap, HashMap, HashSet};

fn main() {
    let words = ["apple", "bob", "apple", "cat"];

    let set: HashSet<&str> = words.iter().copied().collect();
    assert_eq!(set.len(), 3);
    let lens: HashMap<&str, usize> = words.iter().map(|w| (*w, w.len())).collect();
    assert_eq!(lens["bob"], 3);
    let initials: String = words.iter().map(|w| w.chars().next().unwrap()).collect();
    assert_eq!(initials, "abac");

    // fold builds any accumulator, here a word count
    let counts = words.iter().fold(BTreeMap::new(), |mut m, w| {
        *m.entry(*w).or_insert(0) += 1;
        m
    });
    assert_eq!(counts.into_iter().collect::<Vec<_>>(), [("apple", 2), ("bob", 1), ("cat", 1)]);

    // partition and unzip split one stream into two collections
    let (even, odd): (Vec<i32>, Vec<i32>) = (1..=6).partition(|n| n % 2 == 0);
    assert_eq!((even, odd), (vec![2, 4, 6], vec![1, 3, 5]));
    let (a, b): (Vec<i32>, Vec<char>) = [(1, 'x'), (2, 'y')].into_iter().unzip();
    assert_eq!((a, b), (vec![1, 2], vec!['x', 'y']));
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s08_collect_targets`

### Collecting into Result and Option

`Result<V, E>` implements `FromIterator<Result<A, E>>` whenever `V: FromIterator<A>`. It stops at the first `Err` and returns it; `Option` does the same with `None`.

**Quiz:** Predict: how many times does the closure run?

```rust
let inputs = ["1", "2", "x", "4", "y"];
let mut parsed = 0;
let r: Result<Vec<i32>, std::num::ParseIntError> = inputs
    .iter()
    .map(|s| {
        parsed += 1;
        s.parse::<i32>()
    })
    .collect();
println!("parsed = {parsed}");
```

- **A.** 3
- **B.** 5
- **C.** 2

<details>
<summary>Answer</summary>

**A.** 3

Right. Collecting into `Result` pulls items until the first `Err` (from `"x"`, the third item) and then stops pulling. Laziness means the remaining two strings are never parsed. `r` is `Err` with the message `invalid digit found in string`.

▶ Run: `cargo run -p advanced-04-closures-iterators --example quiz_s08_collect_result_stops_early`

</details>

```rust
let ok: Result<Vec<i32>, _> = ["1", "2"].iter().map(|s| s.parse::<i32>()).collect();
assert_eq!(ok, Ok(vec![1, 2]));

let firsts: Option<Vec<char>> = ["ab", "", "cd"].iter().map(|s| s.chars().next()).collect();
assert_eq!(firsts, None);

// sum and product short-circuit over Result and Option too
let total: Result<i32, _> = ["3", "4"].iter().map(|s| s.parse::<i32>()).sum();
assert_eq!(total, Ok(7));
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s08_collect_result_option`

### sum and product need a target type

`sum` is generic over its output (`S: Sum<Self::Item>`), so the compiler cannot guess it:

```rust
let v = vec![1, 2, 3];
let total = v.iter().sum();
// error[E0283]: type annotations needed
// note: the type must implement `Sum<&i32>`
println!("{total}");
```

▶ Must fail with E0283: [snippets/s08_sum_needs_type.rs](snippets/s08_sum_needs_type.rs)

```rust
let v = vec![1, 2, 3];
let a: i32 = v.iter().sum();
let b = v.iter().sum::<i32>();
let c: i64 = v.iter().map(|&x| x as i64).product();
assert_eq!((a, b, c), (6, 6, 6));
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s08_sum_annotated`

### fold, try\_fold and reduce

```rust
let v = [1u8, 2, 3];
let total = v.iter().fold(0u32, |acc, &x| acc + x as u32); // widen while folding
assert_eq!(total, 6);

// try_fold stops at the first None (or Err)
let ok = [100u8, 100, 50].iter().try_fold(0u8, |acc, &x| acc.checked_add(x));
assert_eq!(ok, Some(250));
let overflow = [100u8, 100, 100].iter().try_fold(0u8, |acc, &x| acc.checked_add(x));
assert_eq!(overflow, None);

// reduce has no initial value and returns None on empty input
assert_eq!([3, 9, 4].into_iter().reduce(i32::max), Some(9));
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s08_fold_try_fold_reduce`

### Why iterator chains are fast

Every adapter is a small generic struct: `Map<I, F>` holds the inner iterator and the closure. A chain is therefore one nested concrete type. You can make rustc show it by forcing a type error:

```rust
let k = 2;
let () = (1..4).map(|x| x * k).filter(|x| *x > 2);
// error[E0308]: mismatched types
// The note spells out the full type; with closure locations elided it reads
// Filter<Map<std::ops::Range<{integer}>, {closure@...}>, {closure@...}>
```

▶ Must fail with E0308: [snippets/s08_chain_type_in_error.rs](snippets/s08_chain_type_in_error.rs)

Since every closure has its own type, each `next` call in the chain is statically dispatched and can be inlined. After monomorphization and inlining, a chain like `iter().map().filter().sum()` typically compiles to the same machine code as the hand-written loop, and slice iterators can avoid the bounds checks that indexing needs. The Book's chapter comparing loops and iterators makes the same point. Boxing an iterator as `Box<dyn Iterator>` gives that up in exchange for one nameable type.

### Async closures

Since Rust 1.85, `async || { .. }` is a closure whose calls return futures that may borrow from the closure's captures. The matching bounds are `AsyncFn`, `AsyncFnMut` and `AsyncFnOnce`, which are in the prelude. This runs with std alone, using a toy executor that is only good for futures that never wait:

```rust
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return v;
        }
    }
}

async fn twice<F: AsyncFn(i32) -> i32>(f: F) -> i32 {
    f(1).await + f(2).await
}

fn main() {
    let label = String::from("ten");
    let add = async |x: i32| x + label.len() as i32; // borrows `label`
    assert_eq!(block_on(twice(add)), 9);
    println!("{label} is still ours"); // so it was borrowed, not moved
}
```

▶ Run: `cargo run -p advanced-04-closures-iterators --example s08_async_closure`

The [async deep dive](../07-async/README.md) covers real executors and pinning.

### Pitfalls

- Writing `.collect()` or `.sum()` with nothing to infer the target from (E0283). Annotate the binding or use turbofish.
- Collecting into `Vec<Result<..>>` and then looping to find errors. `collect::<Result<Vec<_>, _>>()` does it in one pass and stops early.
- Summing small integer types without widening. `fold` into a wider accumulator, or use `try_fold` with `checked_add`.

<a id="s9"></a>

## Exercises

Ordered from warm-up to harder. Work in [`src/exercises.rs`](src/exercises.rs), where each function or trait method is a `todo!()`, and check your work with `cargo test -p advanced-04-closures-iterators`. The reference solution is [`src/solutions.rs`](src/solutions.rs) (`cargo test -p advanced-04-closures-iterators --features solutions`), and the solution blocks below show the same code; the usage examples from the original solutions are now tests in [`tests/exercises.rs`](tests/exercises.rs).

### 1. Count matches [Level 1]

Write `count_matches(items: &[T], pred: P) -> usize` that counts the items for which the predicate returns true. Choose the bound on `P` that accepts the most callers: it must work with `|&x| x > 6`, with a closure that pushes every item it sees into a `Vec`, and with a plain `fn`.

The stub in `src/exercises.rs` already has the bound, because the tests could not compile without it. Change it to `Fn` and see which test stops compiling.

<details>
<summary>Hint</summary>

You call the predicate once per item, so `FnOnce` is out. Which of the remaining two accepts a closure that mutates its captures?

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 1: count the items for which `pred` returns true.
///
/// `FnMut` is the weakest bound that allows repeated calls: it accepts `Fn` closures,
/// closures that mutate their captures, and function items.
pub fn count_matches<T, P>(items: &[T], mut pred: P) -> usize
where
    P: FnMut(&T) -> bool,
{
    let mut n = 0;
    for item in items {
        if pred(item) {
            n += 1;
        }
    }
    n
}
```

▶ Checked by `cargo test -p advanced-04-closures-iterators --features solutions`: this is exercise 1 in [src/solutions.rs](src/solutions.rs).

`FnMut` is the weakest bound that allows repeated calls: it accepts `Fn` closures, mutating closures and function items alike. `Fn` would reject the closure that records into `seen`.

</details>

### 2. A counter factory [Level 2]

Write `make_counter(start: u32) -> impl FnMut() -> u32`. Each call returns the current value and then increments it, and two counters must not share state. Then use one with `std::iter::repeat_with` to build `[5, 6, 7]`: in the exercise file this is `counted(5, 3)`.

<details>
<summary>Hint</summary>

The state has to live inside the closure, which outlives the function call. What keyword moves a local into the closure?

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 2: each call returns the current value, then increments it.
pub fn make_counter(start: u32) -> impl FnMut() -> u32 {
    let mut next = start;
    move || {
        let current = next;
        next += 1;
        current
    }
}

/// Exercise 2, second part: the first `n` values of a counter starting at `start`,
/// built with `std::iter::repeat_with`.
pub fn counted(start: u32, n: usize) -> Vec<u32> {
    std::iter::repeat_with(make_counter(start))
        .take(n)
        .collect()
}
```

▶ Checked by `cargo test -p advanced-04-closures-iterators --features solutions`: this is exercise 2 in [src/solutions.rs](src/solutions.rs).

`move` makes each closure own its own copy of `next`, and mutating it makes the closure `FnMut`, which is exactly what `repeat_with` asks for.

</details>

### 3. A Fibonacci iterator [Level 3]

Implement a `Fib` iterator yielding 0, 1, 1, 2, 3, 5, ... as `u64`. It must end instead of panicking on overflow. Then compute the sum of the even Fibonacci numbers below 4,000,000 with adapters only: in the exercise file this is `even_fib_sum(4_000_000)`, and `fib()` creates the iterator.

<details>
<summary>Hint</summary>

Keep two fields, the current and next values. `checked_add` returns an `Option`, and `?` works inside a function returning `Option`. For the sum, `take` is the wrong tool; you want to stop on a condition.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 3: the Fibonacci numbers 0, 1, 1, 2, 3, 5, ... as `u64`,
/// ending (instead of overflowing) when the next value does not fit.
pub struct Fib {
    curr: u64,
    next: u64,
}

pub fn fib() -> Fib {
    Fib { curr: 0, next: 1 }
}

impl Iterator for Fib {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let out = self.curr;
        let new_next = self.curr.checked_add(self.next)?; // end instead of overflowing
        self.curr = self.next;
        self.next = new_next;
        Some(out)
    }
}

/// Exercise 3, second part: the sum of the even Fibonacci numbers below `limit`,
/// with adapters only.
pub fn even_fib_sum(limit: u64) -> u64 {
    fib()
        .take_while(|&n| n < limit)
        .filter(|n| n % 2 == 0)
        .sum()
}
```

▶ Checked by `cargo test -p advanced-04-closures-iterators --features solutions`: this is exercise 3 in [src/solutions.rs](src/solutions.rs).

Only `next` is required; `take_while`, `filter` and `sum` come from the trait. The `?` on `checked_add` turns overflow into the end of the sequence.

</details>

### 4. Your own adapter: every\_nth [Level 4]

Add a method to every iterator: `(0..10).every_nth(3)` should yield 0, 3, 6, 9. Write an `EveryNth<I>` struct, an extension trait `MyIterExt` with a provided `every_nth` method, and a blanket impl. Panic if `n` is 0.

<details>
<summary>Hint</summary>

The trait needs `Iterator + Sized` as supertraits so that `every_nth` can take `self` by value. `Iterator::nth(k)` skips `k` items and returns the next one.

</details>

<details>
<summary>Show solution</summary>

```rust
/// Exercise 4: yields the first item, then every `n`th item after it.
pub struct EveryNth<I> {
    inner: I,
    n: usize,
    first: bool,
}

impl<I: Iterator> Iterator for EveryNth<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        if self.first {
            self.first = false;
            self.inner.next()
        } else {
            self.inner.nth(self.n - 1) // skip n - 1, return the next
        }
    }
}

/// Exercise 4: an extension trait that adds `every_nth` to every iterator.
pub trait MyIterExt: Iterator + Sized {
    /// Panics if `n` is 0.
    fn every_nth(self, n: usize) -> EveryNth<Self> {
        assert!(n > 0, "n must be at least 1");
        EveryNth {
            inner: self,
            n,
            first: true,
        }
    }
}

impl<I: Iterator> MyIterExt for I {} // blanket impl: every iterator gets the method
```

▶ Checked by `cargo test -p advanced-04-closures-iterators --features solutions`: this is exercise 4 in [src/solutions.rs](src/solutions.rs).

This is the pattern std itself and crates like itertools use: a generic wrapper struct that implements `Iterator`, plus a trait with a provided method and a blanket impl, so the method shows up on every iterator once the trait is in scope (see the [traits deep dive](../02-traits-generics/README.md) for blanket impls).

</details>

<a id="s10"></a>

## Recap cheat sheet

- **A closure is a struct:** one field per capture, plus compiler-written `Fn` trait impls. Its size is the size of its captures; every closure has a unique type.
- **Capture mode** is chosen per place from the body: read means `&`, mutate means `&mut`, move out means by value. Edition 2021+ captures fields separately, except through a type with `Drop` when moving.
- **Trait selection** also follows the body: moving out of the state gives `FnOnce` only, mutating gives `FnMut`, otherwise `Fn`.
- **`move`** changes how captures are taken, never which trait is implemented. Moving a reference copies the reference.
- **Bounds for APIs:** take the weakest you can call: `FnOnce` for once, `FnMut` for many sequential calls, `Fn` for shared or concurrent calls.
- **Iterators are lazy and pull-based:** one item at a time flows through the whole chain; nothing runs without a consumer.
- **Custom iterators** need only `next`; add `size_hint`, `DoubleEndedIterator`, `ExactSizeIterator` and `FusedIterator` when their contracts hold.

| Error or situation | Meaning | Fix |
|---|---|---|
| E0373 | A closure that may outlive the function borrows a local | `move`, plus clone or `Arc::clone` beforehand; or `thread::scope` |
| E0382 on a closure call | A `FnOnce`-only closure called twice | Do not move out in the body (clone, or borrow instead) |
| E0596 on a call | Calling a `FnMut` needs a mutable binding | `let mut f` or `mut f: F` |
| E0525 | Closure kind (inferred from its body) is weaker than the bound | Change the body, or relax the bound |
| E0594 / E0507 inline | Inline closure at an `Fn` bound mutates or moves its captures | Same as E0525: the bound decided the kind first |
| E0502 / E0499 / E0506 | A live closure holds a borrow of the variable | End the closure's use earlier, or narrow its captures |
| E0308 with closures | Two closures, two types | `Box<dyn Fn>`, or no captures so both coerce to `fn` |
| E0283 on `sum` | The output type of `sum` or `collect` is unknown | Annotate the binding or use turbofish |
| Unused `Map` warning | An adapter chain was never consumed | `for` loop, `for_each`, or a consumer |

**Quiz:** Final check. Predict: what is `seen` after this runs?

```rust
let mut seen = 0;
let first_big = (1..=10).map(|x| { seen += 1; x * x }).find(|&sq| sq > 20);
assert_eq!(first_big, Some(25));
println!("seen = {seen}");
```

- **A.** 10, because `map` runs over the whole range first
- **B.** 5
- **C.** It does not compile: `seen` is borrowed mutably by the closure while it is printed

<details>
<summary>Answer</summary>

**B.** 5

Right. `find` pulls items one at a time and stops at the first match, 25, which comes from the fifth item. The `map` closure has run exactly five times. The mutable borrow of `seen` ends when the chain is consumed, so printing it afterwards is fine.

▶ Run: `cargo run -p advanced-04-closures-iterators --example quiz_s10_find_stops_early`

</details>

---

Further reading: [The Book, chapter 13: closures and iterators](https://doc.rust-lang.org/book/ch13-00-functional-features.html) · [Reference: closure types](https://doc.rust-lang.org/reference/types/closure.html) · [Reference: closure expressions](https://doc.rust-lang.org/reference/expressions/closure-expr.html) · [std::iter module docs](https://doc.rust-lang.org/std/iter/index.html) · [std::ops::FnMut](https://doc.rust-lang.org/std/ops/trait.FnMut.html) · [Edition guide: disjoint capture in closures](https://doc.rust-lang.org/edition-guide/rust-2021/disjoint-capture-in-closures.html) · [Edition guide: RPIT lifetime capture rules](https://doc.rust-lang.org/edition-guide/rust-2024/rpit-lifetime-capture.html) · [Error index: E0525](https://doc.rust-lang.org/error_codes/E0525.html)

[Back to the Advanced Rust overview](../README.md)

[Next: Smart pointers and interior mutability](../05-smart-pointers/README.md)
