*Rust Basics · Deep dive 3 of 12*

# Functions and expressions

Rust is an expression language with a strict, fully annotated function boundary. This page goes from `fn` syntax through tail expressions, the never type, closures and function pointers. Every code block is checked against rustc 1.97 (edition 2024): blocks that run are examples in this crate, blocks that must fail are snippets that produce exactly the error stated. You can also paste any of them into the [Rust Playground](https://play.rust-lang.org/).

## How to use this lesson

This lesson is the Cargo package `basics-03-functions`:

- `examples/`: every runnable block, named by section (`s03_early_return.rs`). Run one with `cargo run -p basics-03-functions --example <name>`; the `▶ Run` line under each block gives the exact command.
- `snippets/`: blocks that must fail to compile, each with the error it must produce in its first lines. Try one from this directory with `rustc --edition 2024 --crate-type lib snippets/<name>.rs`.
- `src/exercises.rs`: the exercises at the end. Check your work with `cargo test -p basics-03-functions`; the reference solutions are in `src/solutions.rs` (`cargo test -p basics-03-functions --features solutions`).
- `cargo xtask check course/01-basics/03-functions` (from the repo root) verifies all of the above.

**Sections:** [1 · Anatomy of a fn](#s1) · [2 · Statements vs expressions](#s2) · [3 · Tail expressions & return](#s3) · [4 · Blocks & unit](#s4) · [5 · The never type](#s5) · [6 · Value vs reference](#s6) · [7 · Closures](#s7) · [8 · fn pointers & methods](#s8) · [Exercises](#ex) · [Cheat sheet](#recap)

<a id="s1"></a>

## Anatomy of a function

A function is an *item*: `fn`, a snake\_case name, a parenthesised parameter list, an optional `-> ReturnType`, and a block body. Two rules matter more than they look:

- **Every parameter needs a type annotation.** Rust infers types inside bodies, but never across a signature. The signature is the contract that callers and the type checker rely on, so it is always explicit.
- **No `->` means the return type is `()`**, the unit type. There is no `void`.

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b                         // tail expression: the return value
}

fn greet(name: &str) {           // same as -> ()
    println!("hello, {name}");
}

// Parameters are irrefutable patterns, so you can destructure in place.
fn swap((a, b): (i32, i32)) -> (i32, i32) {
    (b, a)
}

// `mut` on a parameter makes the local binding mutable; callers don't care.
fn bump(mut n: u32) -> u32 { n += 1; n }

// `_name` silences the unused-variable warning but keeps the slot.
fn area(_unit: u8, w: u32, h: u32) -> u32 { w * h }

fn main() {
    println!("{}", add(2, 3));          // 5
    let r: () = greet("Ferris");     // hello, Ferris  (r is ())
    println!("{:?}", swap((1, 2)));   // (2, 1)
    println!("{}", bump(1));          // 2
    println!("{}", area(0, 3, 4));    // 12
}
```

▶ Run: `cargo run -p basics-03-functions --example s01_anatomy_of_a_fn`

### Items are order-independent and can nest

Functions can be called before they are defined in the file. You can also declare an item (a `fn`, `const`, `struct`, `use`…) inside a function body; it is visible only in that block. A nested `fn` is still a plain item, though: it has **no access to the enclosing function's local variables**. That's what closures are for (section 7).

```rust
fn outer() -> i32 {
    fn helper(x: i32) -> i32 { x * 10 }   // private to outer
    const BASE: i32 = 2;                   // consts are items too
    helper(BASE) + later()                 // 21
}
fn later() -> i32 { 1 }                   // defined after use: fine
```

▶ Run: `cargo run -p basics-03-functions --example s01_nested_items` (adds a `main` that prints `outer()`)

> Rust has no default arguments, no named arguments and no overloading by parameter list. The idioms instead are distinct names (`new`, `with_capacity`), an options struct, a builder, or generics over a trait.

**Quiz:** What does the compiler say about this?

```rust
fn add(a, b: i32) -> i32 { a + b }
```

▶ Must fail to compile: [snippets/s01_quiz_param_needs_type.rs](snippets/s01_quiz_param_needs_type.rs)

- **A.** It infers `a: i32` from the `a + b` expression
- **B.** Parse error: expected one of `:`, `@`, or `|`, found `,`
- **C.** `b: i32` applies to both, like in Go

<details>
<summary>Answer</summary>

**B.** Parse error: expected one of `:`, `@`, or `|`, found `,`

Right. Each parameter is `pattern: Type`, and the type is mandatory. Here it is a parse error, before type checking even starts; rustc suggests `a: TypeName`. (Type-only "anonymous parameters" existed in trait methods in Rust 2015 and are gone since 2018.)

</details>

**Quiz:** Does this compile?

```rust
fn main() {
    let factor = 3;
    fn triple(x: i32) -> i32 { x * factor }
    println!("{}", triple(2));
}
```

▶ Must fail with E0434: [snippets/s01_quiz_nested_fn_no_capture.rs](snippets/s01_quiz_nested_fn_no_capture.rs)

- **A.** Yes, prints 6
- **B.** No: error E0434, can't capture dynamic environment in a fn item
- **C.** No: `triple` must be declared at module level

<details>
<summary>Answer</summary>

**B.** No: error E0434, can't capture dynamic environment in a fn item

Right. Nesting a `fn` is allowed, but it is an independent item with no environment. rustc's help line says it all: "use the `|| { ... }` closure form instead". (If `factor` were a `const`, it would work, because consts are items: `cargo run -p basics-03-functions --example s01_quiz_nested_fn_uses_const` prints 6.)

</details>

<a id="s2"></a>

## Statements vs expressions

An **expression** evaluates to a value (possibly `()`). A **statement** performs an action and has no value. Rust has only a few kinds of statement:

- **`let` statements**: `let x = 5;`
- **Item declarations**: a nested `fn`, `struct`, `use`…
- **Expression statements**: an expression followed by `;`, which evaluates it and discards the result.

Almost everything else is an expression: literals, operators, calls, blocks `{ }`, `if`, `match`, `loop`, and even assignment, `return` and `break`.

```rust
let x = (let y = 6);
// error: expected expression, found `let` statement
// let is a statement, so it has no value to bind
```

▶ Must fail to compile: [snippets/s02_let_is_not_an_expression.rs](snippets/s02_let_is_not_an_expression.rs)

```rust
let mut y = 0;
let z = (y = 5);          // assignment IS an expression...
println!("{:?} {y}", z);  // () 5   ...but its value is ()
```

▶ Run: `cargo run -p basics-03-functions --example s02_assignment_is_unit`

> **Why `x = y = 5` doesn't chain.** In C, assignment yields the assigned value. In Rust it yields `()`, so `a = b = 5` would try to put `()` into `a`. That's deliberate: it kills the `if (x = 5)` bug class, because `if` needs a `bool` and gets `()`.

Block-like expressions (`if`, `match`, `loop`, `while`, `for`, plain blocks) can stand as a statement without a trailing `;` when their value is `()`. That's why you don't write `if c { ... };`.

**Quiz:** After `let mut y = 0; let z = (y = 5);`, what is the type of `z`?

- **A.** `i32`, value 5
- **B.** `()`
- **C.** It doesn't compile: assignment is a statement

<details>
<summary>Answer</summary>

**B.** `()`

Right. Assignment is an expression whose value is always `()`. It compiles (with an `unused_parens` warning, "unnecessary parentheses around assigned value"), `y` becomes 5, and `z` is `()`. This is the `s02_assignment_is_unit` example above.

</details>

<a id="s3"></a>

## Tail expressions, the semicolon pitfall and early return

A block's value is its **final expression without a trailing semicolon**, the tail expression. A function body is a block, so its tail is the return value. Put a `;` after it and it becomes an expression statement; the block then has no tail and evaluates to `()`.

```rust
fn five() -> i32 {
    5;
}
// error[E0308]: mismatched types
//   fn five() -> i32 {
//      ----      ^^^ expected `i32`, found `()`
//      implicitly returns `()` as its body has no tail or `return` expression
//     5;
//      - help: remove this semicolon to return this value
```

▶ Must fail with E0308: [snippets/s03_missing_tail_semicolon.rs](snippets/s03_missing_tail_semicolon.rs)

### Early return

`return expr` exits the function immediately. Idiom: use the tail expression for the normal result and `return` only for early exits (guard clauses, loops). A `return x;` as the last line compiles, but Clippy flags it as `needless_return`.

```rust
fn first_even(nums: &[i32]) -> Option<i32> {
    for &n in nums {
        if n % 2 == 0 {
            return Some(n);       // leave the fn from inside the loop
        }
    }
    None                         // tail: the fall-through result
}

fn classify(n: i32) -> &'static str {
    if n < 0 {
        return "negative";        // guard clause
    }
    if n == 0 { "zero" } else { "positive" }   // if/else as the tail
}
```

▶ Run: `cargo run -p basics-03-functions --example s03_early_return` (adds a `main` that calls both)

> **Pitfall: `if` without `else` is `()`-typed.** If there's no `else`, the missing branch yields `()`, so the `then` branch must also be `()`. Writing a value there (expecting it to "return") is a type error. Either add `else` or write `return`.

**Quiz:** What happens?

```rust
fn abs(n: i32) -> i32 {
    if n < 0 { -n }
    n
}
```

▶ Must fail with E0308: [snippets/s03_quiz_if_without_else.rs](snippets/s03_quiz_if_without_else.rs)

- **A.** Works: returns `-n` for negatives, else `n`
- **B.** E0308: expected `()`, found `i32` on `-n`
- **C.** Compiles, but always returns `n`

<details>
<summary>Answer</summary>

**B.** E0308: expected `()`, found `i32` on `-n`

Right. The `if` isn't the tail, it's a statement, and an `if` without `else` must be `()`-typed. rustc says "`if` expressions without `else` arms expect their inner expression to be `()`" and suggests `return -n;`. Better still: make it one tail, `if n < 0 { -n } else { n }`.

</details>

**Quiz:** What does `find()` return?

```rust
fn find() -> i32 {
    let check = |x: i32| {
        if x > 0 {
            return 1;
        }
        0
    };
    let r = check(5);
    r + 10
}
```

▶ Run: `cargo run -p basics-03-functions --example s03_quiz_return_in_closure` (prints the answer)

- **A.** 1, because `return` exits `find`
- **B.** 11
- **C.** 10

<details>
<summary>Answer</summary>

**B.** 11

Right. `return` always exits the *innermost function-like body*, and a closure counts. `check(5)` returns 1, then `find` returns 1 + 10. The same applies to `?` inside a closure.

</details>

<a id="s4"></a>

## Block expressions and the unit type

Any `{ ... }` is an expression: it opens a scope, runs its statements, and evaluates to its tail (or `()` if there's none). This lets you compute a value with temporaries that don't leak into the outer scope, and it's what makes `if` and `match` usable on the right of `let`.

```rust
let w = {
    let t = 3;                    // t is dropped at the closing brace
    t * t
};                                // w == 9

