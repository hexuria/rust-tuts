*Rust Basics · Deep dive 1 of 12*

# Variables, mutability, shadowing and constants

How Rust bindings actually work: what `let`, `mut`, shadowing, `const` and `static` each promise, and how to read the compiler errors when you break those promises. Every snippet targets the 2024 edition and is checked against rustc 1.97 in this repo. You can also paste any of them into the [Rust Playground](https://play.rust-lang.org/).

## How to use this lesson

This lesson is a Cargo package, `basics-01-variables`, in this directory:

- `examples/`: every code block that compiles is a runnable example, named after its section (`s03_shadowing_in_block.rs`). Run one with `cargo run -p basics-01-variables --example <name>`. Examples whose output is deterministic carry an `// expect-stdout:` block that the checker compares with the real output.
- `snippets/`: every code block that is meant to fail (or warn) is a standalone file whose header names the error rustc must report. Try one with `rustc --edition 2024 snippets/<name>.rs`.
- `src/exercises.rs`: the exercises from the last section, as functions with `todo!()` bodies. Run `cargo test -p basics-01-variables` to check your work. Reference solutions are in `src/solutions.rs` (`cargo test -p basics-01-variables --features solutions`).
- `cargo xtask check course/01-basics/01-variables` (from the repo root) validates all of the above in one go.

Each code block below is followed by a ▶ line that names the file backing it (for a quiz, that line is inside the answer).

**Sections:** [1 · let & immutability](#let) · [2 · mut](#mut) · [3 · Shadowing](#shadow) · [4 · Scope & blocks](#scope) · [5 · Type annotations](#types) · [6 · Destructuring](#destructure) · [7 · const vs static](#const) · [8 · Naming & _](#naming) · [9 · Exercises & recap](#practice)

<a id="let"></a>

## `let` and immutability by default

`let` introduces a *binding*: a name attached to a value. A plain `let` binding is immutable, meaning you can neither reassign it nor mutate the value through it. This is the opposite default from most mainstream languages, where you opt in to immutability with `const`, `final` or `val`.

```rust
fn main() {
    let x = 5;
    println!("{x}");
    x = 6;              // error[E0384]: cannot assign twice to immutable variable `x`
}
```

▶ Must fail with E0384: [snippets/s01_assign_immutable.rs](snippets/s01_assign_immutable.rs)

Immutability is not only about reassignment. Calling a method that takes `&mut self` needs a mutable borrow, and an immutable binding refuses that too, with a *different* error code:

```rust
let s = String::from("a");
s.push('b');          // error[E0596]: cannot borrow `s` as mutable, as it is not declared as mutable
```

▶ Must fail with E0596: [snippets/s01_mut_method_on_immutable.rs](snippets/s01_mut_method_on_immutable.rs)

### Why immutable by default?

- **Local reasoning.** When you see `let total = ...`, you know `total` holds that value for the rest of its scope. No need to scan the function for later writes.
- **It feeds the borrow checker.** Rust's core rule is "shared XOR mutable". Most values are only ever read, so making that the default means the common case needs no annotations, and every `mut` is a deliberate signal that this value will change.
- **Concurrency.** Data that nothing can mutate can be shared across threads freely; mutation is where data races come from.
- **Intent is visible.** The compiler warns about a `mut` that is never used, so `mut` stays meaningful rather than becoming noise.

> **Precision point:** Rust's mutability is *inherited* from the binding (or reference) you access a value through; it is not a property of the value itself. The same `String` can be immutable under one binding and mutable after being moved into a `let mut` binding (see Section 2). The exception is *interior mutability* (`Cell`, `RefCell`, `Mutex`, atomics), which allows mutation through a shared reference with run-time or hardware-enforced rules. That's a later topic.

**Quiz:** Does this compile? If not, which error?

```rust
fn main() {
    let v = Vec::new();
    v.push(1);
}
```

- **A.** It compiles: `push` doesn't reassign `v`
- **B.** error[E0384]: cannot assign twice to immutable variable
- **C.** error[E0596]: cannot borrow `v` as mutable

<details>
<summary>Answer</summary>

**C.** error[E0596]: cannot borrow `v` as mutable

Right. `Vec::push` takes `&mut self`, so the call needs a mutable borrow of `v`, which an immutable binding can't provide. E0384 is reserved for assignment (`=`, `+=` and friends). The fix is `let mut v = Vec::new();`.

▶ Must fail with E0596: [snippets/s01_quiz_vec_push.rs](snippets/s01_quiz_vec_push.rs)

</details>

> **Pitfall:** `x += 1` on an immutable binding is also E0384, not a separate "compound assignment" error. Reading the code tells you which one you'll get: an assignment operator gives E0384, a `&mut` borrow (explicit or via a method call) gives E0596.

<a id="mut"></a>

## `mut`: opting in to change

`let mut` makes the binding mutable: you may reassign it (with a value of the *same type*) and take `&mut` borrows of it.

```rust
let mut count = 0;
count += 1;               // reassignment via compound assignment
count = count * 10;      // plain reassignment, same type (i32)

let mut names = Vec::new();
names.push("Ferris");     // &mut borrow through the binding
println!("{count} {names:?}");   // 10 ["Ferris"]
```

▶ Run: `cargo run -p basics-01-variables --example s02_mut_reassign_and_push`

### `mut` belongs to the binding, not the value

Because mutability is a property of the name, moving a value into a new `mut` binding makes it mutable there. Conversely, you can "freeze" a value by rebinding it immutably once you're done building it:

```rust
let s = String::from("hi");
let mut t = s;            // move into a mutable binding
t.push('!');

let mut v = Vec::new();
v.push(1);
v.push(2);
let v = v;                // freeze: from here on v is immutable
println!("{t} {v:?}");    // hi! [1, 2]
```

▶ Run: `cargo run -p basics-01-variables --example s02_move_into_mut_and_freeze`

### `let mut x` vs `&mut x` vs `mut` in patterns

- `let mut x = ...`: the binding `x` can be reassigned and mutably borrowed.
- `&mut x`: an expression creating an exclusive reference; it requires `x` itself to be declared `mut`.
- `let r: &mut i32 = &mut x;` lets you mutate *through* `r` (`*r += 1`) even though `r` isn't `mut`. You'd only need `let mut r` to point `r` at something else.

```rust
let x = 5;
let y = &mut x;           // error[E0596]: cannot borrow `x` as mutable, as it is not declared as mutable
```

▶ Must fail with E0596: [snippets/s02_mut_borrow_of_immutable.rs](snippets/s02_mut_borrow_of_immutable.rs)

**Quiz:** Does this compile, and what does it print?

```rust
let s = String::from("hi");
let mut t = s;
t.push('!');
println!("{t}");
```

- **A.** No: the `String` was created immutable, so it can never be mutated
- **B.** Yes, prints `hi!`
- **C.** Yes, but prints `hi` because `t` is a copy

<details>
<summary>Answer</summary>

**B.** Yes, prints `hi!`

Right. Ownership moved from `s` to `t`, and `t` is a mutable binding, so `push` is allowed. Mutability is a property of the path you access a value through, not of the value. (`s` is unusable afterwards because it was moved.)

▶ Run: `cargo run -p basics-01-variables --example s02_quiz_move_into_mut`

</details>

> **Pitfalls:** an unnecessary `mut` triggers `warning: variable does not need to be mutable` (lint `unused_mut`); take it seriously, because it usually means your mental model of the code is off. And `mut` never lets you change a binding's type: `let mut n = 1; n = "one";` is E0308, mismatched types.

<a id="shadow"></a>

## Shadowing vs `mut`

Writing `let` again with an existing name creates a **new, separate binding** that hides (shadows) the old one for the rest of the scope. Nothing is mutated: the old value still exists until its owner goes out of scope; it just can't be named anymore.

```rust
let x = 5;
let x = x + 1;               // new binding, initialised from the old x
{
    let x = x * 2;           // shadows only inside this block
    println!("inner: {x}");  // inner: 12
}
println!("outer: {x}");      // outer: 6
```

▶ Run: `cargo run -p basics-01-variables --example s03_shadowing_in_block`

### The killer feature: changing type

Because each `let` is a new binding, the new one can have a different type. This avoids names like `input_str` / `input_num` for what is conceptually one value going through a pipeline:

```rust
let spaces = "   ";               // &str
let spaces = spaces.len();        // usize: fine, it's a new binding

let mut s = "hello";
s = s.len();                     // error[E0308]: mismatched types
                                 // expected `&str`, found `usize`
```

▶ Must fail with E0308: [snippets/s03_shadowing_changes_type.rs](snippets/s03_shadowing_changes_type.rs)

### When to use which

- **Shadowing**: transforming a value step by step (parse, trim, validate), changing type, or freezing a value after setup (`let v = v;`). Each step is immutable.
- **`mut`**: genuinely changing state in place, especially in loops (counters, accumulators, buffers). Shadowing inside a loop body creates a new binding *each iteration* and never updates the outer one.

**Quiz:** Does this compile? If so, what does it print?

```rust
let x = 1;
let r = &x;
let x = 2;
println!("{r} {x}");
```

- **A.** Compiles, prints `1 2`
- **B.** Compiles, prints `2 2`
- **C.** Error: `x` is borrowed, so it can't be reassigned

<details>
<summary>Answer</summary>

**A.** Compiles, prints `1 2`

Right. The second `let x` is a brand-new variable in a new memory slot. The first `x` is still alive (it lives until the end of the scope), so `r` keeps pointing at the value `1`. Nothing was assigned, so the borrow checker has nothing to complain about.

▶ Run: `cargo run -p basics-01-variables --example s03_quiz_shadow_keeps_borrow`

</details>

**Quiz:** Predict the output:

```rust
let mut n = 1;
for i in 0..3 {
    let n = n + i;
    print!("{n} ");
}
n += 10;
println!("| {n}");
```

- **A.** `1 2 4 | 14`
- **B.** `1 2 3 | 11`
- **C.** Compile error: `n` is declared twice

<details>
<summary>Answer</summary>

**B.** `1 2 3 | 11`

Right. The inner `let n` shadows the outer `n` only within one iteration, computing `1+0`, `1+1`, `1+2`. The outer `n` is never touched by the loop, so it's still 1 before `n += 10`. (The compiler doesn't even warn, though Clippy's optional `shadow_reuse` lint would.)

▶ Run: `cargo run -p basics-01-variables --example s03_quiz_shadow_in_loop`

</details>

> **Pitfall:** accidentally writing `let total = total + x;` inside a loop when you meant `total += x;`. It compiles, and the outer `total` silently never changes. If you then never read the inner one, you'll get an `unused variable` warning, which is your clue.

<a id="scope"></a>

## Scope, blocks and deferred initialisation

A binding is visible from its `let` to the end of the enclosing block `{ ... }`. When the block ends, owned values bound inside it are dropped (in reverse declaration order). Referring to a name outside its scope is **E0425**.

```rust
fn main() {
    {
        let inner = 1;
    }                          // inner goes out of scope here
    println!("{inner}");       // error[E0425]: cannot find value `inner` in this scope
}
```

▶ Must fail with E0425: [snippets/s04_out_of_scope.rs](snippets/s04_out_of_scope.rs)

### Blocks are expressions

A block evaluates to its final expression (no trailing semicolon). That makes blocks a neat way to compute a value with temporary helpers that don't leak into the surrounding scope:

```rust
let area = {
    let w = 3;
    let h = 4;
    w * h                      // no semicolon: this is the block's value
};                             // w and h are gone
println!("{area}");            // 12
```

▶ Run: `cargo run -p basics-01-variables --example s04_block_expression`

### Declare now, initialise later

You can declare a binding without a value and assign it exactly once later, even without `mut`. The compiler does definite-initialisation analysis: every path must assign before any read, and no path may assign twice.

```rust
let msg: &str;
if std::env::args().count() > 5 {
    msg = "many";
} else {
    msg = "few";
}
println!("{msg}");              // "few" when run with no arguments
```

▶ Run: `cargo run -p basics-01-variables --example s04_deferred_init`

Usually an `if` expression (`let msg = if ... { "many" } else { "few" };`) is cleaner, but deferred init is useful when the branches do more work.

**Quiz:** Does this compile?

```rust
let x: i32;
let c = std::env::args().count() > 5;
if c { x = 1; }
println!("{x}");
```

- **A.** Yes; `x` defaults to 0 when `c` is false
- **B.** No: E0384, `x` isn't `mut` so it can't be assigned
- **C.** No: E0381, `x` is possibly-uninitialized

<details>
<summary>Answer</summary>

**C.** No: E0381, `x` is possibly-uninitialized

Right. When `c` is false, nothing assigns `x` before the read, so the compiler reports `` error[E0381]: used binding `x` is possibly-uninitialized ``. Add an `else` branch that assigns it.

▶ Must fail with E0381: [snippets/s04_quiz_possibly_uninit.rs](snippets/s04_quiz_possibly_uninit.rs)

</details>

> **Pitfalls:** E0425 also fires for simple typos (`countr` vs `counter`); rustc usually suggests the close match. And remember shadowing in an inner block ends with that block (Section 3's first example): the outer binding reappears, unchanged.

<a id="types"></a>

## Type annotations and inference

Local variable types are inferred from their initialiser *and* from later use within the function. You annotate with `let name: Type = value;`. Function signatures, `const` and `static` always need explicit types; locals rarely do.

```rust
let n = 42;                    // i32: the fallback for an unconstrained integer literal
let half = 0.5;                // f64: the fallback for float literals
let big = 3_000_000_000u64;     // literal suffix instead of an annotation
let f = 2.0_f32;               // suffixes may follow an underscore
let v: Vec<i32> = Vec::new();  // annotation on the binding
let w = Vec::<i32>::new();     // or a turbofish on the call
```

▶ Run: `cargo run -p basics-01-variables --example s05_inference_and_annotations` (the example also prints the type inferred for each binding, via `std::any::type_name`)

### When inference needs help

Generic functions whose return type isn't pinned down by arguments, like `str::parse`, `Iterator::collect` and `Iterator::sum`, need the target type from somewhere:

```rust
let n = "42".parse().unwrap();          // error[E0284]: type annotations needed
```

▶ Must fail with E0284: [snippets/s05_parse_needs_type.rs](snippets/s05_parse_needs_type.rs)

```rust
let v = Vec::new();                     // error[E0282]: type annotations needed for `Vec<_>`
                                        // (if nothing later pins the element type)
```

▶ Must fail with E0282: [snippets/s05_vec_new_needs_type.rs](snippets/s05_vec_new_needs_type.rs)

These are two separate programs on purpose: rustc reports only the first unresolved type in a function, so with both lines in one `main` you would see only E0284. The fixes:

```rust
let guess: u32 = "42".parse().expect("number");   // fix 1: annotate the binding
let g2 = "42".parse::<u32>().unwrap();          // fix 2: turbofish
let total: i64 = [1, 2, 3].iter().sum();           // sum's output type comes from the annotation
println!("{guess} {g2} {total}");                  // 42 42 6
```

▶ Run: `cargo run -p basics-01-variables --example s05_annotation_fixes`

> The exact code for "type annotations needed" depends on how the ambiguity arises: E0282 is the general one, E0283/E0284 appear when a trait or projection can't be resolved (current rustc reports the `parse` case as E0284). The fix is the same: tell the compiler the type.

**Quiz:** Does this compile?

```rust
let n = 300;
let m: u8 = n;
println!("{m}");
```

- **A.** Yes: `n` is i32 and is truncated to 44 when stored into a `u8`
- **B.** No: E0308, expected `u8`, found `i32`
- **C.** No: "literal out of range for `u8`"

<details>
<summary>Answer</summary>

**C.** No: "literal out of range for `u8`"

Right. Inference works backwards from later uses: `let m: u8 = n` forces `n` to be `u8`, so the literal `300` is a `u8` literal, which doesn't fit. The deny-by-default lint `overflowing_literals` turns that into an error. Rust never converts between integer types implicitly; you'd write `n as u8` or `u8::try_from(n)`.

▶ Must fail to compile: [snippets/s05_quiz_literal_out_of_range.rs](snippets/s05_quiz_literal_out_of_range.rs)

</details>

> **Pitfalls:** don't annotate everything "for safety"; idiomatic Rust annotates where it aids reading or where inference can't decide. And be aware that inference is function-local: it never crosses a function boundary, which is why signatures are always explicit.

<a id="destructure"></a>

## Destructuring in `let`

The left side of `let` is a **pattern**, not just a name. A plain identifier is the simplest pattern; tuples, structs, arrays and references can be taken apart directly, and `mut` applies per binding inside the pattern.

```rust
struct Point { x: i32, y: i32, z: i32 }

let (a, mut b) = (10, 20);          // only b is mutable
b += a;                                // b == 30

let ((c, d), e) = ((1, 2.5), 'z');   // nested

let p = Point { x: 1, y: 2, z: 3 };
let Point { x: px, y, .. } = p;     // rename x to px, y shorthand, ignore the rest

let [first, .., last] = [1, 2, 3, 4, 5];  // array/slice-style pattern
println!("{b} {c} {d} {e} {px} {y} {first} {last}");   // 30 1 2.5 z 1 2 1 5
```

▶ Run: `cargo run -p basics-01-variables --example s06_destructuring`

### Irrefutable vs refutable patterns

A `let` pattern must be *irrefutable*: it must match every possible value of the type. `Some(x)` doesn't match `None`, so it's refutable and rejected with **E0005**. For refutable patterns use `if let`, `match`, or `let ... else` (stable since Rust 1.65), whose `else` block must diverge (`return`, `break`, `continue`, `panic!`):

```rust
fn parse_port(s: &str) -> u16 {
    let Ok(port) = s.parse::<u16>() else {
        return 0;                      // must diverge
    };
    port                               // port is in scope for the rest of the function
}

fn main() {
    println!("{} {}", parse_port("8080"), parse_port("nope"));   // 8080 0
}
```

▶ Run: `cargo run -p basics-01-variables --example s06_let_else`

**Quiz:** Does this compile?

```rust
let v: Option<i32> = Some(3);
let Some(x) = v;
println!("{x}");
```

- **A.** Yes; the compiler can see `v` is `Some(3)`
- **B.** No: E0005, refutable pattern in local binding
- **C.** It compiles but panics if `v` is `None`

<details>
<summary>Answer</summary>

**B.** No: E0005, refutable pattern in local binding

Right. Patterns are checked against the *type*, not the current value. `Option<i32>` includes `None`, which `Some(x)` doesn't cover, so it's E0005. rustc's help suggests `let Some(x) = v else { todo!() };`; `if let` or `match` work too.

▶ Must fail with E0005: [snippets/s06_quiz_refutable_let.rs](snippets/s06_quiz_refutable_let.rs)

</details>

> **Pitfalls:** arity must match exactly: `let (a, b) = (1, 2, 3);` is E0308 (mismatched types); use `(a, b, _)` or `(a, ..)`. And destructuring a non-`Copy` field out of a struct *moves* that field (a partial move), which can make the whole struct unusable afterwards.

<a id="const"></a>

## `const` vs `static`

Both declare named values usable from anywhere in their scope (including module level, where `let` is not allowed). Both **require** an explicit type and an initialiser that can be evaluated at compile time (literals, other constants, `const fn` calls). They differ in what the name refers to.

```rust
const LIMIT: u32 = 3 * 1000;            // computed at compile time
const fn square(n: u32) -> u32 { n * n }
const SQ: u32 = square(12);              // const fn usable in const context: 144
static GREETING: &str = "hi";          // one value at one fixed address, lives for 'static

const MAX = 10;                           // error: missing type for `const` item
```

▶ Must fail to compile: [snippets/s07_const_needs_type.rs](snippets/s07_const_needs_type.rs)

|  | `const` | `static` |
|---|---|---|
| What it is | A value, inlined at every use | A single memory location |
| Address | Not guaranteed stable; each use is a fresh temporary | Fixed for the whole program |
| Mutable? | Never | `static mut` exists but every access is `unsafe`; prefer atomics/`Mutex` |
| Drop | Each temporary is dropped normally | Never dropped |
| Use for | Numbers, limits, lookup tables, array lengths | Global state, large data you want stored once, FFI symbols |

### Global mutable state, the right way

```rust
use std::sync::atomic::{AtomicU32, Ordering};

static COUNTER: AtomicU32 = AtomicU32::new(0);   // AtomicU32::new is a const fn

fn bump() -> u32 {
    COUNTER.fetch_add(1, Ordering::Relaxed) + 1    // no unsafe, no mut needed
}

static mut LEGACY: u32 = 0;
fn main() {
    bump(); bump();
    println!("{}", bump());          // 3
    // LEGACY += 1;                  // error[E0133]: use of mutable static is unsafe and requires unsafe block
    unsafe { LEGACY += 1; }          // compiles, but you own any data race
}
```

▶ Run: `cargo run -p basics-01-variables --example s07_atomic_counter`

> Taking a reference to a `static mut` (`unsafe { &LEGACY }`) triggers the `static_mut_refs` lint: an error by default in the 2024 edition used by this course (`error: creating a shared reference to mutable static`), and a warning in older editions. The direction of travel is clear: use atomics, `Mutex`, `OnceLock` or `LazyLock` instead.

**Quiz:** What does this print?

```rust
const V: Vec<i32> = Vec::new();
fn main() {
    V.push(1);
    println!("{}", V.len());
}
```

- **A.** `1`
- **B.** `0` (with a warning)
- **C.** Compile error: cannot mutate a `const`

<details>
<summary>Answer</summary>

**B.** `0` (with a warning)

Right. Each mention of `V` creates a new temporary `Vec`. The `push` mutates the first temporary, which is dropped at the end of that statement; `V.len()` looks at a second, empty one. rustc warns: `` taking a mutable reference to a `const` item `` (lint `const_item_mutation`). This is exactly the "inlined value, not a location" semantics.

▶ Run: `cargo run -p basics-01-variables --example s07_quiz_const_temporary`

</details>

> **Pitfalls:** don't reach for `static` just because a value is "global"; `const` is the default choice. Use `static` when you need one address (shared state, interior mutability, a large table you don't want duplicated at each use site). `static` values must be `Sync`, because any thread can reach them.

<a id="naming"></a>

## Naming conventions and the underscore

Rust's conventions are enforced by warn-by-default lints, so following them keeps builds clean:

- `snake_case` for variables, functions, modules: `let retry_count = 3;` (lint `non_snake_case`).
- `SCREAMING_SNAKE_CASE` for `const` and `static`: `const MAX_RETRIES: u32 = 3;` (lint `non_upper_case_globals`).
- `UpperCamelCase` for types, traits and enum variants (lint `non_camel_case_types`).
- Reserved words can be used as identifiers via raw identifiers: `let r#match = 5;`

```rust
let fooBar = 2;      // warning: variable `fooBar` should have a snake case name
let x = 1;           // warning: unused variable: `x`
let _x = 1;          // no warning: leading underscore marks it intentionally unused
```

▶ Compiles with a warning: [snippets/s08_naming_warnings.rs](snippets/s08_naming_warnings.rs)

### `_name` is a binding; `_` is not

This difference matters for types with a `Drop` impl (locks, file handles, guards). `_name` binds the value, so it lives to the end of the scope. The bare `_` pattern binds nothing: applied to a temporary, the temporary is dropped at the end of the statement; applied to an existing variable, it doesn't even move it.

```rust
let s = String::from("keep");
let _ = s;              // no move happens: `_` binds nothing
println!("{s}");         // fine: prints "keep"

let t = String::from("gone");
let _u = t;             // moves t into _u
// println!("{t}");     // error[E0382]: borrow of moved value: `t`
```

▶ Run: `cargo run -p basics-01-variables --example s08_underscore_vs_named`

**Quiz:** What's printed, in order?

```rust
struct Noisy(&'static str);
impl Drop for Noisy {
    fn drop(&mut self) { println!("drop {}", self.0); }
}
fn main() {
    let _a = Noisy("a");
    let _ = Noisy("b");
    let _c = Noisy("c");
    println!("body");
}
```

- **A.** `body`, `drop c`, `drop b`, `drop a`
- **B.** `drop b`, `body`, `drop c`, `drop a`
- **C.** `drop a`, `drop b`, `drop c`, `body`

<details>
<summary>Answer</summary>

**B.** `drop b`, `body`, `drop c`, `drop a`

Right. `let _ = Noisy("b")` doesn't bind, so the temporary is dropped at the end of that statement, before `body`. `_a` and `_c` are real bindings and are dropped at the end of `main` in reverse declaration order: `c`, then `a`.

▶ Run: `cargo run -p basics-01-variables --example s08_quiz_drop_order`

</details>

> **Pitfall:** `let _ = mutex.lock().unwrap();` releases the lock immediately, so the code after it runs unprotected. Write `let _guard = mutex.lock().unwrap();` to hold it until the end of scope.

<a id="practice"></a>

## Exercises and recap

The exercises are real code in this package. Work in [`src/exercises.rs`](src/exercises.rs): each exercise is a function (or a few) with a doc comment and a `todo!()` body. Check your work with:

```sh
cargo test -p basics-01-variables                       # your code: fails until you replace every todo!()
cargo test -p basics-01-variables --features solutions  # the reference solutions in src/solutions.rs
```

Try each one before opening the solution.

### [Easy] Fix the conversion

This fails with E0384. Fix it twice: once with `mut`, once with shadowing only.

```rust
fn main() {
    let celsius = 21.5;
    let fahrenheit = celsius * 9.0 / 5.0;
    fahrenheit += 32.0;
    println!("{celsius}°C = {fahrenheit}°F");
}
```

▶ Must fail with E0384: [snippets/s09_ex1_broken_conversion.rs](snippets/s09_ex1_broken_conversion.rs)

In `src/exercises.rs` this is `celsius_to_fahrenheit_mut` and `celsius_to_fahrenheit_shadow`: the same body as a function of `celsius`, fixed once each way.

<details>
<summary>Hint</summary>

`+=` is an assignment. Either make the binding mutable, or replace the assignment with a new `let` that computes from the old value.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn celsius_to_fahrenheit_mut(celsius: f64) -> f64 {
    let mut fahrenheit = celsius * 9.0 / 5.0;
    fahrenheit += 32.0;
    fahrenheit
}

pub fn celsius_to_fahrenheit_shadow(celsius: f64) -> f64 {
    let fahrenheit = celsius * 9.0 / 5.0;
    let fahrenheit = fahrenheit + 32.0;
    fahrenheit
}
```

▶ Checked by `cargo test -p basics-01-variables --features solutions` ([src/solutions.rs](src/solutions.rs)). `celsius_to_fahrenheit_shadow(21.5)` is `70.7` (up to float rounding; the tests compare with a tolerance).

Shadowing is arguably nicer here: each step is immutable and the final value can't be changed by accident. (Clippy's `let_and_return` lint would point out that the last `let` could just be the tail expression; the solution keeps it because shadowing is the point of the exercise.)

</details>

### [Medium] Parse a port with shadowing and `let ... else`

Write `fn port_from(raw: &str) -> u16` that trims the input, parses it as a `u16`, and returns `8080` if parsing fails. Reuse the name `raw` for the trimmed value, and use `let ... else` rather than `match`. Expected: `" 3000 "` gives 3000, `"http"` and `"70000"` give 8080.

<details>
<summary>Hint</summary>

`let raw = raw.trim();` shadows the parameter. `parse` needs a target type: a turbofish works well inside a pattern. The `else` block must diverge, so `return 8080;`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn port_from(raw: &str) -> u16 {
    let raw = raw.trim();
    let Ok(port) = raw.parse::<u16>() else {
        return 8080;
    };
    port
}
```

▶ Checked by `cargo test -p basics-01-variables --features solutions` ([src/solutions.rs](src/solutions.rs)).

`"70000"` fails because it overflows `u16` (max 65535); `parse` reports that as an error rather than wrapping. So do `"-1"` (a `u16` has no sign) and an empty or all-space string.

</details>

### [Medium] Destructure results

Write `fn min_max(xs: &[i32]) -> (i32, i32)` (assume a non-empty slice), and `fn range_label(xs: &[i32]) -> String` that destructures the result of `min_max` into `lo` and `hi` in one `let` and returns `"-2..=9"` for `[4, -2, 9, 0]`. Then, given `struct Reading { sensor: &'static str, value: f64, unit: &'static str }`, write `fn sensor_and_value(r: Reading) -> (&'static str, f64)` that pulls out `sensor` and `value` in one `let`, ignoring `unit`.

<details>
<summary>Hint</summary>

Inside `min_max` you need two `mut` accumulators. For the struct, use field shorthand and `..`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub struct Reading {
    pub sensor: &'static str,
    pub value: f64,
    pub unit: &'static str,
}

pub fn min_max(xs: &[i32]) -> (i32, i32) {
    let mut lo = xs[0];
    let mut hi = xs[0];
    for &x in xs {
        // &x pattern: destructure the &i32
        if x < lo {
            lo = x;
        }
        if x > hi {
            hi = x;
        }
    }
    (lo, hi)
}

pub fn range_label(xs: &[i32]) -> String {
    let (lo, hi) = min_max(xs);
    format!("{lo}..={hi}")
}

pub fn sensor_and_value(r: Reading) -> (&'static str, f64) {
    let Reading { sensor, value, .. } = r;
    (sensor, value)
}
```

▶ Checked by `cargo test -p basics-01-variables --features solutions` ([src/solutions.rs](src/solutions.rs)).

Note the `for &x in xs`: patterns appear in `for` loops too. In a binary where nothing reads `unit`, rustc warns ``field `unit` is never read``; here the struct and its fields are `pub`, so there is no warning.

</details>

### [Harder] Retry loop with a constant and a global counter

With `const MAX_RETRIES: u32 = 3;` and a global request counter, write `send() -> bool`, which increments the counter and succeeds only on every 3rd call overall, `total_requests() -> u32`, which reads the counter, and `send_with_retries() -> (bool, u32)`, which retries `send()` up to `MAX_RETRIES` times using `loop` with `break`-with-value and returns `(ok, attempts)`. On a fresh counter it returns `(true, 3)` and `total_requests()` is then 3. Do it without `static mut` and without `unsafe`.

<details>
<summary>Hint</summary>

`static REQUESTS: AtomicU32 = AtomicU32::new(0);` plus `fetch_add` and `load`. `fetch_add` returns the *previous* value. `n % 3 == 0` or `n.is_multiple_of(3)` tests for every 3rd call. The `attempts` counter is local state, so it's a `let mut`.

</details>

<details>
<summary>Show solution</summary>

```rust
use std::sync::atomic::{AtomicU32, Ordering};

pub const MAX_RETRIES: u32 = 3;

static REQUESTS: AtomicU32 = AtomicU32::new(0);

pub fn send() -> bool {
    let n = REQUESTS.fetch_add(1, Ordering::Relaxed) + 1;
    n.is_multiple_of(3)
}

pub fn total_requests() -> u32 {
    REQUESTS.load(Ordering::Relaxed)
}

pub fn send_with_retries() -> (bool, u32) {
    let mut attempts = 0;
    let ok = loop {
        attempts += 1;
        if send() {
            break true;
        }
        if attempts == MAX_RETRIES {
            break false;
        }
    };
    (ok, attempts)
}
```

▶ Checked by `cargo test -p basics-01-variables --features solutions` ([src/solutions.rs](src/solutions.rs)).

Why this shape: `MAX_RETRIES` is a pure compile-time value, so `const`. The counter needs one shared address that changes, so `static`, and the atomic gives safe interior mutability through a shared reference, which is why `REQUESTS` itself needs no `mut`. `attempts` unifies with `MAX_RETRIES` in the comparison, so it's inferred as `u32`.

Because the counter is global to the test process (and tests run in parallel threads), every check that touches it sits in one test, `ex4_retry_with_global_counter`.

</details>

### Cheat sheet

|   |   |
|---|---|
| `let x = v;` | Immutable binding. No reassignment, no `&mut`. |
| `let mut x = v;` | Reassignable (same type) and mutably borrowable. |
| `let x = f(x);` | Shadowing: a new binding, may change type; old value still alive, just unnamed. |
| `let x: T;` | Deferred init: assign exactly once on every path before use. |
| `let x: T = v;` | Annotation; or use a literal suffix (`5u8`) or turbofish (`parse::<T>()`). |
| `let (a, mut b) = t;` | Destructuring; must be irrefutable. Refutable: `let P = e else { diverge };` |
| `const N: T = e;` | Compile-time value, inlined at each use. Type required. `SCREAMING_SNAKE_CASE`. |
| `static S: T = e;` | One fixed address, never dropped, must be `Sync`. Prefer atomics/`Mutex` over `static mut`. |
| `_x` / `_` | `_x` binds (lives to scope end, no unused warning); `_` binds nothing (no move; temporaries drop immediately). |
| E0384 | Assigning twice to an immutable binding (`=`, `+=`). |
| E0596 | Mutable borrow (incl. `&mut self` method) of a non-`mut` binding. |
| E0425 | Name not found in scope (out of scope or typo). |
| E0381 | Used before being initialised on some path. |
| E0308 | Mismatched types (e.g. reassigning `mut` with another type, wrong tuple arity). |
| E0282 / E0284 | Type annotations needed. |
| E0005 | Refutable pattern in `let`. |
| E0133 | Accessing a `static mut` outside `unsafe`. |

Further reading: [The Book, ch. 3.1](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html), [Reference: constant items](https://doc.rust-lang.org/reference/items/constant-items.html), [Reference: static items](https://doc.rust-lang.org/reference/items/static-items.html), [rustc error index](https://doc.rust-lang.org/error_codes/E0384.html).

---

[Back to the Rust Basics overview](../README.md) · [Next: Basic types](../02-types/README.md)
