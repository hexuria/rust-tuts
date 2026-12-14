# Primer: Functions and expressions

*This primer gives you the two pictures that make Rust functions click (everything is an expression, and a closure is a struct with a call method), plus the generics and `impl Trait` syntax the exercises use but the lesson does not explain. The lesson follows.*

## The big picture

A function is a named piece of computation with a fixed signature: these inputs, this output. Rust keeps functions simple on purpose. There is no overloading by argument type, no default arguments and no variadic functions (macros like `println!` fill that gap). What you get instead is a very regular core:

- Almost everything is an **expression** that produces a value, including blocks, `if`, `match` and `loop`. A function body is just a block, and its value is the return value.
- Signatures are always fully typed, so the compiler (and the reader) can check each function on its own.
- **Closures** are functions that can capture variables from where they are written. They are as cheap as ordinary functions, because the compiler knows their exact type.

The lesson covers anatomy, statements versus expressions, early return, `()` and `!`, passing by value or reference, closures and the `Fn` traits, and function pointers. This primer adds the mental models and the type-level syntax (`<F, G>`, `where`, `impl Fn`) that the harder exercises are written in.

## Mental model

**Model 1: every block is a value-producing box.** Statements inside the box run for their effects. The last line, if it has no semicolon, is what comes out.

```text
{                         <- a block
    let ab = ...;         <- statement: runs, produces nothing
    if ab > c { ab }      <- the tail expression: its value
    else { c }               is the value of the whole block
}                         <- for a function body: the return value
```

A semicolon turns an expression into a statement and throws its value away, leaving `()`. That one character is behind most "expected `i32`, found `()`" errors, which the lesson's section on tail expressions covers.

**Model 2: a closure is a struct plus a call method.** When you write a closure, the compiler invents a struct whose fields are the captured variables, and implements one or more of the `Fn` traits for it. Here is the counter from exercise 3 written both ways:

```rust
struct Counter {
    n: u32,                       // the captured variable, owned (as with `move`)
}

impl Counter {
    fn call(&mut self) -> u32 {   // &mut self: this is why such a closure is FnMut
        self.n += 1;
        self.n
    }
}

fn main() {
    let mut by_hand = Counter { n: 0 };
    let mut n: u32 = 0;
    let mut closure = move || {
        n += 1;
        n
    };
    println!("{} {}", by_hand.call(), by_hand.call());   // 1 2
    println!("{} {}", closure(), closure());             // 1 2
    println!("{}", size_of_val(&closure));               // 4: just the captured u32
}
```

▶ Run: `cargo run -p basics-03-functions --example p01_closure_by_hand`

Everything in the lesson's closure section follows from this picture:

- What the body does with a field decides the method's receiver: reading needs `&self` (`Fn`), mutating needs `&mut self` (`FnMut`), moving a field out needs `self` (`FnOnce`).
- `move` decides whether the fields are copies/owned values or references. It does not decide which trait the closure implements.
- Each closure expression creates its own struct type, even when two closures look identical. That matters below.
- Note that the outer `n` must be `let mut` even though only the closure's copy changes; without it rustc reports E0594 (cannot assign to `n`).

## Why Rust does it this way

**Expression-oriented design** comes from the ML family of languages (OCaml, Haskell). It removes whole categories of boilerplate: there is no ternary operator because `if` already returns a value, and no need for a mutable variable assigned in each branch.

**Explicit signatures** keep type inference local. Inside a function, Rust infers almost everything; across function boundaries, it infers nothing. That makes error messages point at the right function, lets you change a function body without breaking callers, and makes a signature a reliable contract.

**Zero-cost closures** are possible because each closure has its own type. In Java or JavaScript, a closure is typically an object on the heap reached through a pointer, and every call is indirect. In Rust, a function that takes `F: Fn(i32) -> i32` is compiled separately for each closure type it is used with (this is *monomorphization*), so the call can be inlined like any other. You pay for indirection only when you ask for it, with `fn` pointers or `dyn Fn`.

