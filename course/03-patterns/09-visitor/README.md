*Rust Design Patterns · Deep dive 9 of 10*

# Visitor and enum dispatch

The Visitor pattern exists so that you can add new operations over a fixed family of node types without touching the nodes. In Rust the first answer is almost always an enum and a `match`, and the Visitor trait comes back only for specific jobs: reusable traversal over big trees (syn, rustc), rebuilding trees (Fold), in-place rewrites (VisitMut) and decoupling a data format from a target type (serde). This page builds all of them on one small expression AST, then covers the expression problem, `#[non_exhaustive]` and what happens when a tree is a million levels deep. Every snippet was compiled with rustc 1.97 on the 2024 edition; paste any of them into the [Rust Playground](https://play.rust-lang.org/?edition=2024).

## How to use this lesson

This lesson is a Cargo package, `patterns-09-visitor`, in this directory.

- Every runnable code block is a program in [`examples/`](examples/). Each block is followed by a line like `▶ Run: cargo run -p patterns-09-visitor --example s02_enum_and_match`.
- Every block that is meant to fail to compile is in [`snippets/`](snippets/), with the error it must produce in its header. Each such block is followed by a `▶ Must fail with ...` link.
- The exercises of section 9 are real code: write your answers in [`src/exercises.rs`](src/exercises.rs) and run `cargo test -p patterns-09-visitor`. Reference solutions are in [`src/solutions.rs`](src/solutions.rs) (`cargo test -p patterns-09-visitor --features solutions`).
- `cargo xtask check course/03-patterns/09-visitor` builds everything, runs every example and checks its output, checks that every snippet fails with the expected error, and runs the tests against the solutions.

**Sections:** [1 · The problem](#s1) · [2 · Enum + match](#s2) · [3 · Expression problem](#s3) · [4 · Visitor trait](#s4) · [5 · Output and Fold](#s5) · [6 · VisitMut](#s6) · [7 · serde's Visitor](#s7) · [8 · Choosing](#s8) · [9 · Exercises](#s9) · [10 · Cheat sheet](#s10)

<a id="s1"></a>

## The problem: many operations over a tree of node types

An expression language has a handful of node kinds: numbers, variables, negation, binary operators, maybe function calls. It also has a growing list of things to do with a tree of those nodes: evaluate it, pretty-print it, type-check it, constant-fold it, collect free variables, rename variables, count nodes, compile it. The node kinds change rarely. The operations change all the time.

In a classic OO language each node kind is a class. Putting every operation as a method on every class scatters one operation (say, pretty-printing) over many files, and every new operation means editing every class. The Gang of Four Visitor fixes this by moving each operation into its own object:

- Each node class gets one method, `accept(visitor)`, which calls back `visitor.visitThisKind(this)`.
- Each operation is a class implementing `Visitor`, with one `visitX` method per node kind.
- Calling `node.accept(v)` dispatches twice: once on the dynamic type of the node (which `accept` runs), once on the dynamic type of the visitor (which `visitX` runs). That is **double dispatch**, which single-dispatch languages like Java and C++ don't give you natively.

Here is that shape transliterated to Rust with two trait objects, only so you can recognise it. Nothing about it is idiomatic yet.

```rust
// The GoF shape: nodes are trait objects, visitors are trait objects.
trait Node {
    fn accept(&self, v: &mut dyn Visitor);
}
trait Visitor {
    fn visit_num(&mut self, n: &Num);
    fn visit_add(&mut self, a: &Add);
}

struct Num(f64);
struct Add(Box<dyn Node>, Box<dyn Node>);

impl Node for Num {
    fn accept(&self, v: &mut dyn Visitor) { v.visit_num(self) } // dispatch #2
}
impl Node for Add {
    fn accept(&self, v: &mut dyn Visitor) { v.visit_add(self) }
}

// Operation 1: evaluation, using an explicit value stack.
struct Eval { stack: Vec<f64> }
impl Visitor for Eval {
    fn visit_num(&mut self, n: &Num) { self.stack.push(n.0) }
    fn visit_add(&mut self, a: &Add) {
        a.0.accept(self); // dispatch #1 on the child's type
        a.1.accept(self);
        let r = self.stack.pop().unwrap();
        let l = self.stack.pop().unwrap();
        self.stack.push(l + r);
    }
}

// Operation 2: printing. No node type had to change to add it.
struct Show { out: String }
impl Visitor for Show {
    fn visit_num(&mut self, n: &Num) { self.out += &n.0.to_string() }
    fn visit_add(&mut self, a: &Add) {
        self.out.push('(');
        a.0.accept(self);
        self.out += " + ";
        a.1.accept(self);
        self.out.push(')');
    }
}

fn main() {
    let tree: Box<dyn Node> = Box::new(Add(
        Box::new(Num(1.0)),
        Box::new(Add(Box::new(Num(2.0)), Box::new(Num(3.5)))),
    ));
    let mut ev = Eval { stack: vec![] };
    tree.accept(&mut ev);
    let mut sh = Show { out: String::new() };
    tree.accept(&mut sh);
    println!("{} = {}", sh.out, ev.stack[0]); // (1 + (2 + 3.5)) = 6.5
}
```

▶ Run: `cargo run -p patterns-09-visitor --example s01_gof_double_dispatch`

Notice what the pattern really encodes: `Visitor` has one method per node kind, so the set of node kinds is **closed**. Adding a `Mul` node means adding `visit_mul` to the trait and to every visitor. The set of operations is **open**: a new operation is a new type, and no node changes. Rust has a built-in construct with exactly that profile: the enum.

**Quiz:** Same node types as above. This visitor prints as it goes. What is the output?

```rust
trait Node { fn accept(&self, v: &mut dyn Visitor); }
trait Visitor {
    fn visit_num(&mut self, n: &Num);
    fn visit_add(&mut self, a: &Add);
}
struct Num(f64);
struct Add(Box<dyn Node>, Box<dyn Node>);
impl Node for Num { fn accept(&self, v: &mut dyn Visitor) { v.visit_num(self) } }
impl Node for Add { fn accept(&self, v: &mut dyn Visitor) { v.visit_add(self) } }

struct Trace;
impl Visitor for Trace {
    fn visit_num(&mut self, n: &Num) { print!("{} ", n.0) }
    fn visit_add(&mut self, a: &Add) {
        a.0.accept(self);
        a.1.accept(self);
        print!("add ");
    }
}

fn main() {
    let t = Add(Box::new(Add(Box::new(Num(1.0)), Box::new(Num(2.0)))), Box::new(Num(3.0)));
    t.accept(&mut Trace);
    println!();
}
```

▶ Run: `cargo run -p patterns-09-visitor --example quiz_s01_post_order_trace`

- **A.** `add add 1 2 3`
- **B.** `1 2 add 3 add`
- **C.** `1 2 3 add add`
- **D.** Compile error: `&mut Trace` is not a `&mut dyn Visitor`

<details>
<summary>Answer</summary>

**B.** `1 2 add 3 add`

Right. `visit_add` visits both children before printing, so this is a post-order walk: reverse Polish notation. The traversal order lives inside the visitor, which is one of the things you choose when you design one. (And `&mut Trace` coerces to `&mut dyn Visitor` fine, as does `self` inside the methods.)

</details>

**Quiz:** In the GoF design above you need a new node type `Mul`. What has to change?

- **A.** Only a new `struct Mul` and its `impl Node`
- **B.** The `Visitor` trait gains `visit_mul`, and every existing visitor must implement it
- **C.** Nothing: `accept` takes `&mut dyn Visitor`, so new nodes are picked up dynamically

<details>
<summary>Answer</summary>

**B.** The `Visitor` trait gains `visit_mul`, and every existing visitor must implement it

Right. Visitor trades away open node types to get open operations. You could give `visit_mul` a default body, but then every old visitor silently ignores multiplication, which is rarely what an evaluator wants.

</details>

<a id="s2"></a>

## In Rust: usually just an enum and a match

An enum is a closed set of node kinds, and a function that matches on it is one operation. That is the Visitor's trade-off with no machinery: no `accept`, no double dispatch, no trait objects. Each operation is a plain recursive function that lives wherever you like, possibly in another module or crate.

```rust
#![allow(dead_code)]
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op { Add, Sub, Mul, Div }

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Num(f64),
    Var(String),
    Neg(Box<Expr>),
    Bin(Box<Expr>, Op, Box<Expr>),
}

impl Op {
    fn apply(self, l: f64, r: f64) -> f64 {
        match self { Op::Add => l + r, Op::Sub => l - r, Op::Mul => l * r, Op::Div => l / r }
    }
    fn symbol(self) -> &'static str {
        match self { Op::Add => "+", Op::Sub => "-", Op::Mul => "*", Op::Div => "/" }
    }
}

// Small constructors keep test trees readable.
fn num(n: f64) -> Expr { Expr::Num(n) }
fn var(s: &str) -> Expr { Expr::Var(s.to_string()) }
fn neg(e: Expr) -> Expr { Expr::Neg(Box::new(e)) }
fn bin(l: Expr, op: Op, r: Expr) -> Expr { Expr::Bin(Box::new(l), op, Box::new(r)) }

// Operation 1
fn eval(e: &Expr, env: &HashMap<String, f64>) -> Result<f64, String> {
    Ok(match e {
        Expr::Num(n) => *n,
        Expr::Var(name) => *env.get(name).ok_or_else(|| format!("unbound variable {name}"))?,
        Expr::Neg(inner) => -eval(inner, env)?,
        Expr::Bin(l, op, r) => op.apply(eval(l, env)?, eval(r, env)?),
    })
}

// Operation 2
fn show(e: &Expr) -> String {
    match e {
        Expr::Num(n) => n.to_string(),
        Expr::Var(name) => name.clone(),
        Expr::Neg(inner) => format!("-{}", show(inner)),
        Expr::Bin(l, op, r) => format!("({} {} {})", show(l), op.symbol(), show(r)),
    }
}

// Operation 3: written later, somewhere else, without touching Expr.
fn count_nodes(e: &Expr) -> usize {
    match e {
        Expr::Num(_) | Expr::Var(_) => 1,
        Expr::Neg(inner) => 1 + count_nodes(inner),
        Expr::Bin(l, _, r) => 1 + count_nodes(l) + count_nodes(r),
    }
}

fn main() {
    let e = bin(var("x"), Op::Mul, bin(num(2.0), Op::Add, num(0.5)));
    let env = HashMap::from([("x".to_string(), 4.0)]);
    println!("{}", show(&e));                       // (x * (2 + 0.5))
    println!("{:?}", eval(&e, &env));               // Ok(10.0)
    println!("{:?}", eval(&var("y"), &env));        // Err("unbound variable y")
    println!("{}", count_nodes(&e));                // 5
    println!("{}", e == bin(var("x"), Op::Mul, bin(num(2.0), Op::Add, num(0.5)))); // true
}
```

▶ Run: `cargo run -p patterns-09-visitor --example s02_enum_and_match`

Three things come for free that the OO Visitor has to work for:

- **Exhaustiveness.** Every `match` must cover every variant. Add a variant and the compiler lists every operation you forgot (section 3 shows the error). The GoF version gets the same check only if `visitX` methods have no defaults.
- **Each operation chooses its own signature.** `eval` takes an environment and returns `Result`, `show` returns `String`, `count_nodes` returns `usize`. A single `Visitor` interface has to pick one shape (usually `()` plus mutable state) or become generic.
- **Pattern depth.** A match can look several levels down at once, for example `Expr::Neg(inner) if matches!(**inner, Expr::Neg(_))` for double negation. A visitor sees one node at a time.

### Recursive enums need indirection

An enum is stored inline, so its size is the size of its largest variant plus the tag. A variant that contains the enum itself directly would make that size infinite:

```rust
enum Expr {
    Num(f64),
    Neg(Expr),
    Add(Expr, Expr),
}

fn main() {}
```

```text
error[E0072]: recursive type `Expr` has infinite size
 --> src/main.rs:1:1
  |
1 | enum Expr {
  | ^^^^^^^^^
2 |     Num(f64),
3 |     Neg(Expr),
  |         ---- recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
3 |     Neg(Box<Expr>),
  |         ++++    +
```

▶ Must fail with E0072: [snippets/s02_recursive_enum_infinite_size.rs](snippets/s02_recursive_enum_infinite_size.rs)

`Box<Expr>` is one pointer wide, which breaks the cycle. Other indirections work too: `Vec<Expr>` for n-ary nodes (a function call's arguments), `Rc<Expr>` for shared subtrees, `&'a Expr` for trees allocated in an arena. With the four-variant `Expr` above, `size_of::<Expr>()` is 32 on a 64-bit target with rustc 1.97 (the `String` in `Var` is the largest payload at 24 bytes, plus the tag). That layout is not guaranteed, but one fact is: `Option<Box<T>>` is the same size as `Box<T>`, because a box is never null.

> If one variant is much larger than the rest, every node pays for it. Box the big payload (clippy's `large_enum_variant` lint points these out), or move to an arena: a `Vec<Node>` with `u32` indices as child links gives compact nodes, cheap cloning and no recursive `Drop`, at the cost of passing the arena around.

**Quiz:** Using the section's `Expr` and `show` (with `eval` condensed), what does this print?

```rust
#![allow(dead_code)]
#[derive(Clone, Copy)]
enum Op { Add, Sub, Mul, Div }
enum Expr { Num(f64), Var(String), Neg(Box<Expr>), Bin(Box<Expr>, Op, Box<Expr>) }

// show as in the section; eval condensed to a single variable x
fn sym(op: Op) -> &'static str { match op { Op::Add => "+", Op::Sub => "-", Op::Mul => "*", Op::Div => "/" } }
fn show(e: &Expr) -> String {
    match e {
        Expr::Num(n) => n.to_string(),
        Expr::Var(name) => name.clone(),
        Expr::Neg(inner) => format!("-{}", show(inner)),
        Expr::Bin(l, op, r) => format!("({} {} {})", show(l), sym(*op), show(r)),
    }
}
fn eval(e: &Expr, x: f64) -> f64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Var(_) => x,
        Expr::Neg(inner) => -eval(inner, x),
        Expr::Bin(l, op, r) => {
            let (a, b) = (eval(l, x), eval(r, x));
            match op { Op::Add => a + b, Op::Sub => a - b, Op::Mul => a * b, Op::Div => a / b }
        }
    }
}

fn main() {
    let b = Box::new;
    // 1 - -(x * 2.5)
    let e = Expr::Bin(b(Expr::Num(1.0)), Op::Sub,
        b(Expr::Neg(b(Expr::Bin(b(Expr::Var("x".into())), Op::Mul, b(Expr::Num(2.5)))))));
    println!("{} = {}", show(&e), eval(&e, 2.0));
}
```

▶ Run: `cargo run -p patterns-09-visitor --example quiz_s02_display_f64`

- **A.** `(1 - -(x * 2.5)) = 6`
- **B.** `(1.0 - -(x * 2.5)) = 6.0`
- **C.** `(1 - -(x * 2.5)) = -4`

<details>
<summary>Answer</summary>

**A.** `(1 - -(x * 2.5)) = 6`

Right. `Display` for `f64` prints `1` and `6` without a fractional part (only `Debug` prints `1.0`), and 1 minus negative 5 is 6. Note that `show` doesn't parenthesise `Neg`, so a `Neg` of a negative literal would print as `--1`; a real printer tracks precedence.

</details>

**Quiz:** What does this print on a 64-bit target?

```rust
#![allow(dead_code)]
enum Expr { Num(f64), Neg(Box<Expr>), Add(Box<Expr>, Box<Expr>) }

fn main() {
    use std::mem::size_of;
    println!("{}", size_of::<Option<Box<Expr>>>() == size_of::<Box<Expr>>());
}
```

▶ Run: `cargo run -p patterns-09-visitor --example quiz_s02_option_box_niche`

- **A.** `true`
- **B.** `false`: the `Option` needs a tag
- **C.** Compile error: `Expr` is recursive

<details>
<summary>Answer</summary>

**A.** `true`

Right. A `Box` is never null, so `None` is stored as the null pointer: the niche optimisation, guaranteed for `Box`, references and `NonNull`. Optional children (an `else` branch, a default argument) cost nothing extra.

</details>

<a id="s3"></a>

## The expression problem

Philip Wadler named the tension: you have a set of data variants and a set of operations, and you want to add to both without editing existing code and without losing static checking. Most designs make one direction cheap and the other expensive.

| Design | Add an operation | Add a variant |
|---|---|---|
| enum + match | Easy: write a new function anywhere | Hard: edit the enum and every match (the compiler finds them) |
| trait objects (`dyn Node`) | Hard: edit the trait and every impl | Easy: a new struct plus an impl, even in another crate |
| GoF Visitor | Easy: a new visitor type | Hard: a new `visit_x` on the trait and every visitor |

Adding a variant to the enum is a compile error everywhere it is matched, which is the expensive direction working as intended:

```rust
enum Expr {
    Num(f64),
    Neg(Box<Expr>),
    Pow(Box<Expr>, Box<Expr>), // new variant
}

fn eval(e: &Expr) -> f64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Neg(inner) => -eval(inner),
    }
}

