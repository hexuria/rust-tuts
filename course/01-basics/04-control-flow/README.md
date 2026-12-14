*Rust Basics · Deep dive 4 of 12*

# Control flow, properly

In Rust, `if`, `match`, `loop` and blocks are expressions with types, conditions must be real `bool`s, and how you write a `for` loop decides whether you move, borrow or mutate the collection. This page works through all of it. Every code block is checked against rustc 1.97 (edition 2024): blocks that run are examples in this crate, blocks that must fail are snippets that produce exactly the error stated. You can also paste any of them into the [Rust Playground](https://play.rust-lang.org/).

## How to use this lesson

This lesson is the Cargo package `basics-04-control-flow`:

- `examples/`: every runnable block, named by section (`s02_while_collatz.rs`). Run one with `cargo run -p basics-04-control-flow --example <name>`; the `▶ Run` line under each block gives the exact command.
- `snippets/`: blocks that must fail to compile (or must warn), each with the expected error in its first lines. Try one from this directory with `rustc --edition 2024 --crate-type lib snippets/<name>.rs`.
- `src/exercises.rs`: the graded exercises at the end. Check your work with `cargo test -p basics-04-control-flow`; the reference solutions are in `src/solutions.rs` (`cargo test -p basics-04-control-flow --features solutions`).
- `cargo xtask check course/01-basics/04-control-flow` (from the repo root) verifies all of the above.

**Sections:** [1 · if / else](#s1) · [2 · loop & while](#s2) · [3 · for & ranges](#s3) · [4 · Iterating collections](#s4) · [5 · Loop labels](#s5) · [6 · if let, let-else, return](#s6) · [7 · match](#s7) · [Exercises](#ex) · [Cheat sheet](#recap)

<a id="s1"></a>

## `if` / `else`: an expression with a type

`if` in Rust is an expression. Each branch is a block, and the block's final expression (no trailing semicolon) is the branch's value. That means there is no separate ternary operator: `if c { a } else { b }` *is* the ternary. The braces are mandatory; the parentheses around the condition are not (and `rustc` warns if you add them).

```rust
fn classify(n: i32) -> &'static str {
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else if n < 10 {
        "small"
    } else {
        "large"
    }                       // the whole chain is the function's tail expression
}

let n = 7;
let parity = if n % 2 == 0 { "even" } else { "odd" };
println!("{n} is {parity}");   // 7 is odd
```

▶ Run: `cargo run -p basics-04-control-flow --example s01_if_is_an_expression` (adds a line that calls `classify`)

### Type agreement

When an `if` is used as a value, every branch must produce the same type. The compiler does not find a "common supertype"; it unifies the branch types, and if they differ you get `` error[E0308]: `if` and `else` have incompatible types ``. An `if` with no `else` has type `()`, so it can't produce a value: `let x: i32 = if c { 1 };` is `` error[E0317]: `if` may be missing an `else` clause `` (see the quiz below).

One escape hatch: expressions that never finish, such as `panic!()`, `return`, `break` and `continue`, have the *never type* `!`, which coerces to any type. So a diverging branch never breaks type agreement.

```rust
let x: u32 = if n > 0 { n as u32 } else { panic!("negative") };  // ok: ! coerces to u32

// let y = if n > 2 { 1 } else { "one" };
// error[E0308]: `if` and `else` have incompatible types
```

▶ Run: `cargo run -p basics-04-control-flow --example s01_diverging_branch`

▶ The commented-out line must fail with E0308: [snippets/s01_if_else_incompatible_types.rs](snippets/s01_if_else_incompatible_types.rs)

### No truthiness

The condition must have type `bool`. There is no implicit conversion from integers, pointers, `Option`, empty strings or empty collections. Say what you mean instead.

```rust
let n = 3;
// if n { ... }        // error[E0308]: mismatched types: expected `bool`, found integer
if n != 0 { println!("n is non-zero"); }

let v: Vec<i32> = Vec::new();
if !v.is_empty() { println!("v has items"); }
let opt: Option<i32> = None;
if opt.is_some() { println!("opt is Some"); }    // or better: if let Some(x) = opt (section 6)
```

▶ Run: `cargo run -p basics-04-control-flow --example s01_no_truthiness`

▶ The commented-out line must fail with E0308: [snippets/s01_integer_is_not_bool.rs](snippets/s01_integer_is_not_bool.rs)

> A nice side effect: the classic C bug `if (x = 3)` can't happen. In Rust `if n = 3 { }` is an assignment expression of type `()`, so it fails with E0308 (expected `bool`, found `()`), and rustc asks whether you meant `==` ([snippets/s01_assignment_in_condition.rs](snippets/s01_assignment_in_condition.rs)).

**Quiz:** What happens when you compile this?

```rust
let n = 3;
let x: i32 = if n > 2 { 1 };
```

▶ Must fail with E0317: [snippets/s01_quiz_if_missing_else.rs](snippets/s01_quiz_if_missing_else.rs)

- **A.** Compiles; `x` is 1
- **B.** Error E0317: `if` may be missing an `else` clause
- **C.** Compiles; `x` would be 0 when the condition is false

<details>
<summary>Answer</summary>

**B.** Error E0317: `if` may be missing an `else` clause

Right. Without an `else`, the false path produces `()`, which can't be an `i32`. The compiler doesn't care that `n > 2` happens to be true; type checking doesn't evaluate conditions.

</details>

**Quiz:** Which line compiles?

- **A.** `let s = if ok { "yes" } else { String::from("no") };`
- **B.** `if items.len() { println!("non-empty"); }`
- **C.** `let d = if b != 0 { a / b } else { return None };` (inside a fn returning `Option`)

<details>
<summary>Answer</summary>

**C.** `let d = if b != 0 { a / b } else { return None };` (inside a fn returning `Option`)

Right. `return None` has type `!`, which coerces to whatever the other branch produces. The first option mixes `&str` and `String` (E0308, "`if` and `else` have incompatible types", [snippets/s01_quiz_str_vs_string_branches.rs](snippets/s01_quiz_str_vs_string_branches.rs)), and the second uses a `usize` as a condition (E0308, [snippets/s01_quiz_usize_condition.rs](snippets/s01_quiz_usize_condition.rs)).

</details>

### Pitfalls

- A stray semicolon in a branch turns its value into `()`: `if c { 1; } else { 2 }` is a type mismatch ([snippets/s01_stray_semicolon_in_branch.rs](snippets/s01_stray_semicolon_in_branch.rs)).
- Long `else if` chains that test the same value are usually clearer as a `match` (section 7), which also checks exhaustiveness.
- When `if` is used as a statement (value discarded), the branches must be `()`. That's why a lone `if c { 5 }` as a statement errors with "expected `()`, found integer" ([snippets/s01_if_statement_with_value.rs](snippets/s01_if_statement_with_value.rs)).

<a id="s2"></a>

## `loop` and `while`

`loop` repeats forever until a `break`. Because the compiler knows a `loop` body only exits through `break`, a `loop` can produce a value: `break expr`. Its type is the type of the break values; a `loop` with no `break` at all has type `!` (it never finishes).

```rust
let mut tries = 0;
let found = loop {
    tries += 1;
    if tries * tries > 50 {
        break tries;          // the loop expression evaluates to tries
    }
};
println!("found {found}");   // found 8
```

▶ Run: `cargo run -p basics-04-control-flow --example s02_loop_break_value`

`while cond { ... }` checks a `bool` condition before each iteration. It always has type `()`: the loop can end because the condition became false, and there would be no value in that case. So `break value` inside `while` (or `for`) is rejected.

```rust
// Collatz steps for 27
let mut n = 27u64;
let mut steps = 0;
while n != 1 {
    n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
    steps += 1;
}
println!("steps {steps}");   // steps 111

// let x = while i < 5 { if i == 3 { break i; } i += 1; };
// error[E0571]: `break` with value from a `while` loop
```

▶ Run: `cargo run -p basics-04-control-flow --example s02_while_collatz`

▶ The commented-out line must fail with E0571: [snippets/s02_break_value_from_while.rs](snippets/s02_break_value_from_while.rs)

> Prefer `loop` over `while true`. Besides reading better, `rustc` knows `loop` diverges unless broken, which matters for initialisation analysis and the loop's type. `while true` even triggers a lint: "denote infinite loops with `loop { ... }`" ([snippets/s02_while_true_lint.rs](snippets/s02_while_true_lint.rs)).

**Quiz:** What is printed?

```rust
let mut i = 1;
let v = loop {
    i *= 3;
    if i > 20 { break i - 1; }
};
println!("{v}");
```

▶ Run: `cargo run -p basics-04-control-flow --example s02_quiz_loop_value`

- **A.** 26
- **B.** 80
- **C.** Compile error: `break` can't carry a value

<details>
<summary>Answer</summary>

**A.** 26

Right. `i` goes 3, 9, 27; 27 > 20, so the loop evaluates to 27 - 1 = 26, and that becomes the value of `v`.

</details>

**Quiz:** Which of these compiles?

- **A.** `let r = for i in 0..3 { if i == 1 { break i; } };`
- **B.** `let r = while true { break 5; };`
- **C.** `let r = loop { break 5; };`

<details>
<summary>Answer</summary>

**C.** `let r = loop { break 5; };`

Right. Only `loop` may break with a value. `for` and `while` can finish without a `break`, so they are always `()`; the other two are E0571 ("`break` with value from a `for`/`while` loop"), even `while true` ([snippets/s02_quiz_break_value_from_for.rs](snippets/s02_quiz_break_value_from_for.rs), [snippets/s02_quiz_break_value_from_while_true.rs](snippets/s02_quiz_break_value_from_while_true.rs)).

</details>

### Pitfalls

- `break;` with no value in a `loop` whose other breaks carry values is a type mismatch (it means `break ()`): [snippets/s02_bare_break_in_valued_loop.rs](snippets/s02_bare_break_in_valued_loop.rs).
- A `while` loop over indices (`while i < v.len()`) is legal but usually worse than `for`: you pay a bounds check on every `v[i]` and risk off-by-one errors.

<a id="s3"></a>

## `for` and ranges

`for pat in expr` calls `IntoIterator::into_iter(expr)` once and then pulls items with `next()` until `None`. The loop variable is a pattern, so you can destructure (`for (i, x) in ...`, `for &x in ...`). Ranges are the commonest source:

| Syntax | Type | Yields |
|---|---|---|
| `0..5` | `Range` | 0 1 2 3 4 (end excluded) |
| `0..=5` | `RangeInclusive` | 0 1 2 3 4 5 |
| `(0..5).rev()` | `Rev<Range>` | 4 3 2 1 0 |
| `(0..10).step_by(3)` | `StepBy<Range>` | 0 3 6 9 |
| `5..1` | `Range` | nothing (empty, not backwards) |
| `'a'..='e'` | `RangeInclusive<char>` | a b c d e |

▶ Run: `cargo run -p basics-04-control-flow --example s03_range_table` prints every row of this table.

```rust
for i in (0..=10).step_by(5) { print!("{i} "); }        // 0 5 10
println!();
for i in (0..11).rev().step_by(3) { print!("{i} "); }   // 10 7 4 1
println!();
for i in (0..11).step_by(3).rev() { print!("{i} "); }   // 9 6 3 0
println!();
for c in 'a'..='e' { print!("{c}"); }                    // abcde
println!();

let len = 3usize;
for i in (0..len).rev() { print!("{i} "); }             // 2 1 0, no usize underflow
println!();
```

▶ Run: `cargo run -p basics-04-control-flow --example s03_ranges`

Order matters with `rev` and `step_by`: `rev().step_by(3)` starts from the last element and steps down; `step_by(3).rev()` first picks every third element from the front, then walks those backwards. Note also that `step_by(0)` panics (`cargo run -p basics-04-control-flow --example s03_step_by_zero_panics`).

> Method calls bind tighter than `..`, so `0..10.step_by(3)` parses as `0..(10.step_by(3))` and fails with `` error[E0689]: can't call method `step_by` on type `{integer}` ``. Wrap the range in parentheses: `(0..10).step_by(3)` ([snippets/s03_method_binds_tighter_than_range.rs](snippets/s03_method_binds_tighter_than_range.rs)).

**Quiz:** What does `for i in (1..=9).rev().step_by(4) { print!("{i} "); }` print?

- **A.** 1 5 9
- **B.** 9 5 1
- **C.** 8 4

<details>
<summary>Answer</summary>

**B.** 9 5 1

Right. `(1..=9).rev()` yields 9, 8, ..., 1, and `step_by(4)` takes the first element and every fourth after it: 9, 5, 1. The `s03_range_table` example prints it.

</details>

**Quiz:** How many times does the body of `for i in 10..0 { ... }` run?

- **A.** 10 (it counts down)
- **B.** 0
- **C.** It panics because start > end

<details>
<summary>Answer</summary>

**B.** 0

Right. A range with `start >= end` is simply empty. To count down, write `(0..10).rev()` (or `(1..=10).rev()` for 10 down to 1). The `s03_range_table` example counts the iterations of `10..0`.

</details>

### Pitfalls

- Off-by-one: `1..n` stops at `n - 1`. Use `1..=n` when the end belongs in the loop.
- `.rev()` needs a double-ended iterator, and `step_by(k).rev()` additionally needs an exact length. `(1..=10).step_by(3).rev()` on `i32` fails (E0277, `RangeInclusive<i32>: ExactSizeIterator` not satisfied, [snippets/s03_step_by_rev_needs_exact_size.rs](snippets/s03_step_by_rev_needs_exact_size.rs)); `(1..11).step_by(3).rev()` works.
- Counting down with `usize` using `while i >= 0` is always true (rustc warns: "comparison is useless due to type limits") and `i -= 1` at zero panics in debug builds. `(0..n).rev()` avoids both.

<a id="s4"></a>

## Iterating arrays and vectors: by value, `&`, `&mut`

What you put after `in` decides what the loop variable is and what happens to the collection. For a `Vec<T>` named `v`:

| Write | Same as | Item type | `v` afterwards |
|---|---|---|---|
| `for x in v` | `v.into_iter()` | `T` (owned) | moved, unusable |
| `for x in &v` | `v.iter()` | `&T` | unchanged |
| `for x in &mut v` | `v.iter_mut()` | `&mut T` | possibly modified |

```rust
let names = vec![String::from("ana"), String::from("bo")];
for n in &names { print!("{} ", n.len()); }     // n: &String
println!("{}", names.len());                   // 3 2 2: still usable

let mut nums = vec![1, 2, 3];
for x in &mut nums { *x *= 10; }               // x: &mut i32, deref to write
for x in nums.iter_mut() { *x += 1; }          // same thing, spelled out
println!("{nums:?}");                          // [11, 21, 31]

for s in names { let owned: String = s; println!("{owned}"); } // consumes names
// println!("{}", names.len());  // error[E0382]: borrow of moved value: `names`
```

▶ Run: `cargo run -p basics-04-control-flow --example s04_iterate_by_ref_mut_value`

▶ The commented-out line must fail with E0382: [snippets/s04_for_loop_moves_vec.rs](snippets/s04_for_loop_moves_vec.rs)

### Arrays iterate by value

Arrays implement `IntoIterator` by value since Rust 1.53, and since edition 2021 (so also in 2024, which this course uses) `arr.into_iter()` yields values too (in 2015/2018, the method-call form yielded references for backward compatibility). Because `[i32; 3]` is `Copy`, iterating it by value copies it and the original stays usable.

```rust
let arr = [1, 2, 3];
for x in arr { let y: i32 = x; }           // by value (array is Copy, so arr survives)
for x in arr.iter() { let y: &i32 = x; }   // by reference
for &x in &arr { let y: i32 = x; }         // pattern &x copies the i32 out of the &i32
```

▶ Run: `cargo run -p basics-04-control-flow --example s04_arrays_by_value` (prints each `y`, and adds the `arr.into_iter()` form)

### `enumerate` and `zip`

Instead of indexing, attach an index with `enumerate()` (yields `(usize, item)`) or walk two sequences in lockstep with `zip()`, which stops at the shorter one.

```rust
let fruits = ["apple", "fig", "kiwi"];
for (i, f) in fruits.iter().enumerate() { print!("{i}:{f} "); }
// 0:apple 1:fig 2:kiwi

let prices = [3, 1, 2, 9];
for (f, p) in fruits.iter().zip(prices.iter()) { print!("{f}=${p} "); }
// apple=$3 fig=$1 kiwi=$2      (the 9 is ignored)

let mut nums = vec![11, 21, 31];   // as left by the previous block
for (i, x) in nums.iter_mut().enumerate() { *x += i as i32; }
// [11, 21, 31] becomes [11, 22, 33]
```

▶ Run: `cargo run -p basics-04-control-flow --example s04_enumerate_zip`

**Quiz:** Why doesn't this compile?

```rust
let mut v = vec![1, 2, 3];
for x in &mut v { x *= 2; }
```

▶ Must fail with E0368: [snippets/s04_quiz_compound_assign_needs_deref.rs](snippets/s04_quiz_compound_assign_needs_deref.rs)

- **A.** `v` must be iterated with `.iter_mut()`, not `&mut v`
- **B.** `x` is a `&mut i32`; you must write `*x *= 2`
- **C.** `x` needs to be declared `mut x`

<details>
<summary>Answer</summary>

**B.** `x` is a `&mut i32`; you must write `*x *= 2`

Right. The error is E0368: `*=` cannot be applied to `&mut {integer}`. Assignment operators don't auto-deref the left side, so you dereference explicitly. (Method calls like `x.push(..)` do auto-deref, which is why this surprises people.)

</details>

**Quiz:** What happens here?

```rust
let mut v = vec![1, 2, 3];
for x in &v {
    if *x == 2 { v.push(4); }
}
```

▶ Must fail with E0502: [snippets/s04_quiz_push_while_iterating.rs](snippets/s04_quiz_push_while_iterating.rs)

- **A.** Runs and prints nothing; `v` ends as `[1, 2, 3, 4]`
- **B.** Infinite loop, since the vector keeps growing
- **C.** Compile error E0502: `v` is borrowed immutably by the loop

<details>
<summary>Answer</summary>

**C.** Compile error E0502: `v` is borrowed immutably by the loop

Right. The iterator holds a shared borrow of `v` for the whole loop, so `push` (which needs `&mut v`) is rejected. This is the borrow checker preventing iterator invalidation, a classic C++ bug, at compile time. Collect changes first, or loop over indices if you truly must.

</details>

### Pitfalls

- `for x in v` where you meant `&v`: the vector is consumed and later uses fail with E0382. Default to `&v` unless you want ownership of each element.
- Index loops (`for i in 0..v.len() { v[i] }`) compile but are less idiomatic; use `enumerate()` when you need the index.
- `zip` silently truncates to the shorter input. If lengths must match, check them first.

<a id="s5"></a>

## Loop labels: `'outer` with `break` and `continue`

A plain `break` or `continue` affects the innermost loop. To target an enclosing one, put a label (an apostrophe plus an identifier) before it, and name it: `break 'outer;` or `continue 'outer;`. Labels work on `loop`, `while` and `for`.

```rust
let grid = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
let mut hit = None;
'outer: for (r, row) in grid.iter().enumerate() {
    for (c, &v) in row.iter().enumerate() {
        if v == 5 {
            hit = Some((r, c));
            break 'outer;            // leaves both loops
        }
    }
}
println!("{hit:?}");                   // Some((1, 1))

'rows: for row in &grid {
    for &v in row {
        if v % 2 == 0 { continue 'rows; }  // skip the rest of this row
        print!("{v} ");
    }
}
println!();
// 1 7
```

▶ Run: `cargo run -p basics-04-control-flow --example s05_labels`

A labelled `loop` can also break with a value from an inner loop, and since Rust 1.65 any labelled *block* can be exited early with a value. This is a clean replacement for "search with a flag variable".

```rust
let mut a = 0;
let res = 'search: loop {
    loop {
        a += 1;
        if a == 4 { break 'search a * 100; }   // value for the outer loop
        if a % 2 == 0 { break; }               // just leaves the inner loop
    }
};
println!("{res}");                               // 400

let size = 'blk: {
    if a > 3 { break 'blk "big"; }
    "small"
};                                                 // "big"
println!("{size}");
```

▶ Run: `cargo run -p basics-04-control-flow --example s05_labelled_break_value`

**Quiz:** What is `count` at the end?

```rust
let mut count = 0;
'outer: for i in 0..3 {
    for j in 0..3 {
        if j == 2 { continue 'outer; }
        if i == 2 { break 'outer; }
        count += 1;
    }
}
println!("{count}");
```

▶ Run: `cargo run -p basics-04-control-flow --example s05_quiz_label_count`

- **A.** 6
- **B.** 4
- **C.** 5

<details>
<summary>Answer</summary>

**B.** 4

Right. For i = 0 and i = 1, j = 0 and j = 1 each add one (4 total), then j = 2 jumps to the next i. At i = 2, j = 0 hits `break 'outer` before incrementing.

</details>

### Pitfalls

- Labels need the leading apostrophe and a colon: `'outer: for ...`. Writing `break outer` (no apostrophe) is parsed as breaking with the value of a variable named `outer`.
- A labelled block can only be left by naming its label: an unlabelled `break` directly inside it is E0695 ([snippets/s05_unlabelled_break_in_block.rs](snippets/s05_unlabelled_break_in_block.rs)), and `continue 'blk` is E0696 ([snippets/s05_continue_to_block.rs](snippets/s05_continue_to_block.rs)); `continue` only targets loops.
- Deeply nested labelled loops are often a sign the inner part wants to be a function with an early `return`.

<a id="s6"></a>

## `if let`, `let`-`else`, `while let` and early return

`if let PATTERN = EXPR { ... } else { ... }` runs the block only when the pattern matches, binding its variables for that block. It's a `match` with one interesting arm and a catch-all, and like `if` it's an expression.

```rust
enum Cmd { Move { dx: i32, dy: i32 }, Say(String), Quit }   // the enum from section 7

let cfg: Option<u16> = Some(8080);
if let Some(port) = cfg {
    println!("port {port}");     // port is only in scope here
} else {
    println!("default");
}

let c = Cmd::Say("hi".into());
if let Cmd::Say(msg) = &c {     // match on a reference: msg is &String, c isn't moved
    println!("says {msg}");
}
```

▶ Run: `cargo run -p basics-04-control-flow --example s06_if_let`

### `let`-`else` (Rust 1.65+)

`let PATTERN = EXPR else { DIVERGE };` binds the pattern's variables in the *enclosing* scope, or runs the `else` block, which must diverge (`return`, `break`, `continue`, `panic!`...). It flattens the "guard clause" style and avoids rightward drift.

```rust
fn parse_kv(line: &str) -> Option<(&str, i32)> {
    let Some((k, v)) = line.split_once('=') else {
        return None;
    };
    let Ok(n) = v.trim().parse::<i32>() else {
        return None;
    };
    Some((k.trim(), n))             // k, v, n are all in scope here
}
// parse_kv("a = 5") == Some(("a", 5)); parse_kv("nope") == None; parse_kv("b=x") == None
```

▶ Run: `cargo run -p basics-04-control-flow --example s06_let_else` (adds a `main` that prints those three calls)

### `while let`

`while let` loops as long as the pattern matches. The idiomatic use is draining something that returns `Option`:

```rust
let mut stack = vec![1, 2, 3];
while let Some(top) = stack.pop() {
    print!("{top} ");               // 3 2 1
}
println!();

let mut it = [10, 20, 30].into_iter();
while let Some(x) = it.next() {
    if x == 20 { break; }
    print!("{x} ");                 // 10
}
println!();
println!("rest {:?}", it.collect::<Vec<_>>()); // rest [30]: the iterator kept its place
```

▶ Run: `cargo run -p basics-04-control-flow --example s06_while_let`

### Early return

`return expr` leaves the function immediately. Idiomatic Rust uses the tail expression for the normal result and `return` for early exits from inside loops or guards. Because `return` has type `!`, it fits anywhere a value is expected.

```rust
fn first_even(xs: &[i32]) -> Option<i32> {
    for &x in xs {
        if x % 2 == 0 { return Some(x); }   // early exit from inside the loop
    }
    None                                   // tail expression: the normal result
}

// continue and break are diverging too, so they work in match arms:
let mut sum = 0;
for s in ["1", "x", "3"] {
    let n: i32 = match s.parse() { Ok(n) => n, Err(_) => continue };
    sum += n;
}                                          // sum == 4
```

▶ Run: `cargo run -p basics-04-control-flow --example s06_early_return`

> The `?` operator is sugar for exactly this pattern: on `Err`/`None` it does an early `return`. It's covered in the Errors deep dive.

**Quiz:** What does the compiler say?

```rust
let s = "42";
let Ok(n) = s.parse::<i32>() else {
    println!("bad input");
};
println!("{n}");
```

▶ Must fail with E0308: [snippets/s06_quiz_let_else_must_diverge.rs](snippets/s06_quiz_let_else_must_diverge.rs)

- **A.** Nothing; it prints 42
- **B.** E0308: `else` clause of `let...else` does not diverge
- **C.** Error: `n` is not in scope after the `let`

<details>
<summary>Answer</summary>

**B.** E0308: `else` clause of `let...else` does not diverge

Right. If the `else` block could fall through, `n` would be uninitialised afterwards, so the block must have type `!`. Add `return`, `panic!`, or (in a loop) `continue`/`break`. Checking is static: the fact that "42" parses doesn't matter.

</details>

**Quiz:** This course uses edition 2024, where `if let Some(x) = a && x > 0 { ... }` compiles. What happens if you compile it with `--edition 2021`?

- **A.** Works: matches `Some` and checks `x > 0`
- **B.** Error: let chains are only allowed in Rust 2024 or later
- **C.** Parses as `a && x > 0` and errors because `a` isn't `bool`

<details>
<summary>Answer</summary>

**B.** Error: let chains are only allowed in Rust 2024 or later

Right. Let chains were stabilised in Rust 1.88 for edition 2024 only; rustc's message is exactly "let chains are only allowed in Rust 2024 or later". In 2021, nest an `if` inside the `if let`, use a `match` arm with a guard (`Some(x) if x > 0 =>`), or `if let Some(x) = a.filter(|&x| x > 0)`. The 2024 version runs as `cargo run -p basics-04-control-flow --example s06_quiz_let_chains_2024`.

</details>

### Pitfalls

- `if let Some(x) = opt` on an owned `Option<String>` moves the `String` out of `opt`. Match on `&opt` (or `opt.as_ref()`) to borrow instead.
- `if let` silently ignores the other cases. When there are several variants that each matter, `match` gives you exhaustiveness checking.
- `while let Some(x) = v.pop()` ends when the vector is empty. On a `Vec<Option<T>>`, `pop()` returns `Option<Option<T>>` and `x` is itself an `Option<T>`, so a `None` *element* does not stop the loop (`cargo run -p basics-04-control-flow --example s06_while_let_vec_of_options`).

<a id="s7"></a>

## `match` as control flow

`match` compares a value against patterns top to bottom and runs the first arm that matches. It's an expression (all arms must agree in type, modulo `!`), and it must be **exhaustive**: every possible value must be covered, or you get `error[E0004]: non-exhaustive patterns`, which names an example that isn't covered.

```rust
fn describe(n: i32) -> &'static str {
    match n {
        0 => "zero",
        1 | 2 | 3 => "small",            // | : any of these patterns
        x if x < 0 => "negative",        // binding + guard
        x if x % 2 == 0 => "even",
        _ => "odd",                       // wildcard: everything else
    }
}
// 0 2 -5 8 9  ->  zero small negative even odd

fn grade(score: u32) -> char {
    match score {
        90..=100 => 'A',                  // inclusive range pattern
        80..=89 => 'B',
        70..=79 => 'C',
        0..=69 => 'F',
        _ => '?',                         // still needed: 101..=u32::MAX
    }
}

let age = 15u8;
match age {
    n @ 13..=19 => println!("teen {n}"),  // @ binds the value while testing a range
    n => println!("{n}"),
}
```

▶ Run: `cargo run -p basics-04-control-flow --example s07_match_patterns` (adds calls that print the `describe` and `grade` results)

### Matching enums with data

```rust
enum Cmd { Move { dx: i32, dy: i32 }, Say(String), Quit }

// cmd: Cmd
match cmd {
    Cmd::Move { dx, dy } if dx == 0 && dy == 0 => println!("noop"),
    Cmd::Move { dx, dy } => println!("move {dx},{dy}"),
    Cmd::Say(s) => println!("{s}"),
    Cmd::Quit => println!("quit"),
}
```

▶ Run: `cargo run -p basics-04-control-flow --example s07_match_enum` (the `match` is wrapped in `fn run(cmd: Cmd)` and called with each variant)

- **Guards** (`if cond` after a pattern) are arbitrary boolean expressions. The compiler does *not* reason about them for exhaustiveness: an arm with a guard counts as covering nothing.
- **Range patterns**: `a..=b` for integers and `char`; exclusive `a..b` patterns are stable since Rust 1.80. Bounds must be constants. (`cargo run -p basics-04-control-flow --example s07_exclusive_range_pattern`)
- **`|` patterns**: every alternative must bind the same names with the same types. `(x, 0) | (0, y)` is E0408 ("variable `y` is not bound in all patterns", [snippets/s07_or_pattern_unbound_variable.rs](snippets/s07_or_pattern_unbound_variable.rs)); `(x, 0) | (0, x)` is fine (the `s07_exclusive_range_pattern` example uses it).
- Arms are tried in order, so put specific arms before general ones. An arm that can never match triggers an `unreachable pattern` warning.

**Quiz:** Does this compile?

```rust
let n: u8 = 5;
match n {
    0 => println!("zero"),
    x if x > 0 => println!("positive"),
}
```

▶ Must fail with E0004: [snippets/s07_quiz_guard_not_exhaustive.rs](snippets/s07_quiz_guard_not_exhaustive.rs)

- **A.** Yes: a `u8` is either 0 or greater than 0
- **B.** No: E0004, `1_u8..=u8::MAX` not covered
- **C.** Yes, but it panics if no arm matches at run time

<details>
<summary>Answer</summary>

**B.** No: E0004, `1_u8..=u8::MAX` not covered

Right. Exhaustiveness checking ignores guards (rustc even notes "match arms with guards don't count towards exhaustivity"), so the second arm covers nothing as far as the compiler is concerned. Replace the guarded arm with `_` or with the pattern `1..=u8::MAX`.

</details>

**Quiz:** What does this print for `x = 7`?

```rust
match x {
    1..=5 | 10 => println!("a"),
    n @ (6 | 7) => println!("b{n}"),
    n if n > 5 => println!("c"),
    _ => println!("d"),
}
```

▶ Run: `cargo run -p basics-04-control-flow --example s07_quiz_at_binding` (with `let x = 7;`)

- **A.** c
- **B.** b7
- **C.** b7, then c

<details>
<summary>Answer</summary>

**B.** b7

Right. 7 matches the second arm's `(6 | 7)` and `@` binds it to `n`. `match` runs exactly one arm and never falls through, so the third arm isn't reached.

</details>

### Pitfalls

- A lowercase identifier in a pattern is a *binding*, not a comparison. `match x { limit => ... }` matches everything and shadows `limit`; compare against a variable with a guard (`v if v == limit`), or use a `const`.
- Reaching for `_ =>` on your own enums hides new variants added later. Listing variants explicitly lets the compiler tell you where to update code.
- For a one-off boolean test, `matches!(c, 'a'..='z')` is shorter than a full `match`.

<a id="ex"></a>

## Graded exercises

Work in `src/exercises.rs`: each exercise is a function with a `todo!()` body and the task in its doc comment. Check your work with `cargo test -p basics-04-control-flow` (the tests are in `tests/exercises.rs`). The reference solutions are in `src/solutions.rs`; `cargo test -p basics-04-control-flow --features solutions` runs the same tests against them.

### 1 · Warm-up: `sign` two ways

Write `fn sign(n: i32) -> i32` returning -1, 0 or 1, first as an `if`/`else if` expression without `return`, then as a `match` using a guard (`sign_match` in `src/exercises.rs`).

<details>
<summary>Hint</summary>

The whole `if` chain is the function's tail expression. For the `match`, handle `0` literally, then `x if x > 0`, then `_` (remember guards don't count for exhaustiveness).

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn sign(n: i32) -> i32 {
    if n > 0 { 1 } else if n < 0 { -1 } else { 0 }
}

pub fn sign_match(n: i32) -> i32 {
    match n {
        0 => 0,
        x if x > 0 => 1,
        _ => -1,
    }
}
```

Also in [src/solutions.rs](src/solutions.rs) (rustfmt-formatted).

</details>

### 2 · Core: skip bad lines with `let`-`else`

Write `fn parse_scores(lines: &[&str]) -> Vec<(String, u32)>` for lines like `"ana: 90"`. Skip lines without a colon or with a non-numeric score. `parse_scores(&["ana: 90", "garbage", "bo:x", "cy :75"])` should give `[("ana", 90), ("cy", 75)]`.

<details>
<summary>Hint</summary>

`split_once(':')` returns `Option<(&str, &str)>`. Inside a `for` loop, the `else` of a `let`-`else` can diverge with `continue`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn parse_scores(lines: &[&str]) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    for line in lines {
        let Some((name, score)) = line.split_once(':') else {
            continue;
        };
        let Ok(score) = score.trim().parse::<u32>() else {
            continue;
        };
        out.push((name.trim().to_string(), score));
    }
    out
}
```

Also in [src/solutions.rs](src/solutions.rs) (rustfmt-formatted).

</details>

### 3 · Core: nested search with a labelled block

Write `fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)>` that returns the first pair of indices `i < j` whose values add up to `target`, using nested `for` loops and a labelled break with a value (no `return`, no flag variable). `two_sum(&[2, 7, 11, 15], 9)` is `Some((0, 1))`.

<details>
<summary>Hint</summary>

Make the function body a labelled block: `'search: { for ... { for ... { break 'search Some((i, j)); } } None }`. Start the inner range at `i + 1`.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    'search: {
        for i in 0..nums.len() {
            for j in (i + 1)..nums.len() {
                if nums[i] + nums[j] == target {
                    break 'search Some((i, j));
                }
            }
        }
        None
    }
}
```

Also in [src/solutions.rs](src/solutions.rs) (rustfmt-formatted).

</details>

### 4 · Stretch: balanced brackets

Write `fn balanced(s: &str) -> bool` that checks `()`, `[]` and `{}` nest correctly, ignoring other characters. Expected: `"(a[b]{c})"` is true; `"(]"`, `"(("`, `")("` are false. Use `match` with `|` patterns, `let`-`else` and early `return`.

<details>
<summary>Hint</summary>

Push openers onto a `Vec<char>`. On a closer, `let Some(open) = stack.pop() else { return false; };` then check the pair with `matches!((open, c), ('(', ')') | ('[', ']') | ('{', '}'))`. At the end the stack must be empty.

</details>

<details>
<summary>Show solution</summary>

```rust
pub fn balanced(s: &str) -> bool {
    let mut stack = Vec::new();
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => stack.push(c),
            ')' | ']' | '}' => {
                let Some(open) = stack.pop() else {
                    return false;            // closer with nothing open
                };
                let ok = matches!((open, c), ('(', ')') | ('[', ']') | ('{', '}'));
                if !ok {
                    return false;            // wrong kind of closer
                }
            }
            _ => {}                          // ignore everything else
        }
    }
    stack.is_empty()                     // leftover openers mean unbalanced
}
```

Also in [src/solutions.rs](src/solutions.rs) (rustfmt-formatted).

</details>

<a id="recap"></a>

## Cheat sheet

| Construct | Key facts |
|---|---|
| `if c { a } else { b }` | Expression; `c` must be `bool`; branches must agree in type; no `else` means type `()` (E0317 if used as a value). |
| `loop { break v; }` | Only loop that can yield a value. No `break` at all: type `!`. |
| `while c { }` | Always `()`; `break v` is E0571 (same for `for`). |
| `a..b` / `a..=b` | Exclusive / inclusive end. `b <= a` is empty. `(a..b).rev()`, `(a..b).step_by(k)`, parentheses required. |
| `for x in v` / `&v` / `&mut v` | `into_iter()` (moves, `T`) / `iter()` (`&T`) / `iter_mut()` (`&mut T`, write via `*x`). |
| `.enumerate()` / `.zip(other)` | `(usize, item)` / pairs, stopping at the shorter input. |
| `'outer: for ...` | `break 'outer`, `continue 'outer`; `break 'label value` on `loop` or a labelled block. |
| `if let P = e { } else { }` | One-pattern match; bindings scoped to the block. Let chains (`&&`) need edition 2024. |
| `let P = e else { diverge };` | Bindings go to the enclosing scope; `else` must `return`/`break`/`continue`/panic. |
| `while let P = e { }` | Loop while the pattern matches; e.g. `while let Some(x) = stack.pop()`. |
| `match` | Exhaustive, first match wins, no fall-through. `\|` alternatives bind the same names; `a..=b` ranges; `n @ pat`; guards ignored for exhaustiveness. |
| `return` / `break` / `continue` / `panic!` | Type `!`: fit in any branch or arm. |

Reference: [The Book, ch. 3.5](https://doc.rust-lang.org/book/ch03-05-control-flow.html), [ch. 6.2 (match)](https://doc.rust-lang.org/book/ch06-02-match.html), [Reference: loop expressions](https://doc.rust-lang.org/reference/expressions/loop-expr.html), [Reference: patterns](https://doc.rust-lang.org/reference/patterns.html).

---

[← Back to the Rust Basics overview](../README.md) · [Next: Ownership →](../05-ownership/README.md)