let n = 7;
let kind  = if n % 2 == 0 { "even" } else { "odd" };
let label = match n { 0 => "zero", 1..=9 => "digit", _ => "big" };
// kind == "odd", label == "digit"; all arms/branches must share one type

// Labelled block (Rust 1.65+): break out of a block with a value.
let found = 'search: {
    for x in [3, 8, 12] {
        if x > 5 { break 'search Some(x); }
    }
    None
};                                // found == Some(8)
println!("{w} {kind} {label} {found:?}"); // 9 odd digit Some(8)
```

▶ Run: `cargo run -p basics-03-functions --example s04_block_expressions`

### The unit type `()`

`()` is both a type and its only value: the empty tuple. It is zero-sized (`std::mem::size_of::<()>() == 0`), so it costs nothing at run time. It is a real type, not an absence: it implements `Debug`, `Clone`, `Eq`, `Default` and friends, so it slots into generics, e.g. `Result<(), io::Error>` ("success carries no data") or `HashMap<K, ()>`.

```rust
let () = println!("unit");   // pattern-matching on () proves the type
let v = { 1; 2; };              // no tail, so v: ()
println!("{:?}", v);           // ()
println!("{}", std::mem::size_of::<()>()); // 0
```

▶ Run: `cargo run -p basics-03-functions --example s04_unit_type`

> **Pitfall:** a stray `;` at the end of a block used as a value silently produces `()`. You usually find out at the next use ("expected `i32`, found `()`"), not at the block itself. When a type error mentions an unexpected `()`, look for a trailing semicolon or an `if` without `else`.

**Quiz:** What is the value of `v` in `let v = { 1; 2; };`?

- **A.** `2`
- **B.** `()`
- **C.** Compile error: a block used as a value must end in an expression

<details>
<summary>Answer</summary>

**B.** `()`

Right. Both `1;` and `2;` are expression statements, so the block has no tail and evaluates to `()`. It compiles, and `println!("{:?}", v)` prints `()`.

</details>

<a id="s5"></a>

## The never type `!` and diverging functions

Some expressions never produce a value because control never reaches the point after them: `panic!(..)`, `loop {}` without a `break`, `std::process::exit(..)`, and the control-flow expressions `return`, `break` and `continue`. Their type is `!`, "never". A function that never returns declares `-> !`; it's called a **diverging** function.

The key property: **`!` coerces to any type**. That is why a `match` arm can `return` or `panic!` while the other arms produce a `u32`.

```rust
fn fail(msg: &str) -> ! {
    panic!("fatal: {msg}")
}