fn main() {
    println!("{}", eval(&Expr::Num(1.0)));
}
```

```text
error[E0004]: non-exhaustive patterns: `&Expr::Pow(_, _)` not covered
  --> src/main.rs:8:11
   |
 8 |     match e {
   |           ^ pattern `&Expr::Pow(_, _)` not covered
   |
note: `Expr` defined here
  --> src/main.rs:1:6
   |
 1 | enum Expr {
   |      ^^^^
...
 4 |     Pow(Box<Expr>, Box<Expr>), // new variant
   |     --- not covered
   = note: the matched value is of type `&Expr`
```

▶ Must fail with E0004: [snippets/s03_new_variant_breaks_match.rs](snippets/s03_new_variant_breaks_match.rs)

The trait-object design flips it. Each node type carries its own operations, and a new node type is purely additive:

```rust
trait Node {
    fn eval(&self) -> f64;
    fn show(&self) -> String;
}

struct Num(f64);
struct Add(Box<dyn Node>, Box<dyn Node>);

impl Node for Num {
    fn eval(&self) -> f64 { self.0 }
    fn show(&self) -> String { self.0.to_string() }
}
impl Node for Add {
    fn eval(&self) -> f64 { self.0.eval() + self.1.eval() }
    fn show(&self) -> String { format!("({} + {})", self.0.show(), self.1.show()) }
}

// Added later, possibly in a downstream crate. Nothing above changed.
struct Sqrt(Box<dyn Node>);
impl Node for Sqrt {
    fn eval(&self) -> f64 { self.0.eval().sqrt() }
    fn show(&self) -> String { format!("sqrt({})", self.0.show()) }
}

fn main() {
    let e: Box<dyn Node> = Box::new(Add(Box::new(Num(7.0)), Box::new(Sqrt(Box::new(Num(9.0))))));
    println!("{} = {}", e.show(), e.eval()); // (7 + sqrt(9)) = 10
}
```

▶ Run: `cargo run -p patterns-09-visitor --example s03_trait_object_nodes`

But adding a `depth` operation now means editing the trait and every impl, including the ones in downstream crates you don't control. A default method doesn't help much: the default can't see the fields of a struct it doesn't know. Trait objects also can't easily do multi-node patterns (is my left child a `Num`?) without downcasting through `Any`.

### Where the Visitor sits

The GoF Visitor exists to give class-based languages the enum's profile: closed variants, open operations. Rust already has that profile natively, so an enum plus `match` is the Visitor pattern with the boilerplate removed. When Rust code does define a `Visitor` trait over an enum-based AST, it is for a different reason: **traversal reuse**. On a tree with dozens of node types, an analysis that cares about two of them shouldn't have to spell out the recursion through the other forty. Section 4 is about that.

> There are designs that make both directions cheap (tagless final with generic traits, data types à la carte, open sum types via traits plus a `dyn Any` fallback). They exist in Rust but cost a lot of generics or runtime checks. In practice pick the direction you expect to grow, and accept the edits in the other.

**Quiz:** You are designing a query planner library. Downstream crates must be able to add their own plan node types (custom scans, custom joins), and the core only needs a fixed set of operations on every node (`cost`, `children`, `explain`). Which representation fits?

- **A.** A public enum of node kinds, with operations as functions that match on it
- **B.** A `trait PlanNode` with those methods, and nodes held as `Box<dyn PlanNode>` or `Arc<dyn PlanNode>`
- **C.** A GoF Visitor trait with one `visit_*` per node kind

<details>
<summary>Answer</summary>

**B.** A `trait PlanNode` with those methods, and nodes held as `Box<dyn PlanNode>` or `Arc<dyn PlanNode>`

Right. The growing axis is the set of node types, and it grows outside your crate, so it must be open: that is the trait-object side of the table. The fixed operations become trait methods. (DataFusion's physical plan nodes, for example, are `Arc<dyn ExecutionPlan>` for exactly this reason.)

</details>

<a id="s4"></a>

## A Visitor trait for Rust: default methods and walk functions

When the AST is big, writing every analysis as a full recursive `match` is repetitive: a "count calls to `f`" pass needs arms for every node kind just to keep recursing. The idiomatic Rust answer, used by `syn` and by rustc itself, is a trait with one method per node type where **every method has a default body that just recurses**, and the recursion lives in free functions:

- `visit_binary(&mut self, b)` defaults to `walk_binary(self, b)`.
- `walk_binary` is a free function that calls `visit_expr` on each child, so the visitor regains control at every child.
- A visitor overrides only what it cares about. Inside an override it calls the walk function to keep going, or skips it to prune that subtree.

```rust
#![allow(dead_code)]
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op { Add, Sub, Mul, Div }

struct Binary { lhs: Box<Expr>, op: Op, rhs: Box<Expr> }
struct Call { func: String, args: Vec<Expr> }

enum Expr {
    Num(f64),
    Var(String),
    Neg(Box<Expr>),
    Binary(Binary),
    Call(Call),
}

trait Visitor {
    fn visit_expr(&mut self, e: &Expr) { walk_expr(self, e) }
    fn visit_num(&mut self, _n: f64) {}
    fn visit_var(&mut self, _name: &str) {}
    fn visit_binary(&mut self, b: &Binary) { walk_binary(self, b) }
    fn visit_call(&mut self, c: &Call) { walk_call(self, c) }
}

// The walk functions hold the only copy of "how to reach the children".
fn walk_expr<V: Visitor + ?Sized>(v: &mut V, e: &Expr) {
    match e {
        Expr::Num(n) => v.visit_num(*n),
        Expr::Var(name) => v.visit_var(name),
        Expr::Neg(inner) => v.visit_expr(inner),
        Expr::Binary(b) => v.visit_binary(b),
        Expr::Call(c) => v.visit_call(c),
    }
}
fn walk_binary<V: Visitor + ?Sized>(v: &mut V, b: &Binary) {
    v.visit_expr(&b.lhs);
    v.visit_expr(&b.rhs);
}
fn walk_call<V: Visitor + ?Sized>(v: &mut V, c: &Call) {
    for arg in &c.args {
        v.visit_expr(arg);
    }
}

// Analysis 1: count calls per function. Overrides one method.
#[derive(Default)]
struct CallCounter { calls: BTreeMap<String, usize> }
impl Visitor for CallCounter {
    fn visit_call(&mut self, c: &Call) {
        *self.calls.entry(c.func.clone()).or_default() += 1;
        walk_call(self, c); // keep descending into the arguments
    }
}

// Analysis 2: maximum nesting depth. Overrides the generic hook.
#[derive(Default)]
struct Depth { cur: usize, max: usize }
impl Visitor for Depth {
    fn visit_expr(&mut self, e: &Expr) {
        self.cur += 1;
        self.max = self.max.max(self.cur);
        walk_expr(self, e); // pre-work, recurse, post-work
        self.cur -= 1;
    }
}

// Analysis 3: largest literal. A leaf hook; recursion is all default.
struct MaxLit(f64);
impl Visitor for MaxLit {
    fn visit_num(&mut self, n: f64) { self.0 = self.0.max(n) }
}

fn call(f: &str, args: Vec<Expr>) -> Expr { Expr::Call(Call { func: f.into(), args }) }
fn bin(l: Expr, op: Op, r: Expr) -> Expr {
    Expr::Binary(Binary { lhs: Box::new(l), op, rhs: Box::new(r) })
}

fn main() {
    // f(g(x), -f(2)) * 10
    let e = bin(
        call("f", vec![call("g", vec![Expr::Var("x".into())]),
                       Expr::Neg(Box::new(call("f", vec![Expr::Num(2.0)])))]),
        Op::Mul,
        Expr::Num(10.0),
    );
    let mut cc = CallCounter::default();
    cc.visit_expr(&e);
    println!("{:?}", cc.calls); // {"f": 2, "g": 1}

    let mut d = Depth::default();
    d.visit_expr(&e);
    println!("{}", d.max); // 5

    let mut m = MaxLit(f64::NEG_INFINITY);
    m.visit_expr(&e);
    println!("{}", m.0); // 10

    // ?Sized on the walk functions also allows a trait object:
    let dynv: &mut dyn Visitor = &mut m;
    dynv.visit_expr(&e);
}
```

▶ Run: `cargo run -p patterns-09-visitor --example s04_visitor_trait_walk`

This is the shape of `syn::visit::Visit`: one `visit_*` method per syntax tree type (`visit_expr`, `visit_expr_binary`, `visit_item_fn`, and so on, well over a hundred of them), each defaulting to the free function of the same name in the `syn::visit` module, which visits that node's children. The code is generated from syn's type definitions and sits behind the `visit` cargo feature. Proc macros use it to find, say, every `.await` or every use of a lifetime in an item without writing the recursion. rustc's own AST and HIR visitors follow the same design, with default methods that call free functions named `walk_*`.

### Why the walk functions say `?Sized`

Inside a trait's default method, `Self` is not known to be `Sized` (the trait might be used as `dyn Visitor`). A generic parameter has an implicit `Sized` bound, so passing `self` to a walk function without `?Sized` fails. That is the next quiz.

**Quiz:** The walk function forgot `?Sized`. What happens?

```rust
trait Visitor {
    fn visit_num(&mut self, _n: f64) {}
    fn visit_list(&mut self, xs: &[f64]) { walk_list(self, xs) }
}

fn walk_list<V: Visitor>(v: &mut V, xs: &[f64]) {
    for x in xs {
        v.visit_num(*x);
    }
}

fn main() {}
```

▶ Must fail with E0277: [snippets/quiz_s04_walk_without_unsized.rs](snippets/quiz_s04_walk_without_unsized.rs)

- **A.** Compiles: `Self` is always a concrete type when the default runs
- **B.** error[E0277]: the size for values of type `Self` cannot be known at compilation time
- **C.** error[E0038]: the trait `Visitor` is not dyn compatible

<details>
<summary>Answer</summary>

**B.** error[E0277]: the size for values of type `Self` cannot be known at compilation time

Right. Default bodies are type-checked once, for every possible `Self`, including `dyn Visitor`. rustc suggests either `where Self: Sized` on the method (which removes it from the vtable) or `V: Visitor + ?Sized` on `walk_list`. The second is the right fix, and it is why syn's walk functions are declared with `V: Visit<'ast> + ?Sized`.

</details>

**Quiz:** Using the section's `Expr`, trait and walk functions, someone writes this `CallCounter`. What does it print for the same tree `f(g(x), -f(2)) * 10`?

```rust
#![allow(dead_code)]
use std::collections::BTreeMap;
// Section 4's AST, trait and walk functions, condensed.
enum Op { Add, Sub, Mul, Div }
struct Binary { lhs: Box<Expr>, op: Op, rhs: Box<Expr> }
struct Call { func: String, args: Vec<Expr> }
enum Expr { Num(f64), Var(String), Neg(Box<Expr>), Binary(Binary), Call(Call) }
trait Visitor {
    fn visit_expr(&mut self, e: &Expr) { walk_expr(self, e) }
    fn visit_binary(&mut self, b: &Binary) { walk_binary(self, b) }
    fn visit_call(&mut self, c: &Call) { walk_call(self, c) }
}
fn walk_expr<V: Visitor + ?Sized>(v: &mut V, e: &Expr) {
    match e {
        Expr::Num(_) | Expr::Var(_) => {}
        Expr::Neg(inner) => v.visit_expr(inner),
        Expr::Binary(b) => v.visit_binary(b),
        Expr::Call(c) => v.visit_call(c),
    }
}
fn walk_binary<V: Visitor + ?Sized>(v: &mut V, b: &Binary) { v.visit_expr(&b.lhs); v.visit_expr(&b.rhs); }
fn walk_call<V: Visitor + ?Sized>(v: &mut V, c: &Call) { for a in &c.args { v.visit_expr(a); } }
fn call(f: &str, args: Vec<Expr>) -> Expr { Expr::Call(Call { func: f.into(), args }) }

#[derive(Default)]
struct CallCounter { calls: BTreeMap<String, usize> }
impl Visitor for CallCounter {
    fn visit_call(&mut self, c: &Call) {
        *self.calls.entry(c.func.clone()).or_default() += 1;
    }
}

fn main() {
    let args = vec![call("g", vec![Expr::Var("x".into())]),
                    Expr::Neg(Box::new(call("f", vec![Expr::Num(2.0)])))];
    let e = Expr::Binary(Binary { lhs: Box::new(call("f", args)), op: Op::Mul, rhs: Box::new(Expr::Num(10.0)) });
    let mut cc = CallCounter::default();
    cc.visit_expr(&e);
    println!("{:?}", cc.calls);
}
```

▶ Run: `cargo run -p patterns-09-visitor --example quiz_s04_forgot_walk`

- **A.** `{"f": 2, "g": 1}`
- **B.** `{"f": 1}`
- **C.** `{}`

<details>
<summary>Answer</summary>

**B.** `{"f": 1}`

Right. Overriding `visit_call` replaces the default body, and the default body was the recursion. Without `walk_call(self, c)` the arguments of the outer `f` are never visited. This is the classic visitor bug; it is also the pruning feature, when you do it on purpose (for example, to skip the bodies of nested closures).

</details>

### Borrowing from the tree: the `'ast` lifetime

A visitor that collects references into the tree (all variable names, without cloning) hits a wall with the signatures above. `visit_var(&mut self, name: &str)` promises nothing about how long `name` lives, so it can't be stored:

```rust
trait Visitor {
    fn visit_var(&mut self, name: &str);
}

struct Names<'a> { names: Vec<&'a str> }

impl<'a> Visitor for Names<'a> {
    fn visit_var(&mut self, name: &str) {
        self.names.push(name);
    }
}

fn main() {}
```

```text
error: lifetime may not live long enough
 --> src/main.rs:9:9
  |
7 | impl<'a> Visitor for Names<'a> {
  |      -- lifetime `'a` defined here
8 |     fn visit_var(&mut self, name: &str) {
  |                                   - let's call the lifetime of this reference `'1`
9 |         self.names.push(name);
  |         ^^^^^^^^^^^^^^^^^^^^^ argument requires that `'1` must outlive `'a`
```

▶ Must fail to compile: [snippets/s04_cannot_store_borrowed_name.rs](snippets/s04_cannot_store_borrowed_name.rs) (a borrow checker error, which has no code)

syn solves this by putting the tree's lifetime on the trait: `trait Visit<'ast>` with methods like `fn visit_expr(&mut self, i: &'ast Expr)`. Every node handed to the visitor lives for `'ast`, so a visitor can keep references:

```rust
#![allow(dead_code)]
enum Expr {
    Num(f64),
    Var(String),
    Add(Box<Expr>, Box<Expr>),
}

trait Visit<'ast> {
    fn visit_expr(&mut self, e: &'ast Expr) { walk_expr(self, e) }
    fn visit_var(&mut self, _name: &'ast str) {}
}

fn walk_expr<'ast, V: Visit<'ast> + ?Sized>(v: &mut V, e: &'ast Expr) {
    match e {
        Expr::Num(_) => {}
        Expr::Var(name) => v.visit_var(name),
        Expr::Add(l, r) => {
            v.visit_expr(l);
            v.visit_expr(r);
        }
    }
}

struct Names<'ast> { names: Vec<&'ast str> }

impl<'ast> Visit<'ast> for Names<'ast> {
    fn visit_var(&mut self, name: &'ast str) {
        self.names.push(name); // borrowed from the tree, no clone
    }
}

fn main() {
    let v = |s: &str| Box::new(Expr::Var(s.into()));
    let e = Expr::Add(v("a"), Box::new(Expr::Add(Box::new(Expr::Num(1.0)), v("b"))));
    let mut n = Names { names: vec![] };
    n.visit_expr(&e);
    println!("{:?}", n.names); // ["a", "b"]
}
```

▶ Run: `cargo run -p patterns-09-visitor --example s04_visit_ast_lifetime`

syn's `VisitMut` has no such lifetime: its nodes come in as `&mut`, and stashing many `&mut` borrows into the tree while still walking it is exactly what the borrow checker forbids.

<a id="s5"></a>

## Visitors that return values, and Fold

A `()`-returning visitor forces results into mutable state (`CallCounter.calls`, the `Eval` stack in section 1). When each operation naturally produces a value per node, give the trait an associated type and let `accept` be generic over the visitor:

```rust
#![allow(dead_code)]
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op { Add, Sub, Mul, Div }
impl Op {
    fn apply(self, l: f64, r: f64) -> f64 {
        match self { Op::Add => l + r, Op::Sub => l - r, Op::Mul => l * r, Op::Div => l / r }
    }
    fn symbol(self) -> &'static str {
        match self { Op::Add => "+", Op::Sub => "-", Op::Mul => "*", Op::Div => "/" }
    }
}

enum Expr { Num(f64), Var(String), Bin(Box<Expr>, Op, Box<Expr>) }

trait ExprVisitor {
    type Output;
    fn num(&mut self, n: f64) -> Self::Output;
    fn var(&mut self, name: &str) -> Self::Output;
    fn bin(&mut self, l: &Expr, op: Op, r: &Expr) -> Self::Output;
}

impl Expr {
    fn accept<V: ExprVisitor>(&self, v: &mut V) -> V::Output {
        match self {
            Expr::Num(n) => v.num(*n),
            Expr::Var(s) => v.var(s),
            Expr::Bin(l, op, r) => v.bin(l, *op, r),
        }
    }
}

struct Eval<'e> { env: &'e HashMap<String, f64> }
impl ExprVisitor for Eval<'_> {
    type Output = Option<f64>;
    fn num(&mut self, n: f64) -> Option<f64> { Some(n) }
    fn var(&mut self, name: &str) -> Option<f64> { self.env.get(name).copied() }
    fn bin(&mut self, l: &Expr, op: Op, r: &Expr) -> Option<f64> {
        Some(op.apply(l.accept(self)?, r.accept(self)?))
    }
}

