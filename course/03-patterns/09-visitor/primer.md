# Primer: Visitor and enum dispatch

*This primer gives you the background for the Visitor lesson: the problem the pattern solves, how to picture traversals, walk functions and folds, why Rust usually reaches for an enum instead, and the language details the exercises use without stopping to explain. The lesson follows.*

## The big picture

Programs that work on trees (compilers, linters, formatters, query planners, document renderers) have the same shape: a small, fairly stable set of **node types** and a growing list of **operations** over them. An arithmetic expression has numbers, variables, negation and binary operators; the operations are evaluate, print, measure depth, simplify, collect variable names, rename, type-check, and so on.

Classic object-oriented languages put behaviour inside classes, so every new operation means editing every node class. The Gang of Four **Visitor** pattern turns that around: each node class gets one `accept(visitor)` method, and each operation becomes a visitor class with one `visit_*` method per node type. Adding an operation is then a new class instead of an edit to all of them. The price is **double dispatch** (one virtual call to pick the node, a second to pick the visitor method) and a lot of boilerplate.

Rust has a simpler tool for the same job: an `enum` of node types and a `match` in each operation. Most of the lesson is about when that is enough (almost always) and when a visitor *trait* still earns its keep: big syntax trees where most passes care about two or three node kinds out of fifty, which is why `syn` and rustc ship `Visit`, `VisitMut` and `Fold` traits.

## Mental model

Start with the tree itself. Exercise 4's sample expression `(-3 * (1 + --2))` is seven nodes:

```text
              Bin(*)
             /      \
          Neg        Bin(+)
           |        /      \
         Num 3   Num 1      Neg
                             |
                           Num -2
```

An operation is a **traversal** plus some work at each node. When the work happens defines the order: **pre-order** works on a node before its children (printing a prefix, pruning a subtree), **post-order** after them (evaluating, simplifying bottom-up), and **in-order** between the left and right child (printing an infix operator). Exercise 4's printer is all three at once: `(` before the children, the operator between them, `)` after.

Next, picture a visitor trait as two layers:

```text
  visit_expr(&mut self, e)         the hook: override it to act at a node
     default body ---> walk_expr(self, e)
                           match e { ... call visit_* on each child ... }
                                        |
                                        +--> visit_var, visit_call, visit_expr(child), ...
```

`visit_*` methods decide *what to do*; `walk_*` functions know *how to reach the children*. Default `visit_*` methods just call the matching `walk_*`, so a visitor that does nothing still visits the whole tree. You override only the hooks you care about. Override one and call `walk_*` yourself to keep descending; override it and skip the walk to **prune** that subtree, which is exactly how exercise 2 ignores everything inside `debug(...)`.

Finally, a **fold** is a visitor that takes ownership of the tree and returns a new one. Folding bottom-up means each node's children are already rewritten by the time the node's own rule runs, so `x * (3 - 2)` first becomes `x * 1`, and then the `* 1` rule fires.

## Why Rust does it this way

The Visitor pattern exists in Java and C++ largely because, for most of their history, those languages had no sum types or pattern matching. Double dispatch was the only type-safe way to say "do something different for each kind of node" without a chain of `instanceof` checks. Java 21's sealed interfaces with pattern matching in `switch` now give Java much of what Rust's enums do.

This is the **expression problem**. With an enum and `match`, adding an operation is easy (write one function) and adding a node type is a compiler-guided edit of every `match` (exercise 1). With trait objects it is the reverse: adding a node type is a new `impl`, but adding an operation means touching every type. No design makes both free; you choose which axis you expect to grow.

Rust's ownership rules add a second theme. A visitor that only reads can borrow from the tree, and the `'ast` lifetime lets it keep those borrows after the call returns. A visitor that rewrites either takes `&mut` (in place) or takes the tree by value and rebuilds it (`Fold`). And recursion has a cost that garbage-collected languages hide less well than they think: each level uses stack, and dropping a deep `Box` chain recurses too.

## Before the exercises

**Deref coercion and moving out of a `Box`.** A recursive enum stores children as `Box<Expr>`, so matching on a `&Expr` gives you `&Box<Expr>` bindings. You can still pass them to functions that want a `&Expr`: at a function argument (and at a struct or variant constructor, such as `Work::Visit(l)` in exercise 4), the compiler inserts as many derefs as needed. The same rule turns `&String` into `&str`, which is how `v.visit_var(name)` compiles in exercise 2. In the other direction, when you own a `Box<Expr>`, `*b` moves the `Expr` out of it. `Box` is the only smart pointer that allows this, and `fold_bin(*l, op, *r)` in exercise 3 relies on it.

```rust
#[derive(Debug)]
enum Expr {
    Leaf,
    Neg(Box<Expr>),
}