fn serve() -> ! {
    loop {
        // accept connections forever; no `break`, so the loop has type !
    }
}

fn port(s: &str) -> u16 {
    match s.parse() {
        Ok(p) => p,                                     // u16
        Err(e) => fail(&format!("bad port {s:?}: {e}")), // ! coerces to u16
    }
}

fn parse_or_quit(s: &str) -> u32 {
    let n: u32 = match s.parse() {
        Ok(n) => n,
        Err(_) => std::process::exit(2),         // exit returns !
    };
    n * 2
}

println!("{}", port("8080"));          // 8080
println!("{}", parse_or_quit("21"));   // 42

// continue is also an expression of type !
let mut sum = 0;
for x in [Some(1), None, Some(3)] {
    let v = match x { Some(v) => v, None => continue };
    sum += v;
}
println!("{sum}");                     // 4
```

▶ Run: `cargo run -p basics-03-functions --example s05_never_type` (also contains `fn forever() -> i32 { loop {} }` from the next paragraph)

A function returning `i32` may also have a body of type `!`: `fn forever() -> i32 { loop {} }` compiles. The macros `todo!()`, `unimplemented!()` and `unreachable!()` are all `!`-typed for the same reason, which makes them handy placeholders.

> **Stable vs unstable.** On stable Rust you can write `!` as a function's return type (and in `fn`-pointer types), but not as a general type: `let x: ! = panic!();` is error E0658, "the `!` type is experimental" ([snippets/s05_never_type_is_unstable.rs](snippets/s05_never_type_is_unstable.rs)). For an "impossible" value in generic code, stable Rust uses `std::convert::Infallible`, an enum with no variants, e.g. `Result<T, Infallible>`.

**Quiz:** Does this compile?

```rust
fn g() -> ! {
    loop { break; }
}
```

▶ Must fail with E0308: [snippets/s05_quiz_loop_with_break.rs](snippets/s05_quiz_loop_with_break.rs)

- **A.** Yes: a `loop` is always `!`
- **B.** No: E0308, expected `!`, found `()`
- **C.** Yes, but it panics when the loop breaks

<details>
<summary>Answer</summary>

**B.** No: E0308, expected `!`, found `()`

Right. A `loop` is `!` only when nothing breaks out of it. With `break;` its type is `()` (or `T` for `break value`), so it doesn't satisfy `-> !`. The compiler checks divergence statically.

</details>

**Quiz:** In `let v = match x { Some(v) => v, None => continue };` inside a `for` over `Option<i32>`, why do the arms type-check?

- **A.** `continue` evaluates to `0`, the default `i32`
- **B.** `match` arms are allowed to have different types
- **C.** `continue` has type `!`, which coerces to `i32`

<details>
<summary>Answer</summary>

**C.** `continue` has type `!`, which coerces to `i32`

Right. `continue` never yields a value, so its type is `!`, and `!` coerces to whatever the other arms produce. The `let` never sees a value from that arm. The `s05_never_type` example runs this loop.

</details>

<a id="s6"></a>

## Passing by value vs by reference

This is a preview; the full story is in the **Ownership** and **Borrowing** deep dives. A parameter's type says exactly what the function receives:

- `T`: the function takes the value. For `Copy` types (integers, `bool`, `char`, `f64`, shared references…) that's a bitwise copy. For others (`String`, `Vec<T>`) ownership **moves** in and the caller can't use the value afterwards.
- `&T`: a shared borrow. Read-only, the caller keeps ownership.
- `&mut T`: an exclusive borrow. The function can modify the caller's value through it.

```rust
fn square(n: i32) -> i32 { n * n }          // i32 is Copy
fn len_of(s: &str) -> usize { s.len() }   // borrow
fn consume(s: String) -> usize { s.len() } // takes ownership; s dropped at end
fn add_one(n: &mut i32) { *n += 1; }        // write through the reference