struct Show;
impl ExprVisitor for Show {
    type Output = String;
    fn num(&mut self, n: f64) -> String { n.to_string() }
    fn var(&mut self, name: &str) -> String { name.to_string() }
    fn bin(&mut self, l: &Expr, op: Op, r: &Expr) -> String {
        format!("({} {} {})", l.accept(self), op.symbol(), r.accept(self))
    }
}

fn main() {
    let e = Expr::Bin(Box::new(Expr::Var("x".into())), Op::Div, Box::new(Expr::Num(4.0)));
    let env = HashMap::from([("x".to_string(), 10.0)]);
    println!("{} = {:?}", e.accept(&mut Show), e.accept(&mut Eval { env: &env })); // (x / 4) = Some(2.5)
}
```

▶ Run: `cargo run -p patterns-09-visitor --example s05_visitor_with_output`

Be honest about what this buys. `accept` is a `match` that forwards to methods, so `Show` is `show` from section 2 with extra steps. The trait earns its keep only if something generic consumes it (a driver that runs any `ExprVisitor`, or several visitors sharing helper code), or if you need to swap the visitor at runtime. Since the trait has an associated type, a `dyn ExprVisitor` must name it (`dyn ExprVisitor<Output = String>`), and `accept` as written is generic, so it is monomorphised per visitor and fully statically dispatched.

### Fold: take ownership, rebuild the tree

Transformations (constant folding, desugaring, macro expansion) produce a new tree. A Fold takes each node **by value** and returns a node, reusing the same default-method-plus-free-function layout. syn's `syn::fold::Fold` is this shape (methods like `fold_expr(&mut self, i: Expr) -> Expr`, behind the `fold` feature). Taking ownership means unchanged leaves are moved, not cloned, and a `Box` can be unpacked with `*boxed`.

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Op { Add, Sub, Mul, Div }
impl Op {
    fn apply(self, l: f64, r: f64) -> f64 {
        match self { Op::Add => l + r, Op::Sub => l - r, Op::Mul => l * r, Op::Div => l / r }
    }
    fn symbol(self) -> &'static str {
        match self { Op::Add => "+", Op::Sub => "-", Op::Mul => "*", Op::Div => "/" }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Expr { Num(f64), Var(String), Bin(Box<Expr>, Op, Box<Expr>) }

fn show(e: &Expr) -> String {
    match e {
        Expr::Num(n) => n.to_string(),
        Expr::Var(s) => s.clone(),
        Expr::Bin(l, op, r) => format!("({} {} {})", show(l), op.symbol(), show(r)),
    }
}
fn num(n: f64) -> Expr { Expr::Num(n) }
fn var(s: &str) -> Expr { Expr::Var(s.into()) }
fn bin(l: Expr, op: Op, r: Expr) -> Expr { Expr::Bin(Box::new(l), op, Box::new(r)) }

trait Fold {
    fn fold_expr(&mut self, e: Expr) -> Expr { fold_expr(self, e) }
    fn fold_var(&mut self, name: String) -> Expr { Expr::Var(name) }
    fn fold_bin(&mut self, l: Expr, op: Op, r: Expr) -> Expr { fold_bin(self, l, op, r) }
}

fn fold_expr<F: Fold + ?Sized>(f: &mut F, e: Expr) -> Expr {
    match e {
        Expr::Num(n) => Expr::Num(n),
        Expr::Var(name) => f.fold_var(name),
        Expr::Bin(l, op, r) => f.fold_bin(*l, op, *r), // move out of the boxes
    }
}
fn fold_bin<F: Fold + ?Sized>(f: &mut F, l: Expr, op: Op, r: Expr) -> Expr {
    bin(f.fold_expr(l), op, f.fold_expr(r))
}

// Replace one variable by a number.
struct Subst<'a> { name: &'a str, value: f64 }
impl Fold for Subst<'_> {
    fn fold_var(&mut self, name: String) -> Expr {
        if name == self.name { Expr::Num(self.value) } else { Expr::Var(name) }
    }
}

// Bottom-up constant folding: fold the children first, then look at them.
struct ConstFold;
impl Fold for ConstFold {
    fn fold_bin(&mut self, l: Expr, op: Op, r: Expr) -> Expr {
        let l = self.fold_expr(l);
        let r = self.fold_expr(r);
        match (l, r) {
            (Expr::Num(a), Expr::Num(b)) => Expr::Num(op.apply(a, b)),
            (l, r) => bin(l, op, r),
        }
    }
}

fn main() {
    // (1 + 2) * (x - 8 / 2)
    let e = bin(bin(num(1.0), Op::Add, num(2.0)), Op::Mul,
                bin(var("x"), Op::Sub, bin(num(8.0), Op::Div, num(2.0))));
    let partial = ConstFold.fold_expr(e.clone());
    println!("{}", show(&partial)); // (3 * (x - 4))

    let full = ConstFold.fold_expr(Subst { name: "x", value: 5.0 }.fold_expr(e));
    println!("{}", show(&full));    // 3
}
```

