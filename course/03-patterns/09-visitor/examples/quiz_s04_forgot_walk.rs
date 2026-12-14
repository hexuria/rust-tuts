// Lesson section 04: A Visitor trait for Rust: default methods and walk functions (quiz)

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

// expect-stdout:
// {"f": 1}