let x = 4;
let y = square(x);                // x still usable: 4 16
println!("{x} {y}");
let owned = String::from("hello");
len_of(&owned);                    // &String auto-derefs to &str
consume(owned);                    // owned is moved; using it now is E0382
let mut c = 1;
add_one(&mut c);                   // note: &mut at the call site too
println!("{c}");                   // 2
```

▶ Run: `cargo run -p basics-03-functions --example s06_value_vs_reference`

> Rust has no implicit pass-by-reference. If a function mutates your variable, the call site says `&mut`, so you can see it. (Method calls are the exception: `v.push(1)` auto-borrows `&mut v`; see section 8.) Prefer `&str` over `&String` and `&[T]` over `&Vec<T>` for parameters: they accept more callers.

**Quiz:** What does this print?

```rust
fn add_one(n: &mut i32) { *n += 1; }
fn add_one_copy(mut n: i32) { n += 1; }

let mut c = 1;
add_one(&mut c);
add_one_copy(c);
println!("{c}");
```

▶ Run: `cargo run -p basics-03-functions --example s06_quiz_mut_param_is_a_copy`

- **A.** 3
- **B.** 2
- **C.** Compile error: `c` was mutably borrowed

<details>
<summary>Answer</summary>

**B.** 2

Right. `add_one` writes through the reference (c becomes 2). `add_one_copy` receives a copy; `mut n` only makes its local binding mutable, so the caller's `c` is untouched.

</details>

<a id="s7"></a>

## Closures

A closure is an anonymous function that can **capture** variables from its environment. Syntax: `|params| expr`, or `|params| -> Ret { ... }` with an explicit return type (which then requires braces). Unlike `fn`, parameter and return types are usually inferred.

```rust
let add = |a: i32, b: i32| -> i32 { a + b };  // fully annotated
let inc = |x| x + 1;                          // inferred from use
println!("{} {}", add(2, 3), inc(41));            // 5 42
```

▶ Run: `cargo run -p basics-03-functions --example s07_closure_syntax`

Inference picks **one concrete type** per closure. A closure is not generic: after its first use fixes the parameter type, calling it with another type is an error.

```rust
let id = |x| x;
let a = id(1);
let b = id("one");
// error[E0308]: mismatched types: expected integer, found `&str`
// note: expected because the closure was earlier called with an argument of type `{integer}`
```

▶ Must fail with E0308: [snippets/s07_closure_is_not_generic.rs](snippets/s07_closure_is_not_generic.rs)

### How capture works

The compiler captures each variable in the *least demanding* way the body allows: by shared reference if it only reads, by mutable reference if it mutates, by value if it moves the variable out. (Since the 2021 edition, closures capture individual fields like `p.x` rather than the whole struct.) The `move` keyword forces by-value capture of everything used, which you need when the closure outlives the current stack frame, e.g. `thread::spawn` or returning a closure.

```rust
let greeting = String::from("hi");
let say = || println!("{greeting}");   // captures &greeting
say(); say();
println!("still mine: {greeting}");