▶ Run: `cargo run -p patterns-09-visitor --example s05_fold`

Two passes compose by function application, each pass is a small type that overrides one or two hooks, and the traversal code exists once. That is the real payoff of the Fold shape in a compiler with many passes.

> Fold allocates a new `Box` for every rebuilt interior node even when nothing changed. That's usually fine. If it isn't, use `VisitMut` (section 6) to rewrite in place, or hold nodes in an arena and rewrite indices.

**Quiz:** Same `Fold` trait, but this `ConstFold` checks for two numbers **before** folding the children. What does it print?

```rust
#![allow(dead_code)]
// Section 5's Expr, show and Fold, condensed.
#[derive(Clone, Copy)]
enum Op { Add, Sub, Mul, Div }
impl Op {
    fn apply(self, l: f64, r: f64) -> f64 { match self { Op::Add => l + r, Op::Sub => l - r, Op::Mul => l * r, Op::Div => l / r } }
    fn symbol(self) -> &'static str { match self { Op::Add => "+", Op::Sub => "-", Op::Mul => "*", Op::Div => "/" } }
}
enum Expr { Num(f64), Var(String), Bin(Box<Expr>, Op, Box<Expr>) }
fn show(e: &Expr) -> String {
    match e {
        Expr::Num(n) => n.to_string(),
        Expr::Var(s) => s.clone(),
        Expr::Bin(l, op, r) => format!("({} {} {})", show(l), op.symbol(), show(r)),
    }
}
fn bin(l: Expr, op: Op, r: Expr) -> Expr { Expr::Bin(Box::new(l), op, Box::new(r)) }
trait Fold {
    fn fold_expr(&mut self, e: Expr) -> Expr { fold_expr(self, e) }
    fn fold_bin(&mut self, l: Expr, op: Op, r: Expr) -> Expr { fold_bin(self, l, op, r) }
}
fn fold_expr<F: Fold + ?Sized>(f: &mut F, e: Expr) -> Expr {
    match e { Expr::Bin(l, op, r) => f.fold_bin(*l, op, *r), leaf => leaf }
}
fn fold_bin<F: Fold + ?Sized>(f: &mut F, l: Expr, op: Op, r: Expr) -> Expr {
    bin(f.fold_expr(l), op, f.fold_expr(r))
}

struct TopDown;
impl Fold for TopDown {
    fn fold_bin(&mut self, l: Expr, op: Op, r: Expr) -> Expr {
        match (l, r) {
            (Expr::Num(a), Expr::Num(b)) => Expr::Num(op.apply(a, b)),
            (l, r) => fold_bin(self, l, op, r), // recurse only if no match
        }
    }
}

fn main() {
    let e = bin(bin(Expr::Num(1.0), Op::Add, Expr::Num(2.0)), Op::Mul, Expr::Num(3.0));
    println!("{}", show(&TopDown.fold_expr(e)));
}
```

