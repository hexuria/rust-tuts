# Primer: Control flow, properly

*This primer gives you one idea that makes all of Rust's control flow fit together (every construct is an expression with a type, and every exit has a target) and the small pieces of `Vec`, `matches!` and string handling the exercises use. The lesson follows.*

## The big picture

Control flow decides which code runs next. Every language has the same building blocks: choose (`if`, `match`), repeat (`loop`, `while`, `for`) and leave early (`break`, `continue`, `return`). Rust's versions look familiar, but three design choices change how you use them:

1. **They are expressions.** `if`, `match`, `loop` and blocks produce values, so you write `let kind = match n { ... };` instead of declaring a variable and assigning it in each branch.
2. **They are checked.** A condition must be a `bool`, a `match` must cover every possible value, and every branch must agree on a type. The compiler rejects the program otherwise.
3. **Loops are built on iterators.** There is no C-style `for (i = 0; i < n; i++)`. A `for` loop walks anything that can produce a sequence of items: a range, a slice, a `Vec`, the characters of a string.

The lesson goes construct by construct. This primer gives you the frame to hang them on, then covers what the exercises need beyond it.

## Mental model

**Every construct has a type, and you can read it off the code.**

```text
construct                  its type
if c { a } else { b }      the type of a (and b must match)
if c { a }                 ()   (no else, so there is no value when c is false)
match x { arms }           the type every arm agrees on
loop { ... break v; }      the type of v; never-ending loop: !
while c { }  /  for ..     always ()
'label: { ... }            the type of its tail, or of break 'label v
return v, break, continue  !    (they never produce a value here)
```

The last row is why a diverging expression fits anywhere: a `match` arm that does `return false` or `continue` has type `!`, which converts to whatever type the other arms have.

```rust
let n = 7;
let kind = match n % 2 {
    0 => "even",
    _ => "odd",
};                                     // &str: the type of every arm
let mut i = 1;
let first_square_over_20 = loop {
    if i * i > 20 {
        break i * i;                   // the loop's value comes from break
    }
    i += 1;
};
let unit: () = for _ in 0..3 {};       // for and while are always ()
println!("{kind} {first_square_over_20} {unit:?}");   // odd 25 ()
```

▶ Run: `cargo run -p basics-04-control-flow --example p01_every_construct_has_a_type`

**Every exit has a target.** Picture the nesting as boxes. Each early exit jumps out to a specific box:

```text
fn f() -> T {                          return v, or ?   ----------------> leaves f
    'outer: for a in .. {              break 'outer     ----------> after the outer loop
        for b in .. {                  continue 'outer  ----> next a
            ...                        break            ---> after the inner loop
        }                              continue         -> next b
    }
}
```

Unlabelled `break` and `continue` target the innermost loop. A label lets you name an outer one, and `break 'label value` also works on a plain labelled block (not only loops), which is how exercise 3 returns its answer without a flag variable.

## Why Rust does it this way

**No truthiness.** C, JavaScript and Python treat `0`, empty strings, null and empty collections as false. That saves keystrokes and causes bugs (is `0` a missing value or a real zero?). Rust requires a real `bool`, so you write `n != 0` or `v.is_empty()` and say what you mean.

**Exhaustive `match` instead of `switch`.** A C or Java `switch` falls through to the next case unless you remember `break`, and nothing makes you handle every case. Rust's `match` never falls through, and the compiler checks that the arms cover every value. When you later add a variant to an enum, every `match` that forgot it becomes a compile error instead of a silent bug.

**Iterator loops instead of index loops.** The classic `for (i = 0; i <= n; i++)` invites off-by-one errors and out-of-bounds reads. Iterating a collection directly cannot go out of bounds, and the compiler can often remove bounds checks entirely. You still can index (`nums[i]`, as exercise 3 does), but then each access is bounds-checked at run time.

**Labels instead of `goto`.** Java has labelled `break` and `continue` too; Rust adds values. A labelled block covers most of the cases where C code reaches for `goto` or a "found" flag.

## Before the exercises

**`Vec` as a stack.** Exercise 4 keeps the currently open brackets in a `Vec<char>` used as a stack: `push` adds to the end, `pop` removes from the end. `pop` returns an `Option`: `Some(item)`, or `None` when the vector is empty. It never panics, which is why `let Some(open) = stack.pop() else { return false; }` is the natural way to detect a closer with nothing open.

```rust
let mut stack = Vec::new();
stack.push('(');
stack.push('[');
println!("{stack:?}");                // ['(', '[']
println!("{:?}", stack.last());       // Some('['): peek without removing
println!("{:?}", stack.pop());        // Some('[')
println!("{:?}", stack.pop());        // Some('(')
println!("{:?}", stack.pop());        // None: empty, and no panic
println!("{}", stack.is_empty());     // true
```

▶ Run: `cargo run -p basics-04-control-flow --example p02_vec_as_stack`

Here is the bracket check traced on `"([)]"`, which the tests expect to fail:

```text
char   action                 stack after
(      push                   [ ( ]
[      push                   [ (, [ ]
)      pop gives [, want (    mismatch: return false
```

`Vec::new()` creates an empty vector without saying its element type. The first `push(c)` with a `char` fixes it as `Vec<char>`: inference again, from a later use.

**`matches!` on a tuple.** `matches!(value, pattern)` is a macro that evaluates to `true` if the value matches the pattern, `false` otherwise; it is shorthand for a two-arm `match`. Putting two values in a tuple lets one pattern test both at once, and `|` lists the alternatives:

```rust
fn pairs(open: char, close: char) -> bool {
    matches!((open, close), ('(', ')') | ('[', ']') | ('{', '}'))
}

fn pairs_longhand(open: char, close: char) -> bool {
    match (open, close) {
        ('(', ')') | ('[', ']') | ('{', '}') => true,
        _ => false,
    }
}

fn main() {
    println!("{} {}", pairs('[', ']'), pairs('(', ']'));                    // true false
    println!("{} {}", pairs_longhand('[', ']'), pairs_longhand('(', ']'));  // true false
}
```

▶ Run: `cargo run -p basics-04-control-flow --example p03_matches_on_a_tuple`

**`match` arms that only do something.** In `balanced`, the arms are `stack.push(c)` (type `()`), a block ending in an `if` with no `else` (type `()`), and `_ => {}` (an empty block, also `()`). All arms agree on `()`, so the `match` is used as a statement. `_ => {}` is the idiomatic "ignore everything else" arm; `match` requires it because a `char` has far more values than the six listed.

**Guards and exhaustiveness.** In `sign_match`, an arm like `x if x > 0 => 1` has a *guard*. The compiler does not reason about what guards cover, so even though `0`, `x > 0` and "the rest" obviously cover every `i32`, you still need a final `_` arm. The lesson's `match` section has a quiz on exactly this.

**Strings in, owned strings out.** `parse_scores` takes `lines: &[&str]`, a slice of string slices. Looping over it yields `&&str` (a reference to each `&str` in the slice). You can call `str` methods like `split_once` and `trim` on it directly, because method calls dereference automatically as many times as needed.

The function returns `Vec<(String, u32)>`, owned strings, rather than `&str` pieces of the input. Returning borrowed pieces is possible, but the signature would have to say which input they borrow from, and `&[&str]` contains two references, so the compiler will not guess:

```rust
fn names(lines: &[&str]) -> Vec<&str> {      // error[E0106]: missing lifetime specifier
    let mut out = Vec::new();
    for line in lines {
        out.push(line.trim());
    }
    out
}

fn main() {
    println!("{:?}", names(&[" ana ", "bo"]));
}
```

▶ Must fail with E0106: [snippets/p04_borrowed_output_needs_lifetime.rs](snippets/p04_borrowed_output_needs_lifetime.rs)

Lifetimes get their own lesson. For now, `to_string()` copies a `&str` into a new `String`, and the result no longer borrows anything:

```rust
fn names(lines: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for line in lines {                       // line: &&str
        out.push(line.trim().to_string());    // method calls see through the extra &
    }
    out
}

fn main() {
    println!("{:?}", names(&[" ana ", "bo"]));    // ["ana", "bo"]

    let pairs = [("ana", 90), ("cy", 75)];
    let owned: Vec<(String, u32)> = pairs.iter().map(|&(n, s)| (n.to_string(), s)).collect();
    println!("{owned:?}");                        // [("ana", 90), ("cy", 75)]
}
```

▶ Run: `cargo run -p basics-04-control-flow --example p05_owned_strings_out`

The second half is the `owned` helper from the tests. `pairs.iter()` yields `&(&str, i32)`, and the closure parameter `|&(n, s)|` is a pattern that strips the reference and splits the tuple in one go, just like `for &x in xs`.

**Index loops and empty ranges.** `two_sum` uses `for i in 0..nums.len()` and `for j in (i + 1)..nums.len()`. A range whose start is not below its end is simply empty, so an empty slice or the last `i` produce no iterations and no panic. `nums[i]` is safe because `i` comes from the range. The solution carries `#[allow(clippy::needless_range_loop)]`: Clippy normally prefers `iter().enumerate()`, but the exercise is about nested index loops.

## Words to know

- **condition**: the `bool` expression after `if` or `while`; Rust accepts nothing else.
- **arm**: one `pattern => expression` line of a `match`.
- **guard**: an extra `if` condition on a `match` arm; not considered for exhaustiveness.
- **exhaustive**: covering every possible value of the matched type.
- **refutable pattern**: a pattern that can fail to match, such as `Some(x)`; used with `if let`, `while let`, `let ... else` and `match`.
- **diverging expression**: one of type `!`, such as `return`, `break`, `continue` or `panic!`.
- **label**: a name like `'outer` on a loop or block, targeted by `break` and `continue`.
- **iterator**: a value that yields items one by one through `next()`; `for` loops consume iterators.
- **stack**: a last-in, first-out collection; in Rust usually a `Vec` with `push` and `pop`.

## Common misconceptions

- **"`if x` works for numbers or `Option`s."** Only `bool` is accepted. Write `x != 0`, `opt.is_some()` or `if let Some(v) = opt`.
- **"A guard-covered `match` is exhaustive."** The compiler ignores guards when checking coverage; add a `_` or unguarded final arm.
- **"`while` and `for` can return values with `break`."** Only `loop` and labelled blocks can. `while` and `for` always have type `()`, because they might end without ever reaching a `break`.
- **"`10..0` counts down."** It is empty. Use `(0..10).rev()`.
- **"`pop` on an empty `Vec` panics."** It returns `None`. Indexing out of range is what panics.
- **"`for x in v` just reads `v`."** For a `Vec`, it moves `v` into the loop. Write `for x in &v` to borrow it.
- **"`continue` in a labelled block skips to its end."** `continue` only targets loops; leaving a block needs `break 'label`.

## Where to go next

- [The Book, 3.5: Control Flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html)
- [The Book, 6.2: The match Control Flow Construct](https://doc.rust-lang.org/book/ch06-02-match.html)
- [The Reference: Loops and other breakable expressions](https://doc.rust-lang.org/reference/expressions/loop-expr.html)
- [std::vec::Vec](https://doc.rust-lang.org/std/vec/struct.Vec.html)
- [std::matches](https://doc.rust-lang.org/std/macro.matches.html)