let mut count = 0;
let mut tick = || count += 1;          // captures &mut count; binding must be mut
tick(); tick();
println!("{count}");                    // 2 (tick's borrow has ended)

let name = String::from("Ferris");
let give = move || name;               // moves name in, and returns it out
let n = give();                         // "Ferris"; give can't be called again
println!("{n}");

let data = vec![1, 2, 3];
let h = std::thread::spawn(move || data.iter().sum::<i32>());
println!("{}", h.join().unwrap());     // 6
```

▶ Run: `cargo run -p basics-03-functions --example s07_capture_modes`

### `Fn`, `FnMut`, `FnOnce`

Every closure has its own unnameable type and implements one or more of three traits, determined by what its body does with captured values (not by `move`):

- **`FnOnce`**: can be called at least once. Every closure implements it. A closure that moves a captured value *out* implements only this.
- **`FnMut`**: can be called repeatedly, may mutate captured state. Calling it needs `&mut` access, hence `let mut tick`.
- **`Fn`**: can be called repeatedly through a shared reference; it only reads captures (or captures nothing).

They nest: every `Fn` is also `FnMut`, and every `FnMut` is also `FnOnce`. When you *accept* a closure, ask for the weakest bound you need: `FnOnce` if you call it once, `FnMut` if repeatedly, `Fn` only if you need shared/concurrent calls.

```rust
fn apply<F: Fn(i32) -> i32>(f: F, v: i32) -> i32 { f(v) }
fn call_twice(mut f: impl FnMut()) { f(); f(); }
fn run_once<F: FnOnce() -> String>(f: F) -> String { f() }
fn make_adder(k: i32) -> impl Fn(i32) -> i32 { move |x| x + k }