▶ Run: `cargo run -p patterns-09-visitor --example quiz_s05_top_down_fold`

- **A.** `9`
- **B.** `(3 * 3)`
- **C.** `((1 + 2) * 3)`

<details>
<summary>Answer</summary>

**B.** `(3 * 3)`

Right. At the root, the left child is still a `Bin`, so the root is not folded; the default `fold_bin` then folds the children (giving `3` and `3`) and rebuilds the root without looking again. Constant folding has to be bottom-up: fold children first, then inspect the results.

</details>

<a id="s6"></a>

## Mutable visitors: VisitMut

When a pass changes only a few spots in a large tree (rename identifiers, normalise literals), rebuilding every node is wasteful. A `VisitMut` walks `&mut` nodes and edits them in place. syn's `syn::visit_mut::VisitMut` has methods like `visit_expr_mut(&mut self, i: &mut Expr)`, same layout as before.

```rust
#![allow(dead_code)]
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op { Add, Sub, Mul, Div }
impl Op {
    fn symbol(self) -> &'static str {
        match self { Op::Add => "+", Op::Sub => "-", Op::Mul => "*", Op::Div => "/" }
    }
}
#[derive(Debug, Clone, PartialEq)]
enum Expr { Num(f64), Var(String), Neg(Box<Expr>), Bin(Box<Expr>, Op, Box<Expr>) }
fn show(e: &Expr) -> String {
    match e {
        Expr::Num(n) => n.to_string(),
        Expr::Var(s) => s.clone(),
        Expr::Neg(i) => format!("-{}", show(i)),
        Expr::Bin(l, op, r) => format!("({} {} {})", show(l), op.symbol(), show(r)),
    }
}
fn var(s: &str) -> Expr { Expr::Var(s.into()) }
fn neg(e: Expr) -> Expr { Expr::Neg(Box::new(e)) }
fn bin(l: Expr, op: Op, r: Expr) -> Expr { Expr::Bin(Box::new(l), op, Box::new(r)) }

trait VisitMut {
    fn visit_expr_mut(&mut self, e: &mut Expr) { walk_expr_mut(self, e) }
    fn visit_var_mut(&mut self, _name: &mut String) {}
}

fn walk_expr_mut<V: VisitMut + ?Sized>(v: &mut V, e: &mut Expr) {
    match e {
        Expr::Num(_) => {}
        Expr::Var(name) => v.visit_var_mut(name),
        Expr::Neg(inner) => v.visit_expr_mut(inner),
        // l and r are disjoint &mut borrows of e's fields: fine.
        Expr::Bin(l, _, r) => {
            v.visit_expr_mut(l);
            v.visit_expr_mut(r);
        }
    }
}

// Rename variables in place.
struct Rename<'m> { map: &'m HashMap<&'m str, &'m str>, count: usize }
impl VisitMut for Rename<'_> {
    fn visit_var_mut(&mut self, name: &mut String) {
        if let Some(new) = self.map.get(name.as_str()) {
            *name = new.to_string();
            self.count += 1;
        }
    }
}

// Replace whole nodes: --x becomes x. Needs ownership of the grandchild.
struct DoubleNeg;
impl VisitMut for DoubleNeg {
    fn visit_expr_mut(&mut self, e: &mut Expr) {
        if let Expr::Neg(inner) = e && let Expr::Neg(x) = &mut **inner {
            // Take the grandchild out, leaving a cheap placeholder behind.
            let x = std::mem::replace(&mut **x, Expr::Num(0.0));
            *e = x; // the old Neg(Neg(placeholder)) is dropped here
            self.visit_expr_mut(e); // the replacement may itself be --y
            return;
        }
        walk_expr_mut(self, e);
    }
}

fn main() {
    let mut e = bin(var("a"), Op::Add, neg(neg(neg(neg(var("b"))))));
    let map = HashMap::from([("a", "alpha"), ("b", "beta")]);
    let mut r = Rename { map: &map, count: 0 };
    r.visit_expr_mut(&mut e);
    println!("{} ({} renamed)", show(&e), r.count); // (alpha + ----beta) (2 renamed)

    DoubleNeg.visit_expr_mut(&mut e);
    println!("{}", show(&e)); // (alpha + beta)
}
```

▶ Run: `cargo run -p patterns-09-visitor --example s06_visit_mut`

### Borrow rules while visiting and mutating

- **The visitor and the tree are separate borrows.** `&mut self` is the visitor's state; `&mut Expr` is a node. That separation is what makes in-place passes easy. A visitor that tries to also own or hold a `&mut` to the root while walking it will fight the borrow checker, so keep the tree out of the visitor's fields.
- **Splitting is fine.** Matching `Expr::Bin(l, _, r)` on a `&mut Expr` yields two disjoint `&mut Box<Expr>`, and you can recurse into both.
- **Replacing a node needs an owned value.** You can't move a child out from behind `&mut`; you must leave something in its place. `std::mem::replace(slot, placeholder)` or `std::mem::take(slot)` (if the node type has a cheap `Default`) gives you ownership. A cheap placeholder variant (here `Num(0.0)`; some ASTs add a dedicated `Expr::Dummy` or `Expr::Err`) makes this painless.
- **Order matters after a replacement.** Decide whether to visit the new node, its children, or nothing. `DoubleNeg` revisits the replacement so `----beta` collapses fully.

**Quiz:** A first attempt at the double negation rewrite. What happens?

```rust
enum Expr { Num(f64), Neg(Box<Expr>) }

fn simplify(e: &mut Expr) {
    if let Expr::Neg(inner) = e && let Expr::Neg(x) = &mut **inner {
        *e = **x;
    }
}

fn main() {
    let mut e = Expr::Neg(Box::new(Expr::Neg(Box::new(Expr::Num(1.0)))));
    simplify(&mut e);
    if let Expr::Num(n) = e { println!("{n}"); }
}
```

▶ Must fail with E0507: [snippets/quiz_s06_move_out_of_mut_ref.rs](snippets/quiz_s06_move_out_of_mut_ref.rs)

- **A.** Prints `1`: `**x` moves the grandchild out of its box
- **B.** error[E0507]: cannot move out of `**x` which is behind a mutable reference
- **C.** error[E0506]: cannot assign to `*e` because it is borrowed

<details>
<summary>Answer</summary>

**B.** error[E0507]: cannot move out of `**x` which is behind a mutable reference

Right. `x` is a `&mut Box<Expr>`; moving out of `**x` would leave a hole in a tree you only borrowed. Moving out of a box with `*b` works only when you own the box. Use `std::mem::replace(&mut **x, placeholder)` to get an owned value first, as `DoubleNeg` does.

</details>

**Quiz:** With the section's `Rename` visitor, the map renames `x` to `a` and `a` to `b`. The input is `(x + a)`. What is printed?

```rust
use std::collections::HashMap;
enum Expr { Var(String), Add(Box<Expr>, Box<Expr>) }
fn show(e: &Expr) -> String {
    match e {
        Expr::Var(s) => s.clone(),
        Expr::Add(l, r) => format!("({} + {})", show(l), show(r)),
    }
}
trait VisitMut {
    fn visit_expr_mut(&mut self, e: &mut Expr) { walk_expr_mut(self, e) }
    fn visit_var_mut(&mut self, _name: &mut String) {}
}
fn walk_expr_mut<V: VisitMut + ?Sized>(v: &mut V, e: &mut Expr) {
    match e {
        Expr::Var(name) => v.visit_var_mut(name),
        Expr::Add(l, r) => { v.visit_expr_mut(l); v.visit_expr_mut(r); }
    }
}
struct Rename<'m> { map: &'m HashMap<&'m str, &'m str>, count: usize }
impl VisitMut for Rename<'_> {
    fn visit_var_mut(&mut self, name: &mut String) {
        if let Some(new) = self.map.get(name.as_str()) {
            *name = new.to_string();
            self.count += 1;
        }
    }
}

fn main() {
    let v = |s: &str| Box::new(Expr::Var(s.into()));
    let mut e = Expr::Add(v("x"), v("a"));
    let map = HashMap::from([("x", "a"), ("a", "b")]);
    let mut r = Rename { map: &map, count: 0 };
    r.visit_expr_mut(&mut e);
    println!("{} {}", show(&e), r.count);
}
```

▶ Run: `cargo run -p patterns-09-visitor --example quiz_s06_simultaneous_rename`

- **A.** `(a + b) 2`
- **B.** `(b + b) 3`
- **C.** `(b + b) 2`

<details>
<summary>Answer</summary>

**A.** `(a + b) 2`

Right. Each node is visited once and each rename looks up the original name, so the renaming is simultaneous, not chained. `x` becomes `a` and the existing `a` becomes `b`. (Whether that is correct depends on your language; avoiding capture in real renamers needs fresh names.)

</details>

<a id="s7"></a>

## serde's Visitor: decoupling the format from the type

serde uses the word Visitor for a different problem, and it is the most widely used visitor in the ecosystem. There are N data formats (JSON, TOML, bincode, MessagePack...) and M target types. Writing N×M parsers is out of the question. serde puts a small **data model** between them: integers, strings, sequences, maps, options and so on.

