*Rust Basics · Deep dive 6 of 12*

# Borrowing and references

How `&` and `&mut` work, what the borrow checker actually tracks, and how to read its errors. Every code block is backed by a file in this crate that is checked with rustc 1.97 on the 2024 edition; you can also paste any of them into the [Rust Playground](https://play.rust-lang.org/).

**Sections:** [1 · & and &mut](#s1) · [2 · Non-lexical lifetimes](#s2) · [3 · Reborrowing](#s3) · [4 · Dangling references](#s4) · [5 · Slices and auto-deref](#s5) · [6 · Lifetimes intro](#s6) · [7 · Exercises](#s7) · [8 · Cheat sheet](#s8)

## How to use this lesson

- Every runnable code block is an example in [`examples/`](examples/). The line under each block gives the command, for example `cargo run -p basics-06-borrowing --example s01_shared_and_exclusive`.
- Every block that is meant to fail to compile is a file in [`snippets/`](snippets/) whose header names the error it must produce. To see the full compiler message, run `rustc --edition 2024 snippets/<name>.rs`.
- The exercises are in [`src/exercises.rs`](src/exercises.rs). Run `cargo test -p basics-06-borrowing` until it passes. Reference solutions are in [`src/solutions.rs`](src/solutions.rs) (`cargo test -p basics-06-borrowing --features solutions`).
- `cargo xtask check course/01-basics/06-borrowing` checks every example, snippet and test of this lesson.

<a id="s1"></a>

## &T, &mut T and the aliasing XOR mutability rule

A reference is a non-owning pointer that the compiler proves is valid. There are exactly two kinds:

- `&T`, a **shared** reference: read-only, and you may have as many as you like. `&T` is `Copy`.
- `&mut T`, an **exclusive** reference: read and write, and while it is live nothing else may read or write the value. `&mut T` is *not* `Copy`; it is moved or reborrowed (Section 3).

The rule the borrow checker enforces is **aliasing XOR mutability**: at any point, a value has either any number of live `&T` or exactly one live `&mut T`, never both. "Mutable" really means "unique". That one rule rules out data races, iterator invalidation and use-after-free, and it lets the compiler tell LLVM that a `&mut` doesn't alias anything.

```rust
fn len(s: &String) -> usize { s.len() }  // read-only access
fn bump(n: &mut i32) { *n += 1; }        // write through the reference

fn main() {
    let mut x = 10;
    let r1 = &x;                   // shared borrow
    let r2 = &x;                   // any number may coexist
    println!("{r1} {r2} {}", *r1 + 1); // 10 10 11
    bump(&mut x);                  // exclusive borrow, over when bump returns
    let m = &mut x;
    *m *= 2;                       // * names the target: assign to x, not to m
    println!("{x}");               // 22
}
```

▶ Run: `cargo run -p basics-06-borrowing --example s01_shared_and_exclusive`

### The \* operator

`*r` is the place the reference points to. You need it to **assign** through a reference (`*n += 1`) and to **copy a value out** (`let y = *m;` works for `Copy` types). You often don't need it elsewhere: `println!` formats through references, comparison operators are implemented for references, and method calls auto-deref (Section 5). `*r1 + 1` needs the star because you're doing arithmetic on the `i32`, though `r1 + 1` would also compile, since `Add` is implemented for `&i32`.

> `let mut r = &x;` and `let r = &mut x;` mean different things. The first makes the *binding* `r` reassignable (it can point somewhere else later) but still read-only. The second lets you mutate `x` through `r`. Taking `&mut x` requires `x` itself to be declared `let mut`.

**Quiz:** What does rustc say about this?

```rust
let x = 5;
let m = &mut x;
*m += 1;
```

- **A.** It compiles: `&mut` grants mutation by itself
- **B.** error[E0596]: cannot borrow `x` as mutable, as it is not declared as mutable
- **C.** error[E0499]: cannot borrow `x` as mutable more than once

<details>
<summary>Answer</summary>

**B.** error[E0596]: cannot borrow `x` as mutable, as it is not declared as mutable

Right. A mutable borrow can only be taken from a mutable place. The fix is `let mut x = 5;`, and the compiler suggests exactly that.

▶ Must fail with E0596: [snippets/quiz_s01_mut_borrow_of_immutable.rs](snippets/quiz_s01_mut_borrow_of_immutable.rs)

</details>

**Quiz:** Which line fails?

```rust
let a = 1;
let b = 2;
let mut r = &a;   // line A
r = &b;           // line B
*r = 3;           // line C
```

- **A.** Line B: you can't reassign a reference
- **B.** Line C: error[E0594], cannot assign to `*r`, which is behind a `&` reference
- **C.** None, because `r` is `mut`

<details>
<summary>Answer</summary>

**B.** Line C: error[E0594], cannot assign to `*r`, which is behind a `&` reference

Right. `let mut r` makes the binding reassignable, so line B is fine. But `r` is still a `&i32`, so writing through it is E0594.

▶ Must fail with E0594: [snippets/quiz_s01_assign_through_shared.rs](snippets/quiz_s01_assign_through_shared.rs)

</details>

### Pitfalls

- Thinking `mut` on a binding and `&mut` are the same thing. They're independent.
- Forgetting `*` when assigning: `n += 1` with `n: &mut i32` is a type error (E0368, binary assignment on `&mut i32`; see [snippets/s01_forgot_deref.rs](snippets/s01_forgot_deref.rs)). The compiler suggests the `*`.
- Reading `&mut` as "mutable pointer" in the C sense. Read it as "unique access" and the rules make sense.

<a id="s2"></a>

## Non-lexical lifetimes: a borrow ends at its last use

The borrow checker is *non-lexical* (NLL, introduced with the 2018 edition and used in every edition today): a borrow is live from where it's created to the **last place it's used**, not to the closing brace of its scope. So the order of uses matters, not where variables are declared.

```rust
// Compiles: `first` is last used before the push.
let mut v = vec![1, 2, 3];
let first = &v[0];
println!("{first}");   // last use of `first`: the shared borrow ends here
v.push(4);             // &mut v is fine now
println!("{v:?}");     // [1, 2, 3, 4]
```

▶ Run: `cargo run -p basics-06-borrowing --example s02_borrow_ends_at_last_use`

```rust
// Doesn't compile: swap the last two lines.
let mut v = vec![1, 2, 3];
let first = &v[0];     // immutable borrow occurs here
v.push(4);             // mutable borrow occurs here
println!("{first}");   // immutable borrow later used here
// error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
```

▶ Must fail with E0502: [snippets/s02_use_after_push.rs](snippets/s02_use_after_push.rs)

This isn't pedantry: `push` may reallocate the buffer, which would leave `first` pointing at freed memory. The same structure gives you the other common errors:

```rust
let mut x = 5;
let r = &x;
x += 1;              // error[E0506]: cannot assign to `x` because it is borrowed
println!("{r}");
```

▶ Must fail with E0506: [snippets/s02_assign_while_borrowed.rs](snippets/s02_assign_while_borrowed.rs)

```rust
let mut s = String::from("a");
let r1 = &mut s;
let r2 = &mut s;    // error[E0499]: cannot borrow `s` as mutable more than once at a time
r1.push('b');
r2.push('c');
```

▶ Must fail with E0499: [snippets/s02_two_mutable_borrows.rs](snippets/s02_two_mutable_borrows.rs)

### Iterator invalidation, caught at compile time

The classic C++ bug, pushing to a vector while iterating over it, is a borrow error in Rust. `for x in &v` holds a shared borrow of `v` for the whole loop, because the iterator is used on every iteration.

```rust
let mut v = vec![1, 2, 3];
for x in &v {             // immutable borrow, live for the whole loop
    if *x == 2 {
        v.push(*x);         // error[E0502]: cannot borrow `v` as mutable
    }                       //   because it is also borrowed as immutable
}
```

▶ Must fail with E0502: [snippets/s02_iterator_invalidation.rs](snippets/s02_iterator_invalidation.rs)

Two common fixes: loop over indices (each `v[i]` is a short borrow that ends immediately), or collect what you want to add first and extend afterwards.

```rust
// Fix 1: indices. The range 0..v.len() is computed once, so new items aren't visited.
let mut v3 = vec![1, 2, 3];
for i in 0..v3.len() { if v3[i] == 2 { v3.push(99); } }
println!("{v3:?}");   // [1, 2, 3, 99]

// Fix 2: collect, then mutate. The shared borrow ends when collect() returns.
let mut v2 = vec![1, 2, 3];
let extra: Vec<i32> = v2.iter().filter(|&&x| x % 2 == 1).map(|x| x * 10).collect();
v2.extend(extra);
println!("{v2:?}");   // [1, 2, 3, 10, 30]
```

▶ Run: `cargo run -p basics-06-borrowing --example s02_iterator_invalidation_fixes`

> **Two-phase borrows.** `v.push(v.len())` compiles even though `push` takes `&mut v` and the argument reads `v`. For method-call autorefs the compiler reserves the `&mut` first, evaluates the arguments, and only then activates it. It's a narrow special case, not a loophole in the rule. (Run it: `cargo run -p basics-06-borrowing --example s02_two_phase_borrow`.)

**Quiz:** Does this compile?

```rust
let mut v = vec![1, 2, 3];
let total: i32 = v.iter().sum();
let last = v.last().unwrap();
v.push(total);
println!("{last}");
```

- **A.** Yes: `total` is an owned `i32`, so no borrow is held
- **B.** No: error[E0502], because `last` is a `&i32` used after the push

<details>
<summary>Answer</summary>

**B.** No: error[E0502], because `last` is a `&i32` used after the push

Right. `total` is fine (the iterator's borrow ended when `sum` returned), but `last()` returns `Option<&i32>`, and that reference is used after `push`. Moving the `println!` above the push, or writing `let last = *v.last().unwrap();` to copy the value, fixes it.

▶ Must fail with E0502: [snippets/quiz_s02_last_after_push.rs](snippets/quiz_s02_last_after_push.rs)

</details>

**Quiz:** And this one?

```rust
let mut s = String::from("hi");
let r = &s;
println!("{r}");
let m = &mut s;
m.push('!');
println!("{s}");
```

- **A.** Yes, prints "hi" then "hi!"
- **B.** No: `r` and `m` are both in scope until the end of the block

<details>
<summary>Answer</summary>

**A.** Yes, prints "hi" then "hi!"

Right. Scope doesn't matter, last use does. `r` is last used on line 3, `m` on line 5, and the final `println!` takes a fresh shared borrow after `m` is dead.

▶ Run: `cargo run -p basics-06-borrowing --example quiz_s02_scope_vs_last_use`

</details>

### Pitfalls

- Values with a `Drop` impl that hold a borrow (a `MutexGuard`, a `Ref` from `RefCell`) are "used" at the end of scope when they're dropped, so NLL can't shorten them. Use an inner block or `drop(guard)`.
- Getting a reference through a method (`v.last()`, `map.get(k)`) borrows the whole collection, not one element.

<a id="s3"></a>

## Reborrowing

If `&mut T` isn't `Copy`, why can you pass the same `&mut` to a function twice? Because the compiler inserts a **reborrow**: it passes `&mut *r`, a new, shorter-lived exclusive borrow derived from `r`. While the reborrow is live, `r` is frozen. When it ends, `r` is usable again.

```rust
fn bump(n: &mut i32) { *n += 1; }

let mut n = 0;
let r = &mut n;
bump(r);              // implicitly bump(&mut *r)
bump(r);              // r still usable
let r3 = &mut *r;     // explicit reborrow: r is frozen while r3 is live
*r3 += 10;            // last use of r3
*r += 1;              // r is back
println!("{n}");      // 13
```

▶ Run: `cargo run -p basics-06-borrowing --example s03_reborrow`

Implicit reborrowing happens where the compiler *already knows* the target type is `&mut T`: function arguments with a concrete `&mut` parameter, method receivers, and `let` bindings with an explicit type. It does **not** happen when the type is inferred. Then the reference is moved:

```rust
let mut a = 1;
let p = &mut a;
let q = p;               // inferred type: p is MOVED into q
*q += 1;
*p += 1;               // error[E0382]: use of moved value: `p`
```

▶ Must fail with E0382: [snippets/s03_inferred_type_moves.rs](snippets/s03_inferred_type_moves.rs)

```rust
let mut a = 1;
let p = &mut a;
let q: &mut i32 = p;     // annotated: reborrow, compiles
*q += 1;
*p += 1;
println!("{a}");        // 3
```

▶ Run: `cargo run -p basics-06-borrowing --example s03_annotated_type_reborrows`

A generic parameter is the inferred case too: in `takes(r)` the type `T` is inferred as `&mut i32`, so `r` is moved and a later `*r` is E0382. The compiler's own help suggests the fix, an explicit reborrow:

```rust
fn takes<T>(_: T) {}

let mut n = 1;
let r = &mut n;
takes(r);        // T = &mut i32 is inferred: r is moved
*r += 1;         // error[E0382]: use of moved value: `r`
// fix: takes(&mut *r);
```

▶ Must fail with E0382: [snippets/s03_generic_param_moves.rs](snippets/s03_generic_param_moves.rs)

The fixed version: `cargo run -p basics-06-borrowing --example s03_explicit_reborrow_generic`.

You can also take a *shared* reborrow, `&*m`, from a `&mut`. While it's live, `m` is downgraded to read-only:

```rust
let mut s = String::from("hi");
let m = &mut s;
let shared = &*m;
m.push('!');         // error[E0502]: cannot borrow `*m` as mutable because
println!("{shared}"); //   it is also borrowed as immutable
```

▶ Must fail with E0502: [snippets/s03_shared_reborrow_freezes.rs](snippets/s03_shared_reborrow_freezes.rs)

### You can't move out of a reference

A reference only borrows, so it can't give away ownership of its target. `fn take(v: &mut Vec<i32>) -> Vec<i32> { *v }` is error[E0507], "cannot move out of `*v` which is behind a mutable reference" ([snippets/s03_move_out_of_reference.rs](snippets/s03_move_out_of_reference.rs)). With `&mut` you can swap something else in instead:

```rust
use std::mem;
fn take_all(v: &mut Vec<i32>) -> Vec<i32> { mem::take(v) }  // leaves Vec::new()
fn swap_name(name: &mut String, new: &str) -> String {
    mem::replace(name, new.to_string())                         // returns the old value
}
```

▶ Run: `cargo run -p basics-06-borrowing --example s03_mem_take_replace`

**Quiz:** Which version compiles?

```rust
// (A)
let p = &mut a;
let q = p;
*q += 1;
*p += 1;

// (B)
let p = &mut a;
let q: &mut i32 = p;
*q += 1;
*p += 1;
```

- **A.** Both, they're the same code
- **B.** Only B
- **C.** Neither: two `&mut` to `a` is always E0499

<details>
<summary>Answer</summary>

**B.** Only B

Right. With the annotation the compiler knows the target is `&mut i32` and reborrows, so `p` comes back after `q`'s last use. Without it, `q`'s type is inferred and `p` is moved, so A is E0382.

▶ Version A must fail with E0382: [snippets/s03_inferred_type_moves.rs](snippets/s03_inferred_type_moves.rs). Version B runs: `cargo run -p basics-06-borrowing --example s03_annotated_type_reborrows`.

</details>

### Pitfalls

- Generic functions taking `T` or `impl Trait` move a `&mut` argument instead of reborrowing. Pass `&mut *r`.
- Returning a reborrow from a function extends it: if `fn get(&mut self) -> &mut X`, `self` stays frozen as long as the result is used.

<a id="s4"></a>

## Dangling references are compile errors

A reference must never outlive its referent. Rust has no garbage collector to keep the value alive, so the compiler rejects any program where that could happen. There are three errors you'll meet constantly.

### E0106: missing lifetime specifier

```rust
fn dangle() -> &String {   // error[E0106]: missing lifetime specifier
    let s = String::from("hi");
    &s
}
```

▶ Must fail with E0106: [snippets/s04_dangle_missing_lifetime.rs](snippets/s04_dangle_missing_lifetime.rs)

A returned reference has to borrow from *something*. With no reference parameters, there's nothing it could borrow from except a `'static` value, so the compiler asks you to say which. If you "fix" it by writing `-> &'static String`, you get the real problem instead:

```rust
fn dangle() -> &'static String {
    let s = String::from("hi");
    &s                     // error[E0515]: cannot return reference to local variable `s`
}
```

▶ Must fail with E0515: [snippets/s04_dangle_static.rs](snippets/s04_dangle_static.rs)

`s` is dropped when the function returns. The fix is to return the owned value: `fn no_dangle() -> String`.

### E0597: borrowed value does not live long enough

```rust
let r;
{
    let x = 5;
    r = &x;           // borrowed value does not live long enough
}                     // `x` dropped here while still borrowed
println!("{r}");    // borrow later used here
// error[E0597]: `x` does not live long enough
```

▶ Must fail with E0597: [snippets/s04_does_not_live_long_enough.rs](snippets/s04_does_not_live_long_enough.rs)

Note that NLL still matters: delete the `println!` and this compiles, because `r` is never used after `x` dies.

**Quiz:** What happens with the E0597 example if you remove the final `println!`?

- **A.** It compiles (with warnings that `r` is never used)
- **B.** Still E0597, because `r` outlives `x` lexically
- **C.** It compiles, and `r` silently points at freed stack memory

<details>
<summary>Answer</summary>

**A.** It compiles (with warnings that `r` is never used)

Right. A borrow only has to be valid where it's used. If `r` is never read after `x` is dropped, there's nothing dangerous. The compiler only warns: "variable `r` is assigned to, but never used" and "value assigned to `r` is never read".

▶ Compiles with a warning: [snippets/quiz_s04_unused_borrow_warns.rs](snippets/quiz_s04_unused_borrow_warns.rs)

</details>

**Quiz:** You write `fn make() -> &str { let s = String::from("x"); &s }`. What's the right fix?

- **A.** Annotate it as `-> &'static str`
- **B.** Return `String` and let the caller own it
- **C.** Add a lifetime parameter: `fn make<'a>() -> &'a str`

<details>
<summary>Answer</summary>

**B.** Return `String` and let the caller own it

Right. The string is created inside the function, so ownership has to leave with it. Lifetime annotations describe relationships between borrows; they can't make a local live longer.

</details>

### Pitfalls

- Treating lifetime annotations as a way to silence errors. If the data is created inside the function, return it owned.
- `Box::leak` really does give you `&'static`, by leaking memory forever. It's rarely what you want.

<a id="s5"></a>

## Slices, deref coercion and auto-ref in method calls

A **slice** is a borrowed view into contiguous data: `&[T]` for elements, `&str` for UTF-8 text. Both are *fat pointers*, a data pointer plus a length (two words). A `&String`, by contrast, points at the `String` struct (pointer, capacity, length), which points at the bytes: one more indirection, and it can only refer to a whole `String`.

```rust
fn count_a(s: &str) -> usize { s.chars().filter(|&c| c == 'a').count() }
fn sum(xs: &[i32]) -> i32 { xs.iter().sum() }

let owned = String::from("banana");
let boxed: Box<String> = Box::new(String::from("aardvark"));
assert_eq!(count_a(&owned), 3);        // &String      -> &str        (deref coercion)
assert_eq!(count_a("abracadabra"), 5); // a literal is already &'static str
assert_eq!(count_a(&boxed), 3);        // &Box<String> -> &String -> &str (chained)
assert_eq!(count_a(&owned[1..4]), 2);  // a sub-slice: "ana"

let v = vec![1, 2, 3, 4];
assert_eq!(sum(&v), 10);               // &Vec<i32>    -> &[i32]
assert_eq!(sum(&[10, 20, 30]), 60);    // &[i32; 3]    -> &[i32]      (unsized coercion)
assert_eq!(sum(&v[1..]), 9);
```

▶ Run: `cargo run -p basics-06-borrowing --example s05_slices_and_deref_coercion`

**Deref coercion**: when a `&U` is passed where a `&T` is expected and `U: Deref<Target = T>`, the compiler inserts the derefs for you, as many as needed. `String: Deref<Target = str>` and `Vec<T>: Deref<Target = [T]>`. That's why **`&str` beats `&String` as a parameter type**: a `&str` parameter accepts `&String`, `&Box<String>`, literals and sub-slices; a `&String` parameter accepts only a `&String`. The same goes for `&[T]` over `&Vec<T>`. (Clippy flags the latter as `ptr_arg`.)

> String slice ranges are **byte** offsets. `&s[0..1]` on `"é"` panics at run time because byte 1 isn't on a char boundary ("end byte index 1 is not a char boundary; it is inside 'é' (bytes 0..2 of string)"; see `cargo run -p basics-06-borrowing --example s05_byte_offset_panic`). Use `char_indices`, `find` or `split` to get valid offsets.

A mutable slice `&mut [T]` lets you change elements in place but not the length, which is a good signal to callers:

```rust
fn add_one_all(v: &mut [i32]) { for x in v.iter_mut() { *x += 1; } }
let mut nums = vec![1, 2, 3];
add_one_all(&mut nums);      // &mut Vec<i32> -> &mut [i32]
println!("{nums:?}");         // [2, 3, 4]
```

▶ Run: `cargo run -p basics-06-borrowing --example s05_mut_slice`

### Auto-ref and auto-deref for method receivers

The `.` operator does more work than function arguments do. For `recv.method()`, the compiler tries the receiver type `T`, then `&T`, then `&mut T`; if nothing matches, it dereferences once (`*T`) and tries again, repeating through `Deref` impls, with an unsized step (array to slice) at the end. That's why you never write `(&mut c).inc()` or `(**rrc).get()`.

```rust
struct Counter { n: u32 }
impl Counter {
    fn get(&self) -> u32 { self.n }
    fn inc(&mut self) { self.n += 1; }
}

let mut c = Counter { n: 0 };
c.inc();                    // auto-ref:    Counter::inc(&mut c)
let rc = &mut c;
rc.inc();                   // reborrow:    Counter::inc(&mut *rc)
let rrc = &&c;
assert_eq!(rrc.get(), 2);   // auto-deref:  Counter::get(*rrc)
let bx = Box::new(Counter { n: 7 });
assert_eq!(bx.get(), 7);    // through Deref for Box
let s = String::from("hi");
assert_eq!(s.to_uppercase(), "HI"); // str::to_uppercase, found via String: Deref<Target = str>
```

▶ Run: `cargo run -p basics-06-borrowing --example s05_auto_ref_deref`

**Quiz:** Given `fn f(s: &String) -> usize`, what does `f("lit")` do?

- **A.** Compiles: the literal is coerced to `&String`
- **B.** error[E0308]: mismatched types
- **C.** Compiles but allocates a temporary `String`

<details>
<summary>Answer</summary>

**B.** error[E0308]: mismatched types

Right. Deref coercion only goes from the smart pointer to its target (`&String` to `&str`), never back. A `&str` has no `String` behind it to point at. Changing the parameter to `&str` makes both calls work.

▶ Must fail with E0308: [snippets/quiz_s05_string_param_literal.rs](snippets/quiz_s05_string_param_literal.rs)

</details>

**Quiz:** With the `Counter` above, what does this do?

```rust
let c = Counter { n: 0 };
c.inc();
```

- **A.** Compiles, since auto-ref takes `&mut c` for you
- **B.** error[E0596]: cannot borrow `c` as mutable, as it is not declared as mutable

<details>
<summary>Answer</summary>

**B.** error[E0596]: cannot borrow `c` as mutable, as it is not declared as mutable

Right. Auto-ref inserts the `&mut` but doesn't relax any rules: you still need a mutable place to borrow from.

▶ Must fail with E0596: [snippets/quiz_s05_inc_on_immutable.rs](snippets/quiz_s05_inc_on_immutable.rs)

</details>

### Pitfalls

- Auto-ref applies only to the method receiver. For ordinary arguments you write `&` or `&mut` yourself, and only deref coercion helps.
- Deref coercion doesn't kick in inside generic positions: a `fn g<T: AsRef<str>>(t: T)` uses trait bounds instead.

<a id="s6"></a>

## Lifetimes: elision and a first explicit 'a

A lifetime is the compiler's name for "the region of code where this borrow must be valid". You've already used them everywhere; they were just inferred. Inside function bodies the compiler infers everything. In **signatures** it needs to know how output references relate to input references, because callers type-check against the signature alone.

### The three elision rules

1. Each elided lifetime in a parameter gets its own distinct lifetime parameter.
2. If there is exactly one input lifetime, it's assigned to every elided output lifetime.
3. If there are several input lifetimes but one of them is `&self` or `&mut self`, the lifetime of `self` is assigned to every elided output lifetime.

If an elided output lifetime is still unresolved after that, you get E0106. So `fn first_word(s: &str) -> &str` is fine (rule 2: the result borrows from `s`), but this isn't:

```rust
fn longest(x: &str, y: &str) -> &str {   // error[E0106]: missing lifetime specifier
    if x.len() > y.len() { x } else { y }
}
```

▶ Must fail with E0106: [snippets/s06_longest_missing_lifetime.rs](snippets/s06_longest_missing_lifetime.rs)

Two inputs, no `self`: the compiler won't guess whether the result borrows from `x`, `y` or both. You say it explicitly:

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

let a = String::from("long string");
{
    let b = String::from("xyz");
    let r = longest(a.as_str(), b.as_str());
    println!("{r}");          // long string: used while both are alive, fine
}
```

▶ Run: `cargo run -p basics-06-borrowing --example s06_longest`

Read `'a` as a constraint, not a duration you choose: "the result is valid only where *both* inputs are still borrowed". At the call site the compiler picks `'a` as the overlap, so the result can't be used after the shorter-lived argument dies, even if at run time it happened to return the longer one:

```rust
let a = String::from("long string");
let result;
{
    let b = String::from("xyz");
    result = longest(a.as_str(), b.as_str()); // error[E0597]: `b` does not live long enough
}
println!("{result}");
```

▶ Must fail with E0597: [snippets/s06_result_outlives_b.rs](snippets/s06_result_outlives_b.rs)

If the result really only depends on one argument, say so, and the other one is freed from the constraint: `fn first<'a>(x: &'a str, y: &str) -> &'a str { x }` compiles with the same call shape and prints `long string` (`cargo run -p basics-06-borrowing --example s06_first_ignores_second`).

> Rule 3 cuts both ways. `fn pick(&self, other: &str) -> &str { other }` fails with "lifetime may not live long enough" (an error without a code), because elision tied the result to `self`, not `other`. Write `fn pick<'a>(&self, other: &'a str) -> &'a str`, which is also what the compiler suggests. See [snippets/s06_elided_self_lifetime.rs](snippets/s06_elided_self_lifetime.rs).

**Quiz:** Which signature needs an explicit lifetime to compile?

- **A.** `fn trim_end(s: &str) -> &str`
- **B.** `fn name(&self, prefix: &str) -> &str` returning a field of `self`
- **C.** `fn pick(a: &[i32], b: &[i32]) -> &i32`

<details>
<summary>Answer</summary>

**C.** `fn pick(a: &[i32], b: &[i32]) -> &i32`

Right. Two reference inputs and no `self`, so neither rule 2 nor rule 3 applies, and it's E0106. The first uses rule 2, the second rule 3.

▶ Must fail with E0106: [snippets/quiz_s06_two_inputs_need_lifetime.rs](snippets/quiz_s06_two_inputs_need_lifetime.rs)

</details>

### Interior mutability, briefly

Sometimes you genuinely need to mutate through a shared reference: a cache, a counter, a graph with shared nodes. `std::cell` provides types that move the check elsewhere. `Cell<T>` lets you `get`/`set` `Copy` values through `&` without ever handing out a reference to the inside. `RefCell<T>` enforces aliasing XOR mutability **at run time**: `borrow()` and `borrow_mut()` return guards, and a conflicting borrow panics instead of failing to compile.

```rust
use std::cell::{Cell, RefCell};
let hits = Cell::new(0);
let (r1, r2) = (&hits, &hits);       // two shared refs...
r1.set(r1.get() + 1);
r2.set(r2.get() + 1);                // ...both mutate
println!("{}", hits.get());          // 2

let log = RefCell::new(Vec::new());
log.borrow_mut().push("a");         // guard dropped at end of statement
println!("{:?}", log.borrow());     // ["a"]
// let g1 = log.borrow_mut(); let g2 = log.borrow_mut();  // panics: already borrowed
```

▶ Run: `cargo run -p basics-06-borrowing --example s06_cell_refcell`

That's all you need for now. Details, and when to reach for them, are in the [std::cell documentation](https://doc.rust-lang.org/std/cell/index.html) and the Book's chapter on [interior mutability](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html).

**Quiz:** Two `borrow_mut()` guards on the same `RefCell` alive at once. What happens?

- **A.** error[E0499] at compile time
- **B.** It compiles, then panics at run time with a "RefCell already borrowed" message
- **C.** Both guards work; RefCell has no rules

<details>
<summary>Answer</summary>

**B.** It compiles, then panics at run time with a "RefCell already borrowed" message

Right. `borrow_mut` takes `&self`, so the compiler sees only shared borrows. RefCell keeps a borrow counter and panics on the conflict. Use `try_borrow_mut` if you want a `Result` instead.

▶ Run (it panics on purpose): `cargo run -p basics-06-borrowing --example quiz_s06_refcell_double_borrow`

</details>

### Pitfalls

- Putting the same `'a` on every reference by reflex. Tie the output only to the inputs it actually borrows from.
- Reaching for `RefCell` to silence the borrow checker. It trades a compile error for a possible panic; restructure first.

<a id="s7"></a>

## Exercises

Ordered from warm-up to harder. Each exercise is a function with a `todo!()` body in [`src/exercises.rs`](src/exercises.rs). Fill them in and check your work with:

```sh
cargo test -p basics-06-borrowing
```

The reference solutions are in [`src/solutions.rs`](src/solutions.rs); `cargo test -p basics-06-borrowing --features solutions` runs the same tests against them. Try each exercise before opening its solution.

### 1. Fix the borrow [Level 1]

Make this compile without moving the `push` and without cloning the whole vector. In the crate it is `first_then_push(scores, extra) -> (i32, Vec<i32>)`, which returns the first score as it was before the push, and the vector after it.

```rust
let mut scores = vec![10, 20];
let top = &scores[0];
scores.push(30);
println!("{top} {scores:?}");
```

▶ Must fail with E0502: [snippets/s07_ex1_start.rs](snippets/s07_ex1_start.rs)

<details>
<summary>Hint</summary>

Which error is this, and does `top` really need to be a reference? `i32` is `Copy`.

</details>

<details>
<summary>Show solution</summary>

```rust
let mut scores = vec![10, 20];
let top = scores[0];          // copy the i32 out instead of borrowing
scores.push(30);
println!("{top} {scores:?}");  // 10 [10, 20, 30]
```

The original was E0502: the shared borrow `top` was used after the mutable borrow for `push`. The tested version is `first_then_push` in [src/solutions.rs](src/solutions.rs).

</details>

### 2. A borrowing search [Level 2]

Write `fn largest(xs: &[i32]) -> Option<&i32>` returning a reference to the largest element, or `None` for an empty slice. Which elision rule makes the signature legal?

<details>
<summary>Hint</summary>

`xs.first()?` gives you a starting `&i32` or returns `None`. Comparing two `&i32` with `>` works directly.

</details>

<details>
<summary>Show solution</summary>

```rust
fn largest(xs: &[i32]) -> Option<&i32> {
    let mut best = xs.first()?;
    for x in xs { if x > best { best = x; } }
    Some(best)
}
// largest(&[3, 9, 2]) == Some(&9), largest(&[]) == None
```

Rule 2: there's exactly one input lifetime, so the output `&i32` borrows from `xs`. The strict `>` keeps the *first* of several equal maxima; `xs.iter().max()` would return the last one, and the tests check for the first. Tested in [src/solutions.rs](src/solutions.rs).

</details>

### 3. Grow while scanning [Level 3]

Write `fn dup_evens(v: &mut Vec<i32>)` that appends a copy of every even element that was in the vector at the start. `[1, 2, 3, 4]` becomes `[1, 2, 3, 4, 2, 4]`. A `for x in v.iter()` loop that pushes won't compile; say why, then write a version that does.

<details>
<summary>Hint</summary>

The iterator holds a shared borrow of `*v` across the whole loop (E0502). Fix the length first and use indices, copying each value out before pushing.

</details>

<details>
<summary>Show solution</summary>

```rust
fn dup_evens(v: &mut Vec<i32>) {
    let n = v.len();               // only scan the original elements
    for i in 0..n {
        if v[i] % 2 == 0 {
            let x = v[i];            // copy out: the short borrow ends here
            v.push(x);              // implicit reborrow of *v
        }
    }
}
```

(`v.push(v[i])` also compiles, thanks to two-phase borrows, but the explicit copy shows what's going on.) Tested in [src/solutions.rs](src/solutions.rs).

</details>

### 4. Two results, one source [Level 4]

Write `fn split_first_word(s: &str) -> (&str, &str)` returning the first word and the rest (after the first space). `"hello brave new world"` gives `("hello", "brave new world")`; a string with no space gives `(s, "")`. Then explain why `fn pick(a: &str, b: &str) -> (&str, &str)` does not compile as written.

<details>
<summary>Hint</summary>

`s.find(' ')` gives a byte index; a space is one byte, so `i + 1` is a valid char boundary.

</details>

<details>
<summary>Show solution</summary>

```rust
fn split_first_word(s: &str) -> (&str, &str) {
    match s.find(' ') {
        Some(i) => (&s[..i], &s[i + 1..]),
        None => (s, ""),      // "" is &'static str, which coerces to the shorter lifetime
    }
}
```

Rule 2 assigns `s`'s lifetime to both outputs (tested in [src/solutions.rs](src/solutions.rs)). `pick` has two input lifetimes and no `self`, so the outputs are unresolved: E0106, "missing lifetime specifiers" ([snippets/s07_ex4_pick_needs_lifetimes.rs](snippets/s07_ex4_pick_needs_lifetimes.rs)). Write `fn pick<'a, 'b>(a: &'a str, b: &'b str) -> (&'a str, &'b str)` (or whatever relationship is actually true).

</details>

<a id="s8"></a>

## Recap cheat sheet

- **Rule:** many `&T` *or* one `&mut T`, and no reference outlives its value.
- **NLL:** a borrow lasts until its last use (or until a guard with `Drop` is dropped).
- **Reborrow:** passing `r: &mut T` where `&mut T` is expected becomes `&mut *r`; inferred or generic targets move it instead.
- **Parameters:** take `&str` over `&String` and `&[T]` over `&Vec<T>`; deref coercion does the rest.
- **Methods:** the receiver is auto-referenced and auto-dereferenced; arguments aren't.
- **Elision:** one input lifetime, or `&self`, decides the output; otherwise write `'a`.
- **Escape hatch:** `Cell`/`RefCell` move the check to run time.

| Code | Message | Usual fix |
|---|---|---|
| E0502 | cannot borrow as mutable because also borrowed as immutable (or the reverse) | Finish using the shared ref first, or copy the value out |
| E0499 | cannot borrow as mutable more than once at a time | Sequence the uses; split the data (`split_at_mut`) |
| E0506 | cannot assign because it is borrowed | Move the assignment after the last use of the borrow |
| E0596 | cannot borrow as mutable, not declared as mutable | Add `mut` to the binding |
| E0594 | cannot assign, behind a `&` reference | Take `&mut` instead |
| E0382 | use of moved value (a moved `&mut`) | Annotate the type or write `&mut *r` |
| E0507 | cannot move out of a reference | `clone`, `mem::take`, `mem::replace` |
| E0106 | missing lifetime specifier | Add `'a`, or return an owned value |
| E0515 | cannot return reference to local variable | Return the owned value |
| E0597 | does not live long enough | Keep the owner alive longer, or use the borrow earlier |

**Quiz:** Last check: does `let mut v = vec![1, 2, 3]; v.push(v.len());` compile?

- **A.** Yes, `v` becomes `[1, 2, 3, 3]`
- **B.** No, E0502: `v.len()` reads `v` while it's mutably borrowed

<details>
<summary>Answer</summary>

**A.** Yes, `v` becomes `[1, 2, 3, 3]`

Right. This is the two-phase borrow case: the autoref'd `&mut v` is only reserved while the argument is evaluated, and activated afterwards.

▶ Run: `cargo run -p basics-06-borrowing --example s02_two_phase_borrow`

</details>

---

Further reading: [The Book, References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html) · [Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html) · [Reference: lifetime elision](https://doc.rust-lang.org/reference/lifetime-elision.html) · [Error code index](https://doc.rust-lang.org/error_codes/error-index.html)

[Back to the Rust Basics overview](../README.md)

[Next: Structs, enums and match](../07-structs-enums/README.md)