println!("{}", apply(|v| v * 10, 4));   // 40
let mut log = Vec::new();
call_twice(|| log.push("x"));          // log == ["x", "x"]
println!("{log:?}");
let s = String::from("bye");
println!("{}", run_once(move || s));   // bye
println!("{}", make_adder(5)(1));      // 6; `move` needed: k would dangle
```

▶ Run: `cargo run -p basics-03-functions --example s07_fn_traits`

> **Pitfalls.** (1) `move` doesn't make a closure `FnOnce`; `make_adder`'s closure is `move` and still `Fn`, because it only reads `k`. (2) While a closure holds a `&mut` capture, you can't use that variable elsewhere until the closure's last use. (3) `return` inside a closure returns from the closure (section 3).

**Quiz:** Does this compile?

```rust
let s = String::from("bye");
let f = move || drop(s);
f();
f();
```

▶ Must fail with E0382: [snippets/s07_quiz_fnonce_called_twice.rs](snippets/s07_quiz_fnonce_called_twice.rs)

- **A.** Yes: `move` gave the closure its own copy of `s`
- **B.** No: E0382, use of moved value `f`; the closure is only `FnOnce`
- **C.** It compiles, then panics on the second call (double free)

<details>
<summary>Answer</summary>

**B.** No: E0382, use of moved value `f`; the closure is only `FnOnce`

Right. The body moves `s` out of the closure's environment (into `drop`), so the closure implements only `FnOnce`, and calling it consumes `f`. rustc notes: "closure cannot be invoked more than once because it moves the variable `s` out of its environment".

</details>

**Quiz:** Why does this fail to compile?

```rust
let mut count = 0;
let tick = || count += 1;
tick();
println!("{count}");
```

▶ Must fail with E0596: [snippets/s07_quiz_fnmut_needs_mut_binding.rs](snippets/s07_quiz_fnmut_needs_mut_binding.rs)

- **A.** The closure is `FnMut`, and calling it needs a mutable binding: E0596
- **B.** Closures can't mutate captured variables without `move`
- **C.** `count += 1` returns `()`, so the closure has no value

<details>
<summary>Answer</summary>

**A.** The closure is `FnMut`, and calling it needs a mutable binding: E0596

Right. Mutating `count` means the closure holds `&mut count` and implements `FnMut`; calling an `FnMut` takes `&mut self`. rustc: "cannot borrow `tick` as mutable, as it is not declared as mutable", and it suggests `let mut tick`. (`count` itself must be `let mut` too.)

</details>

<a id="s8"></a>

## Function pointers vs closures, and a methods preview

There are three related kinds of "callable" value:

- **Function items.** The name `double` has its own unique, zero-sized type (shown in errors as `fn(i32) -> i32 {double}`). Calls through it are static and easy to inline.
- **Function pointers**, type `fn(i32) -> i32` (lower-case `fn`). A plain code address, pointer-sized, `Copy`, with no environment. Function items and **non-capturing** closures coerce to it.
- **Closures**, each with its own anonymous type holding its captures. You use them through generics (`F: Fn(..)`, `impl Fn(..)`) or trait objects (`&dyn Fn(..)`, `Box<dyn Fn(..)>`).

```rust
fn double(x: i32) -> i32 { x * 2 }
fn negate(x: i32) -> i32 { -x }

// Generic bounds accept everything: fn items, fn pointers, closures.
fn apply_gen<F: Fn(i32) -> i32>(f: F, v: i32) -> i32 { f(v) }

fn main() {
    // A homogeneous table needs one type: fn pointers.
    let ops: [fn(i32) -> i32; 3] = [double, negate, |x| x + 100]; // closure captures nothing
    for op in ops { print!("{} ", op(5)); }                       // 10 -5 105
    println!();

    println!("{}", std::mem::size_of_val(&double));  // 0: a function item is zero-sized
    let p: fn(i32) -> i32 = double;
    println!("{}", std::mem::size_of_val(&p) == std::mem::size_of::<usize>()); // true: a real pointer

    let k = 3;
    println!("{}", apply_gen(|x| x * k, 2));  // 6  (capturing closure: fine)
    println!("{}", apply_gen(double, 2));     // 4

    // Paths to functions/methods can be passed directly:
    let words: Vec<String> = ["a", "bc"].iter().map(|s| s.to_uppercase()).collect();
    let lens: Vec<usize> = words.iter().map(String::len).collect();
    println!("{words:?} {lens:?}");           // ["A", "BC"] [1, 2]
}
```

▶ Run: `cargo run -p basics-03-functions --example s08_fn_pointers`

> **Which to accept?** Default to a generic `impl Fn…`/`F: Fn…`: it takes closures and functions and is monomorphised (no indirection). Use `fn(..)` pointers for C FFI callbacks, or tables of plain functions. Use `Box<dyn Fn..>` when you must store different closures together.

### Methods: a preview

Methods are functions defined in an `impl` block whose first parameter is `self` in one of three forms, mirroring section 6: `&self` (borrow), `&mut self` (mutable borrow), `self` (take ownership). Functions in an `impl` without `self` are *associated functions*, called with `Type::name`, typically constructors. Method-call syntax is sugar: `c.get()` is `Counter::get(&c)`, with the borrow inserted automatically. Structs and `impl` get their own deep dive.

```rust
struct Counter { n: u32 }