- A `Deserializer` (one per format) reads input and reports what it found by calling methods on a visitor: `visit_i64`, `visit_str`, `visit_seq`, `visit_map`, and others.
- A `Visitor` (one per target type, usually generated by `#[derive(Deserialize)]`) says what to build from each of those. Its only required method is `expecting`, used for error messages. Every `visit_*` method has a default: the narrow ones forward to a wider one (`visit_i8` to `visit_i64`, `visit_string` and `visit_borrowed_str` to `visit_str`), and the rest return an "invalid type" error.
- A type's `Deserialize::deserialize` hands its visitor to the deserializer, with a hint: `deserialize_i64`, `deserialize_struct`, or `deserialize_any` for "whatever is there". Self-describing formats like JSON can honour `deserialize_any`; formats like bincode need the hint because the bytes don't say what they are.
- Visitor methods take `self` by value (a visitor is used once), and compound data is pulled lazily through `SeqAccess::next_element` and `MapAccess::next_key`/`next_value`, which recursively deserialize the elements. The `'de` lifetime on `Visitor<'de>` lets `visit_borrowed_str` hand out `&'de str` slices of the input for zero-copy parsing.

It is still double dispatch: the format decides which `visit_*` to call (dispatch on the data), and the visitor decides what that means (dispatch on the target type). Both sides are generic, so the whole thing monomorphises to straight-line code with no trait objects. Here is a self-contained miniature with the same structure and two formats, using no crates:

```rust
use std::marker::PhantomData;

// ---- the data model: what a format can report ----
trait Visitor: Sized {
    type Value;
    fn expecting(&self) -> &'static str;
    fn visit_i64(self, v: i64) -> Result<Self::Value, String> {
        Err(format!("expected {}, got integer {v}", self.expecting()))
    }
    fn visit_str(self, v: &str) -> Result<Self::Value, String> {
        Err(format!("expected {}, got string {v:?}", self.expecting()))
    }
    fn visit_seq<A: SeqAccess>(self, _seq: A) -> Result<Self::Value, String> {
        Err(format!("expected {}, got a sequence", self.expecting()))
    }
}
trait SeqAccess {
    fn next_element<T: Deserialize>(&mut self) -> Result<Option<T>, String>;
}
trait Deserializer {
    fn deserialize_any<V: Visitor>(self, v: V) -> Result<V::Value, String>;
}
trait Deserialize: Sized {
    fn deserialize<D: Deserializer>(d: D) -> Result<Self, String>;
}

// ---- target types: they know what they want, nothing about formats ----
struct I64Visitor;
impl Visitor for I64Visitor {
    type Value = i64;
    fn expecting(&self) -> &'static str { "an integer" }
    fn visit_i64(self, v: i64) -> Result<i64, String> { Ok(v) }
}
impl Deserialize for i64 {
    fn deserialize<D: Deserializer>(d: D) -> Result<i64, String> { d.deserialize_any(I64Visitor) }
}

struct VecVisitor<T>(PhantomData<T>);
impl<T: Deserialize> Visitor for VecVisitor<T> {
    type Value = Vec<T>;
    fn expecting(&self) -> &'static str { "a sequence" }
    fn visit_seq<A: SeqAccess>(self, mut seq: A) -> Result<Vec<T>, String> {
        let mut out = Vec::new();
        while let Some(x) = seq.next_element()? {
            out.push(x);
        }
        Ok(out)
    }
}
impl<T: Deserialize> Deserialize for Vec<T> {
    fn deserialize<D: Deserializer>(d: D) -> Result<Vec<T>, String> {
        d.deserialize_any(VecVisitor(PhantomData))
    }
}

#[derive(Debug, PartialEq)]
struct Point { x: i64, y: i64 }
struct PointVisitor;
impl Visitor for PointVisitor {
    type Value = Point;
    fn expecting(&self) -> &'static str { "a point [x y]" }
    fn visit_seq<A: SeqAccess>(self, mut seq: A) -> Result<Point, String> {
        let x = seq.next_element()?.ok_or("missing x")?;
        let y = seq.next_element()?.ok_or("missing y")?;
        if seq.next_element::<i64>()?.is_some() {
            return Err("too many fields for a point".into());
        }
        Ok(Point { x, y })
    }
}
impl Deserialize for Point {
    fn deserialize<D: Deserializer>(d: D) -> Result<Point, String> { d.deserialize_any(PointVisitor) }
}

// ---- format 1: whitespace-separated text, sequences in [ ] ----
struct Text<'a> { toks: std::iter::Peekable<std::str::SplitWhitespace<'a>> }
impl Deserializer for &mut Text<'_> {
    fn deserialize_any<V: Visitor>(self, v: V) -> Result<V::Value, String> {
        match self.toks.next() {
            None => Err("unexpected end of input".to_string()),
            Some("[") => v.visit_seq(TextSeq(self)),
            Some(t) => match t.parse::<i64>() {
                Ok(n) => v.visit_i64(n),
                Err(_) => v.visit_str(t),
            },
        }
    }
}
struct TextSeq<'b, 'a>(&'b mut Text<'a>);
impl SeqAccess for TextSeq<'_, '_> {
    fn next_element<T: Deserialize>(&mut self) -> Result<Option<T>, String> {
        if self.0.toks.peek() == Some(&"]") {
            self.0.toks.next();
            return Ok(None);
        }
        T::deserialize(&mut *self.0).map(Some)
    }
}
fn from_text<T: Deserialize>(s: &str) -> Result<T, String> {
    T::deserialize(&mut Text { toks: s.split_whitespace().peekable() })
}

// ---- format 2: an in-memory value tree ----
enum Value { Int(i64), Str(String), Seq(Vec<Value>) }
impl Deserializer for Value {
    fn deserialize_any<V: Visitor>(self, v: V) -> Result<V::Value, String> {
        match self {
            Value::Int(n) => v.visit_i64(n),
            Value::Str(s) => v.visit_str(&s),
            Value::Seq(items) => v.visit_seq(ValueSeq(items.into_iter())),
        }
    }
}
struct ValueSeq(std::vec::IntoIter<Value>);
impl SeqAccess for ValueSeq {
    fn next_element<T: Deserialize>(&mut self) -> Result<Option<T>, String> {
        self.0.next().map(T::deserialize).transpose()
    }
}

fn main() {
    let v: Vec<i64> = from_text("[ 1 2 3 ]").unwrap();
    println!("{v:?}");  // [1, 2, 3]
    let ps: Vec<Point> = from_text("[ [ 1 2 ] [ 5 6 ] ]").unwrap();
    println!("{ps:?}"); // [Point { x: 1, y: 2 }, Point { x: 5, y: 6 }]

    // The same Point code, a completely different format:
    let p = Point::deserialize(Value::Seq(vec![Value::Int(1), Value::Int(2)])).unwrap();
    println!("{}", p == ps[0]); // true

    println!("{:?}", from_text::<Vec<i64>>("[ 1 two ]"));      // Err("expected an integer, got string \"two\"")
    println!("{:?}", i64::deserialize(Value::Str("7".into()))); // Err("expected an integer, got string \"7\"")
}
```

▶ Run: `cargo run -p patterns-09-visitor --example s07_mini_serde`

Adding a format means one `Deserializer` and its access types; every `Deserialize` type works with it immediately. Adding a type means one `Visitor`; it works with every format. The data model in the middle is the closed set (like the node kinds in a GoF Visitor), and both outer sides are open. Real serde's model has 29 types, and its traits add an associated error type per format and the `'de` lifetime, but the control flow is the same.

**Quiz:** With the miniature above, what does `println!("{:?}", from_text::<Point>("7"));` print?

- **A.** `Err("missing x")`
- **B.** `Err("expected a point [x y], got integer 7")`
- **C.** It panics, because `PointVisitor` doesn't implement `visit_i64`

<details>
<summary>Answer</summary>

**B.** `Err("expected a point [x y], got integer 7")`

Right. The text format sees an integer token and calls `visit_i64`; `PointVisitor` didn't override it, so the default runs and builds the message from `expecting()`. That is exactly why `expecting` is the one required method on serde's Visitor: its text is what you read in "invalid type: integer `7`, expected a point".

</details>

<a id="s8"></a>

## Choosing, non\_exhaustive, and deep trees

### Plain match vs visitor trait vs trait objects

- **Plain `match`** is the default. Small or medium AST, operations that each need their own signature, patterns that look at several levels at once. Exhaustiveness keeps you honest when variants change.
- **Visitor trait with default walk methods** when the tree has many node types and most passes care about a few of them, or when downstream code (users of your AST crate) writes analyses and you want them insulated from new node types. Add `VisitMut` and `Fold` variants as needed. The cost is generated-looking boilerplate and the forget-to-walk bug.
- **Trait objects** when the node set must be open, especially across crates (plugins, user-defined plan nodes, UI widgets), and the operation set is small and stable.
- **serde-style visitor** when you are decoupling two open families through a closed intermediate vocabulary.

### `#[non_exhaustive]` and downstream matches

If you publish an AST crate, adding a variant to a public enum is a breaking change: every downstream exhaustive `match` stops compiling. `#[non_exhaustive]` on the enum reserves the right to add variants. The rule is per crate: **outside the defining crate**, a `match` on the enum must include a wildcard arm (`_`, or a binding that matches anything) even if it lists every current variant. Inside the defining crate the attribute has no effect on matching. Applied to a variant (or a struct) instead, it means the variant can't be constructed with its literal outside the crate and patterns on it there need `..`.

```rust
// crate `shapes` (src/lib.rs)
#[non_exhaustive]
pub enum Expr {
    Num(f64),
    Neg(Box<Expr>),
}
```

▶ Run: `cargo run -p patterns-09-visitor --example s08_shapes_crate` (the library side alone; it compiles, and its `main` is empty)

```rust
// another crate, depending on `shapes`
use shapes::Expr;

fn eval(e: &Expr) -> f64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Neg(inner) => -eval(inner),
    }
}
```

```text
error[E0004]: non-exhaustive patterns: `&_` not covered
 --> src/main.rs:5:11
  |
5 |     match e {
  |           ^ pattern `&_` not covered
  |
note: `Expr` defined here
 --> shapes/src/lib.rs:3:1
  |
3 | pub enum Expr {
  | ^^^^^^^^^^^^^
  = note: the matched value is of type `&Expr`
  = note: `Expr` is marked as non-exhaustive, so a wildcard `_` is necessary to match exhaustively
```