fn depth(e: &Expr) -> usize {
    match e {
        Expr::Leaf => 1,
        // `inner` is a &Box<Expr>; passing it where a &Expr is expected derefs it for you
        Expr::Neg(inner) => 1 + depth(inner),
    }
}

fn strip_neg(e: Expr) -> Expr {
    match e {
        // `b` is a Box<Expr>; `*b` moves the Expr out and frees the box
        Expr::Neg(b) => *b,
        other => other,
    }
}

fn main() {
    let e = Expr::Neg(Box::new(Expr::Neg(Box::new(Expr::Leaf))));
    println!("{}", depth(&e)); // 3
    let Expr::Neg(inner) = &e else { unreachable!() };
    let explicit: &Expr = &**inner; // the same deref written out: &Box<Expr> to Box<Expr> to Expr
    println!("{}", depth(explicit)); // 2
    println!("{:?}", strip_neg(e)); // Neg(Leaf)
}
```

▶ Run: `cargo run -p patterns-09-visitor --example p01_deref_and_box_moves`

The tests use the explicit form `&**l` and the `let ... else { unreachable!() }` idiom to dig into a tree they built themselves.

**Errors with `?` and `ok_or_else`.** Exercise 1's `eval` returns `Result<f64, String>`. `HashMap::get` returns an `Option<&f64>`; `ok_or_else(|| ..)` turns `None` into an `Err`, building the message only when it is needed (`ok_or(..)` would build it every time). Postfix `?` binds tighter than unary `*`, so `*env.get(name).ok_or_else(..)?` means "unwrap or return the error, then copy the `f64` out of the reference". Wrapping the whole `match` in `Ok(..)` lets every arm produce a plain `f64` and use `?` on the recursive calls.

```rust
use std::collections::HashMap;

fn lookup(env: &HashMap<String, f64>, name: &str) -> Result<f64, String> {
    // `?` binds tighter than unary `*`, so this reads *(env.get(name).ok_or_else(..)?)
    let v = *env.get(name).ok_or_else(|| format!("unbound variable {name}"))?;
    Ok(v * 2.0)
}

fn main() {
    let env = HashMap::from([("x".to_string(), 4.0)]);
    println!("{:?}", lookup(&env, "x")); // Ok(8.0)
    println!("{:?}", lookup(&env, "y")); // Err("unbound variable y")
}
```

▶ Run: `cargo run -p patterns-09-visitor --example p04_question_mark_precedence`

**Or-patterns that bind.** `Expr::Bin(l, _, r) | Expr::Pow(l, r) => 1 + depth(l).max(depth(r))` handles two variants in one arm. It works because both alternatives bind the same names with the same types. Every alternative must bind every name, even one starting with an underscore:

```rust
enum Expr {
    Num(f64),
    Neg(Box<Expr>),
    Bin(Box<Expr>, char, Box<Expr>),
}

fn left_depth(e: &Expr) -> usize {
    match e {
        Expr::Num(_) => 1,
        Expr::Neg(inner) | Expr::Bin(inner, _, _rest) => 1 + left_depth(inner),
    }
}