## Before the exercises

Exercises 1 and 2 use material from the lesson. Exercises 3 and 4 use type-level syntax the lesson only touches in passing.

**Generic type parameters and `where`.** `compose<F, G>(f: F, g: G)` declares two type parameters, `F` and `G`, that the caller fills in. The `where` clause states *trait bounds*: `F: Fn(i32) -> i32` means "whatever type `F` is, it must be callable with an `i32` and return an `i32`". Writing the bounds inline (`<F: Fn(i32) -> i32, G: ...>`) means the same thing; `where` just reads better when bounds get long. Because of monomorphization, `compose(sq, sq)` and `compose(|x| x + 1, sq)` produce two separate compiled copies of `compose`.

```text
compose(sq, sq)                 ->  compose::<fn item sq, fn item sq>
compose(|x| x * 2, move |x| ..) ->  compose::<closure#1, closure#2>
compose(p, |x| -x)              ->  compose::<fn(i32) -> i32, closure#3>
```

**`impl Trait` in return position.** `fn make_counter() -> impl FnMut() -> u32` says "I return one specific type that implements `FnMut() -> u32`, but I am not telling you its name". The caller can only use what the trait promises: call it. You need this because a closure's type has no name you could write. The word "one" matters: every path through the function must return the same concrete type, and two different closures are two different types.

```rust
fn pick(double: bool, k: i32) -> impl Fn(i32) -> i32 {
    if double {
        move |x| x * k
    } else {
        move |x| x + k            // error[E0308]: `if` and `else` have incompatible types
    }
}

fn main() {
    println!("{}", pick(true, 2)(5));
}
```

▶ Must fail with E0308: [snippets/p02_two_closures_one_return_type.rs](snippets/p02_two_closures_one_return_type.rs)

rustc's note says it plainly: "no two closures, even if identical, have the same type". (If neither closure captured anything, both would coerce to the same `fn(i32) -> i32` pointer type and it would compile.) Two fixes: return one closure that makes the choice inside, or put each closure behind a pointer whose type erases the difference.

```rust
// One closure, with the choice inside it: a single concrete type.
fn pick(double: bool, k: i32) -> impl Fn(i32) -> i32 {
    move |x| if double { x * k } else { x + k }
}

// Or erase the types behind a pointer (Box is covered in a later lesson).
fn pick_boxed(double: bool, k: i32) -> Box<dyn Fn(i32) -> i32> {
    if double {
        Box::new(move |x| x * k)
    } else {
        Box::new(move |x| x + k)
    }
}

fn main() {
    println!("{} {}", pick(true, 2)(5), pick(false, 2)(5));               // 10 7
    println!("{} {}", pick_boxed(true, 2)(5), pick_boxed(false, 2)(5));   // 10 7
}
```

▶ Run: `cargo run -p basics-03-functions --example p03_one_return_type`

`compose` returns `impl Fn(i32) -> i32` too. Its closure, `move |x| g(f(x))`, owns `f` and `g` as fields, and only calls them through `&`, so it is `Fn`. That is why the bounds on `F` and `G` are `Fn` and not `FnMut`.

**Why the stubs look odd.** In `src/exercises.rs`, `make_counter` is stubbed as `|| todo!(...)`, not a bare `todo!()`. A bare `todo!()` has the never type `!`, and `!` does not implement `FnMut`, so it cannot stand in for an `impl FnMut` return:

```rust
fn make_counter() -> impl FnMut() -> u32 {
    todo!()                       // error[E0277]: expected a `FnMut()` closure, found `!`
}

fn main() {
    let _ = make_counter;
}
```

▶ Must fail with E0277: [snippets/p04_todo_is_not_a_closure.rs](snippets/p04_todo_is_not_a_closure.rs)

Wrapping it in a closure gives the function a real closure type to return; the closure panics only when called. The other stubs start with `let _ = (a, b, c);`, which builds a tuple from the parameters and discards it, just to silence "unused variable" warnings.