▶ Must fail with E0004: [snippets/s08_non_exhaustive_downstream.rs](snippets/s08_non_exhaustive_downstream.rs) (a snippet is one crate, so it shows the same error with std's `#[non_exhaustive]` enum `std::sync::atomic::Ordering`; the two-crate version above was checked by hand with rustc 1.97)

The trade-off is real: downstream users lose the "compiler lists every match to update" benefit, and their wildcard arm silently swallows the new variant. A visitor trait is a good companion: you ship `visit_new_thing` with a default that walks into it, so existing analyses keep traversing the new node without code changes. syn does both: its `Expr` enum is non-exhaustive, and its visitors gain methods as the syntax grows. Cargo's SemVer guide classifies adding a defaulted trait item as a minor change, with a small risk of breaking callers through method name ambiguity.

**Quiz:** The enum and the match are in the **same** crate. What happens?

```rust
#[non_exhaustive]
enum Expr {
    Num(f64),
    Neg(Box<Expr>),
}

fn eval(e: &Expr) -> f64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Neg(inner) => -eval(inner),
    }
}

fn main() {
    println!("{}", eval(&Expr::Neg(Box::new(Expr::Num(4.0)))));
}
```

▶ Run: `cargo run -p patterns-09-visitor --example quiz_s08_non_exhaustive_same_crate`

- **A.** error[E0004]: a wildcard `_` is necessary to match exhaustively
- **B.** Prints `-4`
- **C.** A warning that the attribute is unused, then `-4`

<details>
<summary>Answer</summary>

**B.** Prints `-4`

Right. Within its own crate a non-exhaustive enum is matched like any other, because the crate that adds a variant also gets to fix its own matches. The wildcard requirement applies only to other crates.

</details>

### Performance: dispatch and recursion depth

Enum dispatch is a tag compare or a jump table, inlinable and branch-predictor friendly; no allocation beyond the boxes themselves. Generic visitors (`V: Visitor`) are monomorphised: `walk_expr::<CallCounter>` is a separate function with the overrides inlined, so a syn-style visitor costs about the same as the hand-written match. Passing `&mut dyn Visitor` adds one indirect call per visit method; rarely measurable next to the pointer chasing of a boxed tree.

Recursion depth is the real risk. Every recursive pass uses stack proportional to tree depth, and parsers happily build deep trees from inputs like `1+1+1+...` or ten thousand nested parentheses. The main thread usually has 8 MiB of stack on Linux; spawned threads get 2 MiB by default. And the compiler-generated `Drop` for a boxed tree is itself recursive:

**Quiz:** This program never evaluates the tree. What happens?

```rust
#![allow(dead_code)]
enum Expr { Num(f64), Neg(Box<Expr>) }

fn main() {
    let mut e = Expr::Num(1.0);
    for _ in 0..1_000_000 {
        e = Expr::Neg(Box::new(e));
    }
    println!("built");
}
```

▶ Run: `cargo run -p patterns-09-visitor --example quiz_s08_deep_drop_overflow` (runs the quiz in a child process, because the overflow aborts it)

- **A.** Prints `built` and exits normally: building the chain is a loop, not recursion
- **B.** Prints `built`, then aborts with a stack overflow
- **C.** Aborts with a stack overflow before printing anything

<details>
<summary>Answer</summary>

**B.** Prints `built`, then aborts with a stack overflow

Right. Building is iterative, but when `e` goes out of scope at the end of `main`, dropping the outer `Box` drops its `Expr`, which drops its `Box`, and so on a million frames deep. The process prints `thread 'main' (2358) has overflowed its stack` (the number is the thread id) and `fatal runtime error: stack overflow, aborting`. A stack overflow is an abort, not a panic: it can't be caught with `catch_unwind`. (The example for this quiz runs the program in a child process and checks exactly that: `built` on stdout, an unsuccessful exit, the two stack overflow lines on stderr, no panic message.)

</details>

The fix is an explicit stack on the heap. For evaluation, push work items instead of recursing: a post-order walk where an "apply" item runs after both children have pushed their values. For teardown, consume the tree and move each child out before its parent is dropped, so every `Drop` sees a node with no boxed children left:

```rust
#![allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq)]
enum Op { Add, Mul }

enum Expr { Num(f64), Neg(Box<Expr>), Bin(Box<Expr>, Op, Box<Expr>) }

enum Work<'a> { Visit(&'a Expr), Negate, Apply(Op) }

fn eval_iter(root: &Expr) -> f64 {
    let mut work = vec![Work::Visit(root)];
    let mut vals: Vec<f64> = Vec::new();
    while let Some(w) = work.pop() {
        match w {
            Work::Visit(Expr::Num(n)) => vals.push(*n),
            Work::Visit(Expr::Neg(inner)) => {
                work.push(Work::Negate);      // runs after the child
                work.push(Work::Visit(inner));
            }
            Work::Visit(Expr::Bin(l, op, r)) => {
                work.push(Work::Apply(*op));  // runs last
                work.push(Work::Visit(r));    // runs second
                work.push(Work::Visit(l));    // runs first
            }
            Work::Negate => {
                let v = vals.pop().unwrap();
                vals.push(-v);
            }
            Work::Apply(op) => {
                let r = vals.pop().unwrap();
                let l = vals.pop().unwrap();
                vals.push(match op { Op::Add => l + r, Op::Mul => l * r });
            }
        }
    }
    vals.pop().unwrap()
}

// Drop without recursion: detach children onto a heap stack first.
fn dismantle(root: Expr) {
    let mut stack = vec![root];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Num(_) => {}
            Expr::Neg(inner) => stack.push(*inner),
            Expr::Bin(l, _, r) => {
                stack.push(*l);
                stack.push(*r);
            }
        } // the node itself is dropped here, childless
    }
}

fn main() {
    let mut e = Expr::Num(1.0);
    for i in 0..1_000_000 {
        e = if i % 2 == 0 {
            Expr::Neg(Box::new(e))
        } else {
            Expr::Bin(Box::new(e), Op::Add, Box::new(Expr::Num(1.0)))
        };
    }
    println!("{}", eval_iter(&e)); // 1
    dismantle(e);
    println!("done");
}
```

▶ Run: `cargo run -p patterns-09-visitor --example s08_explicit_stack`

The result is 1 because each `Neg` then `+ 1` pair maps x to 1 - x, and an even number of those maps 1 back to 1. In a real crate you would put the dismantling loop in `impl Drop` for a wrapper type that owns the root (the AST node enum itself can't easily implement `Drop` and still be destructured by value). Other options: limit nesting depth in the parser and return an error (serde\_json's default recursion limit of 128 is the well-known example), run the pass on a thread with a bigger stack via `std::thread::Builder::stack_size`, or store the tree in an arena whose nodes refer to each other by index, so dropping the tree is dropping one `Vec`.

> Visitor traits make iterative traversal awkward, because the recursion is in the walk functions and the overrides decide when to descend. If deep inputs are possible, either bound the depth up front or keep hot passes as explicit-stack loops over the enum.

<a id="s9"></a>

## Exercises

Each exercise is a module (`ex1` to `ex4`) in [`src/exercises.rs`](src/exercises.rs), with the types already written and `todo!()` where your code goes. Check your work with `cargo test -p patterns-09-visitor` (the tests are in [`tests/exercises.rs`](tests/exercises.rs)). The reference solutions are the same modules in [`src/solutions.rs`](src/solutions.rs); `cargo test -p patterns-09-visitor --features solutions` runs the tests against them.

### 1. Add a variant and let the compiler guide you [Level 1]

Start from the section 2 `Expr` with `eval` and `show`. Add `Pow(Box<Expr>, Box<Expr>)`, evaluated with `f64::powf` and shown as `(a ^ b)`. Fix every match the compiler reports, and also write `depth(e: &Expr) -> usize` (a leaf has depth 1). Check that `2 ^ (x + 1)` with x = 2 evaluates to 8 and has depth 3.

In `ex1` the variant is already added (so the stub compiles), and the `Pow` arms of `eval` and `show` are `todo!()`. To see the compiler guide you, delete those two arms first: E0004 points at both matches.

<details>
<summary>Hint</summary>

Add the variant first and compile: E0004 points at `eval` and `show`. Don't add a `_ =>` arm to silence it, or the next variant will slip through the same way.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: excerpt of src/solutions.rs, which cargo xtask check compiles and tests -->
```rust
/// Evaluate `e`. `Pow` uses `f64::powf`. An unknown variable gives
/// `Err("unbound variable <name>")`.
pub fn eval(e: &Expr, env: &HashMap<String, f64>) -> Result<f64, String> {
    Ok(match e {
        Expr::Num(n) => *n,
        Expr::Var(name) => *env
            .get(name)
            .ok_or_else(|| format!("unbound variable {name}"))?,
        Expr::Neg(inner) => -eval(inner, env)?,
        Expr::Bin(l, op, r) => op.apply(eval(l, env)?, eval(r, env)?),
        Expr::Pow(b, x) => eval(b, env)?.powf(eval(x, env)?),
    })
}

/// Fully parenthesised text; `Pow` shows as `(a ^ b)`.
pub fn show(e: &Expr) -> String {
    match e {
        Expr::Num(n) => n.to_string(),
        Expr::Var(name) => name.clone(),
        Expr::Neg(inner) => format!("-{}", show(inner)),
        Expr::Bin(l, op, r) => format!("({} {} {})", show(l), op.symbol(), show(r)),
        Expr::Pow(b, x) => format!("({} ^ {})", show(b), show(x)),
    }
}

/// Depth of the tree; a leaf has depth 1.
pub fn depth(e: &Expr) -> usize {
    match e {
        Expr::Num(_) | Expr::Var(_) => 1,
        Expr::Neg(inner) => 1 + depth(inner),
        Expr::Bin(l, _, r) | Expr::Pow(l, r) => 1 + depth(l).max(depth(r)),
    }
}
```

This is module `ex1` in [`src/solutions.rs`](src/solutions.rs).

The or-pattern `Expr::Bin(l, _, r) | Expr::Pow(l, r)` works because both alternatives bind `l` and `r` with the same types. Each new operation over the enum is a free function; each new variant is a guided edit.

</details>

### 2. A pruning visitor that borrows from the tree [Level 2]

Using a syn-style `Visit<'ast>` trait over an AST with `Num`, `Var`, `Add` and `Call { func, args }`, write a `FreeVars` visitor that collects distinct variable names as `&'ast str`, in first-occurrence order, but ignores everything inside calls to `debug(...)`. Override only the methods you need. In `ex2` the trait, walk functions and `free_vars(e)` driver are given; fill in the two overrides.

<details>
<summary>Hint</summary>

Override `visit_var` to record, and `visit_call` to decide: if the function is `debug`, return without calling `walk_call`; otherwise call it. Use a `Vec` plus a `contains` check (or an index set) to keep first-occurrence order.

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: excerpt of src/solutions.rs, which cargo xtask check compiles and tests -->
```rust
impl<'ast> Visit<'ast> for FreeVars<'ast> {
    fn visit_var(&mut self, name: &'ast str) {
        if !self.names.contains(&name) {
            self.names.push(name);
        }
    }
    fn visit_call(&mut self, func: &'ast str, args: &'ast [Expr]) {
        if func == "debug" {
            return; // prune: don't walk the arguments
        }
        walk_call(self, func, args);
    }
}
```

This is module `ex2` in [`src/solutions.rs`](src/solutions.rs), next to its `Visit<'ast>` trait and walk functions.

For `f(b, debug(z, a)) + (a + b) + g(c, 1)` the result is `["b", "a", "c"]`. The names borrow from the tree, so the visitor can't outlive it, and no string is cloned (a test checks that the collected `&str` points into the tree's `String`). `z` appears only under `debug`, so it is never seen; `a` also appears there, but its first visible occurrence comes later.