impl Counter {
    fn new() -> Self { Counter { n: 0 } }      // associated fn
    fn get(&self) -> u32 { self.n }           // reads
    fn bump(&mut self) { self.n += 1; }        // mutates
    fn into_inner(self) -> u32 { self.n }     // consumes
}

let mut c = Counter::new();
c.bump();                    // auto-borrows &mut c
Counter::bump(&mut c);      // the same call, spelled out
println!("{}", c.get());    // 2
let n = c.into_inner();     // c is moved; using it after this is E0382
println!("{n}");            // 2
```

▶ Run: `cargo run -p basics-03-functions --example s08_methods`

**Quiz:** Does this compile?

```rust
let k = 3;
let f: fn(i32) -> i32 = |x| x * k;
```

▶ Must fail with E0308: [snippets/s08_quiz_capturing_closure_to_fn_ptr.rs](snippets/s08_quiz_capturing_closure_to_fn_ptr.rs)

- **A.** Yes: any closure with a matching signature coerces to `fn`
- **B.** No: E0308, the closure captures `k`
- **C.** Yes, because `k` is `Copy`

<details>
<summary>Answer</summary>

**B.** No: E0308, the closure captures `k`

Right. A function pointer is just a code address with nowhere to store `k`. rustc: "closures can only be coerced to `fn` types if they do not capture any variables". Use `impl Fn(i32) -> i32` or `Box<dyn Fn(i32) -> i32>` instead.

</details>

**Quiz:** With the `Counter` above, what happens on the second call?

```rust
let c = Counter { n: 1 };
let a = c.into_inner();
let b = c.into_inner();
```

▶ Must fail with E0382: [snippets/s08_quiz_into_inner_moves.rs](snippets/s08_quiz_into_inner_moves.rs)

- **A.** Returns 1 again
- **B.** E0382: use of moved value `c`
- **C.** E0596: `c` needs to be `mut`

<details>
<summary>Answer</summary>

**B.** E0382: use of moved value `c`

Right. `into_inner(self)` takes the receiver by value, and `Counter` isn't `Copy`, so the first call moves `c`. rustc adds: "`Counter::into_inner` takes ownership of the receiver `self`, which moves `c`".

</details>

<a id="ex"></a>

## Exercises

Work in `src/exercises.rs`: each exercise is a function with a `todo!()` body. Check your work with `cargo test -p basics-03-functions` (the tests are in `tests/exercises.rs`). The reference solutions are in `src/solutions.rs`; `cargo test -p basics-03-functions --features solutions` runs the same tests against them.

### [Easy] 1. Expression-only max

Write `fn max3(a: i32, b: i32, c: i32) -> i32` using no `return`, no `mut` and no standard-library helpers (`max`, `cmp`).

<details>
<summary>Hint</summary>

`if/else` is an expression. Bind the larger of two to a `let`, then make the final comparison the tail.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn max3(a: i32, b: i32, c: i32) -> i32 {
    let ab = if a > b { a } else { b };
    if ab > c { ab } else { c } // no semicolon: this is the return value
}
// max3(3, 9, 4) == 9
```

This is `max3` in [src/solutions.rs](src/solutions.rs).

</details>

### [Medium] 2. Early returns with diverging else

Write `fn parse_pair(s: &str) -> Option<(i32, i32)>` that parses `"3, 4"` into `Some((3, 4))` and returns `None` for anything malformed (`"3;4"`, `"x,1"`). Use `let`-`else` with early `return`, then explain why the `else` block type-checks. Bonus: write the same function with the `?` operator as `parse_pair_q`.

<details>
<summary>Hint</summary>

`str::split_once(',')` returns `Option<(&str, &str)>`. The `else` block of a `let`-`else` must diverge.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn parse_pair(s: &str) -> Option<(i32, i32)> {
    let Some((l, r)) = s.split_once(',') else {
        return None;
    };
    let Ok(a) = l.trim().parse::<i32>() else {
        return None;
    };
    let Ok(b) = r.trim().parse::<i32>() else {
        return None;
    };
    Some((a, b))
}
// The else block must have type !, and `return None` does (return is a
// diverging expression). The same thing with the ? operator:
pub fn parse_pair_q(s: &str) -> Option<(i32, i32)> {
    let (l, r) = s.split_once(',')?;
    Some((l.trim().parse().ok()?, r.trim().parse().ok()?))
}
```

Both are in [src/solutions.rs](src/solutions.rs). Clippy's `question_mark` lint would suggest the `?` version for the first one, which is why the solution file allows that lint there.

</details>

### [Medium] 3. A stateful counter closure

Write `fn make_counter() -> impl FnMut() -> u32` so that each returned counter yields 1, 2, 3, … independently of other counters.

<details>
<summary>Hint</summary>

The state has to live inside the closure, so it must be moved in. Which trait does a closure that mutates its own captured state implement?

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn make_counter() -> impl FnMut() -> u32 {
    let mut n = 0;
    move || {
        n += 1; // mutates the closure's own copy of n
        n
    }
}

let mut next = make_counter();       // mut: calling FnMut needs &mut
println!("{} {} {}", next(), next(), next());   // 1 2 3
let mut other = make_counter();
println!("{}", other());              // 1
// Without `move`, n would be borrowed from a stack frame that has
// already returned, and the compiler rejects it (E0373).
```