fn main() {
    println!("{}", left_depth(&Expr::Num(1.0)));
}
```

▶ Must fail with E0408: [snippets/p02_or_pattern_same_bindings.rs](snippets/p02_or_pattern_same_bindings.rs)

Replace `_rest` with `_` and it compiles. Exercise 3 uses the same feature on tuples: `(Op::Mul, e, Expr::Num(1.0)) | (Op::Mul, Expr::Num(1.0), e) => e` covers `e * 1` and `1 * e` in one arm.

**Floats as text and as patterns.** `f64`'s `Display` (used by `to_string()` and `{}`) prints the shortest text that reads back as the same number, with no trailing `.0`: `2.0` prints as `2`. That is why `show` produces `(2 ^ (x + 1))`, and why `{:?}`, which keeps the `.0`, would not. Float literals are allowed in patterns (NaN is not), and they match with `==`, so the pattern `0.0` also matches `-0.0`:

```rust
for x in [2.0_f64, 0.5, -0.0, 1e21] {
    println!("{x}"); // 2, then 0.5, then -0, then 1000000000000000000000
}
// A float literal pattern compares with ==, and -0.0 == 0.0
for x in [0.0_f64, -0.0, 1.0] {
    let kind = match x {
        0.0 => "zero",
        1.0 => "one",
        _ => "other",
    };
    println!("{x} is {kind}"); // 0 is zero, then -0 is zero, then 1 is one
}
```

▶ Run: `cargo run -p patterns-09-visitor --example p03_float_patterns_display`

**Rule order in a fold.** Exercise 3's `match (op, l, r)` moves the three values into a tuple and tries arms top to bottom. Constant folding comes first, so `2 * 1` becomes `2` by arithmetic; the identity rules handle the cases with a variable on one side; the last arm rebuilds the node unchanged. `Simplify` is a unit struct, so the name is also its only value, and the tests can write `Simplify.fold_expr(e)`: the method borrows a temporary `Simplify` mutably for the call.

**Borrowing from the tree.** `trait Visit<'ast>` and `visit_var(&mut self, name: &'ast str)` say the name lives as long as the tree, not just for the call, so `FreeVars<'ast>` can store it. The test proves no copy was made with `std::ptr::eq(names[0].as_ptr(), x.as_ptr())`, comparing the address of the collected `&str` with the address of the `String` in the tree. Checking for duplicates with `names.contains(&name)` needs a `&&str`, because `contains` takes a reference to the element type. The `?Sized` bound on the walk functions is explained in the lesson's section "Why the walk functions say `?Sized`".

**An explicit stack.** Exercise 4 replaces recursion with a `Vec` used as a stack. Because `pop` returns the last item pushed, you push a node's pieces in *reverse* of the order you want them printed: `)`, right child, operator, left child, `(`. The work items are an enum, `Work::Text(&'static str)` for fixed text and `Work::Visit(&'a Expr)` for a node still to expand, and a nested pattern like `Work::Visit(Expr::Bin(l, op, r))` matches the item and the node it points to in one arm. `dismantle` uses the same loop on owned nodes: it moves each node's boxed children onto the stack before the node itself is dropped, so the compiler-generated drop never recurses. `Tree`'s `Drop` impl only gets `&mut self`, which is why it takes the root out with `mem::replace` first.

## Words to know

- **AST**: abstract syntax tree, the tree a parser builds from source text.
- **Visitor**: an object with one method per node type, called by a traversal.
- **Double dispatch**: choosing a method by the runtime types of two values, here the node and the visitor.
- **Walk function**: a free function that matches a node and calls the visitor on its children; the default traversal.
- **Pruning**: not descending into a subtree, by overriding a `visit_*` method and skipping its `walk_*`.
- **Fold**: a pass that consumes a tree and returns a rebuilt one.
- **Pre-order / in-order / post-order**: working on a node before, between or after its children.
- **Expression problem**: the trade-off between adding new variants and adding new operations.
- **Deref coercion**: the automatic `&Box<T>` to `&T` (and `&String` to `&str`) conversion at coercion sites such as function arguments.
- **Drop glue**: the destructor code the compiler generates, which drops every field, recursively.

## Common misconceptions

- **"Rust needs the Visitor pattern to add operations."** A function with a `match` is the Rust way to add an operation. Reach for a visitor trait when you have many node types and many passes that each care about only a few of them.
- **"Overriding `visit_x` still visits the children."** Only if your override calls `walk_x`. Forgetting the walk silently skips the subtree; the lesson's section 4 has a quiz on it.
- **"`Box` makes deep recursion safe."** `Box` gives a recursive enum a finite size. It does nothing for stack depth: a recursive function, and the generated `Drop`, still use one stack frame per level.
- **"`0.0` in a pattern only matches positive zero."** Float patterns compare with `==`, so `-0.0` matches too.
- **"`#[non_exhaustive]` forces a wildcard everywhere."** It only affects other crates. Inside the defining crate, matches stay exhaustive without a wildcard.
- **"Fold and visit are interchangeable."** A visitor borrows the tree (shared or mutable) and leaves it in place; a fold owns it and returns a new one, which suits rewrites that change a node's variant.

## Where to go next

- The Book, "Using Box to Point to Data on the Heap" (recursive types): https://doc.rust-lang.org/book/ch15-01-box.html
- The Book, "Patterns and Matching": https://doc.rust-lang.org/book/ch19-00-patterns.html
- The Reference on type coercions (deref coercion and coercion sites): https://doc.rust-lang.org/reference/type-coercions.html
- `syn`'s visitor traits, a real-world `Visit` / `VisitMut` / `Fold`: https://docs.rs/syn