**`split_once`, `trim` and `parse`.** `parse_pair` splits on the *first* comma. `split_once` returns `Option<(&str, &str)>`, so `"1,2,3"` splits into `"1"` and `"2,3"`, and the second half then fails to parse, which is how the tests reject three numbers. The pieces keep their spaces until you `trim` them.

```rust
println!("{:?}", "3, 4".split_once(','));    // Some(("3", " 4"))
println!("{:?}", "1,2,3".split_once(','));   // Some(("1", "2,3"))
println!("{:?}", "3;4".split_once(','));     // None
println!("{:?}", " 4".trim().parse::<i32>()); // Ok(4)
```

▶ Run: `cargo run -p basics-03-functions --example p05_split_once`

`parse` returns a `Result`, and the function returns an `Option`. Inside a function that returns `Option`, the `?` operator works only on `Option` values, so the bonus version converts with `.ok()` first: `l.trim().parse().ok()?`. The target type of `parse` (`i32`) is inferred from the return type `Option<(i32, i32)>`.

**Attributes in the solutions.** `#[allow(clippy::question_mark)]` silences one Clippy lint for one function: Clippy would suggest `?` instead of `let ... else { return None; }`, but the exercise asks for `let ... else` on purpose.

**Reading the tests.** `compose(sq, sq)(3)` calls `compose`, then immediately calls the closure it returned. `let mut next = make_counter();` needs `mut` because calling an `FnMut` borrows it mutably. `let p: fn(i32) -> i32 = sq;` turns a function item into a function pointer, and function pointers implement all three `Fn` traits, so `compose(p, ...)` works too.

## Words to know

- **expression**: code that produces a value, such as `a + b`, a block or an `if`.
- **statement**: code run for its effect; `let` and an expression followed by `;` are statements.
- **tail expression**: the final expression of a block without a semicolon; it becomes the block's value.
- **diverging**: never returning normally (`return`, `panic!`, an endless `loop`); such expressions have type `!`.
- **capture**: a closure's use of a variable from its surrounding scope, by reference or by value.
- **type parameter**: a placeholder type in a generic item, such as `F` in `compose<F, G>`.
- **trait bound**: a requirement on a type parameter, such as `F: Fn(i32) -> i32`.
- **monomorphization**: compiling a separate copy of generic code for each concrete type it is used with.
- **`impl Trait` (return position)**: a return type that is one hidden concrete type implementing the trait.
- **function item / function pointer**: the zero-sized, unique type of a named function, versus the `fn(..)` type that holds a code address.

## Common misconceptions

- **"`move` makes a closure `FnOnce`."** `move` changes how variables are captured, not what the body does with them. A `move` closure that only reads its captures is still `Fn`.
- **"Two closures with the same signature have the same type."** Each closure expression has its own type. Only non-capturing closures can coerce to a shared `fn` pointer type.
- **"`impl Fn` in return position means 'any closure'."** It means one specific closure type chosen by the function. To return different ones, use a single closure or `Box<dyn Fn>`.
- **"Generic functions are slower because they are dynamic."** Generics are monomorphized, so calls are static and inlinable. Dynamic dispatch happens only with `dyn`.
- **"`return` is the normal way to return a value."** Idiomatic Rust uses the tail expression and saves `return` for early exits.
- **"A missing semicolon is a style issue."** It changes the meaning: with the semicolon, the value is discarded and the block's type becomes `()`.

## Where to go next

- [The Book, 3.3: Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)
- [The Book, 13.1: Closures](https://doc.rust-lang.org/book/ch13-01-closures.html)
- [The Book, 10.1: Generic Data Types](https://doc.rust-lang.org/book/ch10-01-syntax.html)
- [The Reference: Closure types](https://doc.rust-lang.org/reference/types/closure.html)
- [std::ops::Fn](https://doc.rust-lang.org/std/ops/trait.Fn.html)
