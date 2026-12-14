// Lesson section 04: A Visitor trait for Rust: default methods and walk functions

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

// expect-stdout:
// {"f": 2, "g": 1}
// 5
// 10
