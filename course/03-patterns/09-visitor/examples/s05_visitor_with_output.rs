// Lesson section 05: Visitors that return values, and Fold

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

// expect-stdout:
// (x / 4) = Some(2.5)