</details>

### 3. An algebraic simplifier as a Fold [Level 3]

Using the section 5 `Fold` trait, write a `Simplify` fold that applies, bottom-up: constant folding, `e * 1` and `1 * e` to `e`, `e + 0` and `0 + e` to `e`, and `e * 0` and `0 * e` to `0`. Check `(x * (3 - 2)) + (y * (0 * z))` simplifies to `x`, and `(x + 0) * (2 + 2)` to `(x * 4)`.

<details>
<summary>Hint</summary>

Fold both children first, then match on `(op, l, r)` by value. Patterns like `(Op::Mul, e, Expr::Num(1.0))` work: float literals are allowed in patterns and compare with `==`. Put the "both numbers" arm first. (`e * 0` to `0` ignores NaN and infinity; fine for an exercise.)

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: excerpt of src/solutions.rs, which cargo xtask check compiles and tests -->
```rust
impl Fold for Simplify {
    fn fold_bin(&mut self, l: Expr, op: Op, r: Expr) -> Expr {
        let l = self.fold_expr(l);
        let r = self.fold_expr(r);
        match (op, l, r) {
            (op, Expr::Num(a), Expr::Num(b)) => Expr::Num(op.apply(a, b)),
            (Op::Mul, e, Expr::Num(1.0)) | (Op::Mul, Expr::Num(1.0), e) => e,
            (Op::Add, e, Expr::Num(0.0)) | (Op::Add, Expr::Num(0.0), e) => e,
            (Op::Mul, _, Expr::Num(0.0)) | (Op::Mul, Expr::Num(0.0), _) => Expr::Num(0.0),
            (op, l, r) => bin(l, op, r),
        }
    }
}
```

This is module `ex3` in [`src/solutions.rs`](src/solutions.rs), with the `Fold` trait from section 5.

Because children are folded first, `0 * z` becomes `0` before its parent sees it, which turns `y * 0` into `0` and finally `x + 0` into `x`: one pass, no fixpoint loop. The or-patterns bind `e` in both alternatives, so they move the surviving child out without cloning.

</details>

### 4. Iterative printing and teardown for deep trees [Level 4]

Write `show_iter(e: &Expr) -> String` producing exactly what the recursive `show` produces (fully parenthesised, `-` prefix for `Neg`) using an explicit stack, and `dismantle(root: Expr) -> usize`, which frees the tree without recursion and returns how many nodes it freed. The `Tree` wrapper in `ex4` owns a root and calls `dismantle` from its `Drop`. Check both on a small tree against the recursive version, then on a 200 000-deep tree: the string length, and that dropping it doesn't overflow. (`cargo test` runs each test on a thread with a 2 MiB stack, where a recursive version overflows on the deep tree and aborts the whole test binary.)

<details>
<summary>Hint</summary>

Use work items `Text(&'static str)` and `Visit(&Expr)`. For a `Bin`, push in reverse order: `")"`, right child, the operator text, left child, `"("`. `dismantle` is the loop from section 8 plus a counter. (`Drop for Tree` gets the root by value with `std::mem::replace(&mut self.0, Expr::Num(0))`, since `drop` only has `&mut self`.)

</details>

<details>
<summary>Show solution</summary>

<!-- not checked: excerpt of src/solutions.rs, which cargo xtask check compiles and tests -->
```rust
enum Work<'a> {
    Text(&'static str),
    Visit(&'a Expr),
}

/// Same output as `show`, using an explicit stack instead of recursion.
pub fn show_iter(root: &Expr) -> String {
    let mut out = String::new();
    let mut work = vec![Work::Visit(root)];
    while let Some(w) = work.pop() {
        match w {
            Work::Text(t) => out.push_str(t),
            Work::Visit(Expr::Num(n)) => out.push_str(&n.to_string()),
            Work::Visit(Expr::Neg(inner)) => {
                work.push(Work::Visit(inner));
                work.push(Work::Text("-"));
            }
            Work::Visit(Expr::Bin(l, op, r)) => {
                work.push(Work::Text(")"));
                work.push(Work::Visit(r));
                work.push(Work::Text(op.text()));
                work.push(Work::Visit(l));
                work.push(Work::Text("("));
            }
        }
    }
    out
}

/// Frees the tree without recursion and returns how many nodes it freed.
pub fn dismantle(root: Expr) -> usize {
    let mut freed = 0;
    let mut stack = vec![root];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Num(_) => {}
            Expr::Neg(inner) => stack.push(*inner),
            Expr::Bin(l, _, r) => {
                stack.push(*l);
                stack.push(*r);
            }
        }
        freed += 1; // `e` is dropped here with no boxed children left
    }
    freed
}

/// Owns a root and drops it with `dismantle` (given).
pub struct Tree(pub Expr);

impl Drop for Tree {
    fn drop(&mut self) {
        dismantle(std::mem::replace(&mut self.0, Expr::Num(0)));
    }
}
```

This is module `ex4` in [`src/solutions.rs`](src/solutions.rs).

The explicit stack holds at most a few items per level on the heap, so depth is bounded by memory, not by the thread's stack size. `Tree` owns the root and can implement `Drop` while `Expr` stays a plain enum that can still be destructured by value everywhere else. Calling the recursive `show` on the deep tree, or dropping the raw `Expr`, would overflow.

</details>

<a id="s10"></a>

## Recap cheat sheet

- **GoF Visitor:** double dispatch through `accept` and `visit_x`; closed node set, open operation set.
- **Enum + match:** the same trade-off natively, with exhaustiveness checking, per-operation signatures and multi-level patterns. The default in Rust.
- **Recursive enums:** need indirection (`Box`, `Vec`, `Rc`, arena references), else E0072. `Option<Box<T>>` costs one pointer.
- **Expression problem:** enums make new operations cheap, trait objects make new variants cheap. Pick the axis that will grow.
- **Visitor trait:** one method per node type, defaults call free `walk_*` functions bounded by `V: Visitor + ?Sized`. Override what you need, call walk to continue, skip it to prune. This is syn's `Visit` and rustc's visitors.
- **Lifetimes:** put `'ast` on the trait (`Visit<'ast>`) if visitors keep references into the tree.
- **Fold:** nodes by value, returns new nodes, bottom-up for constant folding. **VisitMut:** in-place edits; replace nodes via `mem::replace`/`mem::take`.
- **serde:** the Deserializer drives a type's Visitor through a closed data model, decoupling N formats from M types.
- **Library ASTs:** `#[non_exhaustive]` forces a wildcard arm in other crates (not in your own); pair it with defaulted visitor methods.
- **Deep trees:** recursion and the default `Drop` both overflow the stack. Use explicit stacks, a depth limit, a bigger thread stack, or an arena.

| Situation | Reach for | Why |
|---|---|---|
| Small AST, a few operations | `enum` + recursive functions with `match` | Least code; compiler finds every match when a variant is added |
| Node types added by other crates | `trait Node` + `Box<dyn Node>` | Open variant set; operations fixed in the trait |
| Large AST, many passes caring about few nodes | `Visitor` trait with default methods + `walk_*` | Traversal written once; passes override only their hooks |
| Visitor must keep references to nodes | `trait Visit<'ast>`, nodes as `&'ast T` | Ties every visited node to the tree's lifetime |
| Rewriting into a new tree | `Fold` (nodes by value) | Moves unchanged parts, composes passes as functions |
| Few edits in a big tree | `VisitMut` + `mem::replace` | No reallocation of untouched nodes |
| Many formats × many types | serde-style Deserializer/Visitor | Closed data model in the middle, both sides open |
| Public AST enum that will grow | `#[non_exhaustive]` | New variants are not breaking; downstream needs `_` |
| Untrusted, possibly deep input | Depth limit, explicit stack, iterative `Drop`, or arena | Avoids aborting with a stack overflow |

**Quiz:** You maintain a public AST crate. Downstream users write lint passes over it, and you plan to add new expression kinds in minor releases without breaking them, while their passes should keep descending into the new nodes. Which design delivers that?

- **A.** A plain public enum; users write their own recursive matches
- **B.** A `#[non_exhaustive]` enum plus a `Visitor` trait whose methods all have defaults calling `walk_*`; each new kind ships with a new defaulted `visit_*` method and an updated `walk_expr`
- **C.** A GoF-style `Visitor` trait with no default methods, so users are forced to handle every kind

<details>
<summary>Answer</summary>

**B.** A `#[non_exhaustive]` enum plus a `Visitor` trait whose methods all have defaults calling `walk_*`; each new kind ships with a new defaulted `visit_*` method and an updated `walk_expr`

Right. `#[non_exhaustive]` makes adding a variant non-breaking for any matches users do write, and because the walk functions live in your crate, updating `walk_expr` means every existing pass automatically traverses the new node through the default `visit_*`. That is the syn model.

</details>

---

Further reading: [Visitor in the Rust Design Patterns book](https://rust-unofficial.github.io/patterns/patterns/behavioural/visitor.html) · [Fold in the same book](https://rust-unofficial.github.io/patterns/patterns/creational/fold.html) · [syn::visit](https://docs.rs/syn/latest/syn/visit/index.html) · [syn::fold](https://docs.rs/syn/latest/syn/fold/index.html) · [serde: Implementing Deserialize](https://serde.rs/impl-deserialize.html) · [serde::de::Visitor](https://docs.rs/serde/latest/serde/de/trait.Visitor.html) · [Reference: the non\_exhaustive attribute](https://doc.rust-lang.org/reference/attributes/type_system.html) · [Cargo SemVer compatibility](https://doc.rust-lang.org/cargo/reference/semver.html) · [API Guidelines: future proofing](https://rust-lang.github.io/api-guidelines/future-proofing.html)

[Back to the Rust Design Patterns overview](../README.md)

[Next: Extension and sealed traits](../10-extension/README.md)