▶ Run: `cargo run -p basics-03-functions --example ex3_make_counter` (the function is also in [src/solutions.rs](src/solutions.rs))

▶ Without `move`, must fail with E0373: [snippets/ex3_counter_without_move.rs](snippets/ex3_counter_without_move.rs)

</details>

### [Harder] 4. Function composition

Write a generic `compose(f, g)` that returns a closure computing `g(f(x))` for `i32`. It must accept plain functions, non-capturing closures and capturing closures alike. Why would a version taking `fn(i32) -> i32` parameters be strictly less useful?

<details>
<summary>Hint</summary>

Two type parameters with `Fn(i32) -> i32` bounds, a `where` clause, and `impl Fn(i32) -> i32` in return position. The returned closure must own `f` and `g`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn compose<F, G>(f: F, g: G) -> impl Fn(i32) -> i32
where
    F: Fn(i32) -> i32,
    G: Fn(i32) -> i32,
{
    move |x| g(f(x))
}

let offset = 10;
let h = compose(|x| x * 2, move |x| x + offset);
println!("{}", h(5));                 // 20

fn sq(x: i32) -> i32 { x * x }
println!("{}", compose(sq, sq)(3));   // 81
// A fn-pointer version would reject the capturing closure
// `move |x| x + offset` (it can't coerce to fn), and each call would be
// an indirect call through a pointer instead of a static, inlinable one.
```

▶ Run: `cargo run -p basics-03-functions --example ex4_compose` (the function is also in [src/solutions.rs](src/solutions.rs))

</details>

<a id="recap"></a>

## Cheat sheet

|   |   |
|---|---|
| `fn f(a: T, b: U) -> R { .. }` | Every parameter annotated; no `->` means `()`. |
| `fn f((a, b): (T, U))` | Parameters are irrefutable patterns. |
| Statement kinds | `let`, item declarations, `expr;`. Everything else is an expression. |
| `x = 5` | An expression of type `()`; assignments don't chain. |
| `{ stmts; tail }` | Value is `tail`; no tail (trailing `;`) means `()`. |
| `if c { a }` (no else) | Type `()`; `a` must be `()` too. |
| `return v` | Early exit from the innermost fn *or closure*; tail for the normal path. |
| `'a: { .. break 'a v; .. }` | Labelled block with a value (1.65+). |
| `-> !` | Diverging fn. `panic!`, `loop {}`, `exit`, `return`, `break`, `continue`, `todo!` are `!`, which coerces to any type. |
| Nested `fn` | Scoped item; cannot capture locals (E0434). Use a closure. |
| `T` / `&T` / `&mut T` | Move or copy / shared borrow / exclusive borrow; `&mut` is explicit at call sites. |
| `\|x\| x + 1`, `move \|\| ..` | Closure; one inferred type; captures by ref, mut ref or value; `move` forces by value. |
| `Fn` ⊂ `FnMut` ⊂ `FnOnce` | Reads / mutates / moves out its captures. Accept the weakest bound you need. |
| `fn(i32) -> i32` | Function pointer; fn items and non-capturing closures coerce to it. |
| `impl Fn(i32) -> i32` | Generic over any callable; preferred for parameters and returned closures. |
| `&self` / `&mut self` / `self` | Method receivers; `v.m()` is `Type::m(&v)` with auto-borrow. |

Reference: [The Book, ch. 3.3](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html) · [ch. 13.1 Closures](https://doc.rust-lang.org/book/ch13-01-closures.html) · [Reference: statements and expressions](https://doc.rust-lang.org/reference/statements-and-expressions.html) · [std: the never type](https://doc.rust-lang.org/std/primitive.never.html) · [std: fn pointers](https://doc.rust-lang.org/std/primitive.fn.html)

---

[← Back to the Rust Basics overview](../README.md) · [Next: Control flow →](../04-control-flow/README.md)
