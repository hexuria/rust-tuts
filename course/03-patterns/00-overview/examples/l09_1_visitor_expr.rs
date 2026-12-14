// Overview lesson 9: Visitor and enum dispatch

enum Expr { Num(i64), Neg(Box<Expr>), Add(Box<Expr>, Box<Expr>) }
use Expr::*;

// A new operation is a new function.
fn eval(e: &Expr) -> i64 {
    match e {
        Num(n) => *n,
        Neg(x) => -eval(x),
        Add(a, b) => eval(a) + eval(b),
    }
}

// A visitor: visit() walks the tree, implementors override the hooks they need.
trait Visitor {
    fn visit_num(&mut self, _n: i64) {}
    fn visit(&mut self, e: &Expr) {
        match e {
            Num(n) => self.visit_num(*n),
            Neg(x) => self.visit(x),
            Add(a, b) => { self.visit(a); self.visit(b); }
        }
    }
}

struct MaxNum(i64);
impl Visitor for MaxNum { fn visit_num(&mut self, n: i64) { self.0 = self.0.max(n) } }

fn main() {
    let e = Add(Box::new(Num(2)), Box::new(Neg(Box::new(Num(5)))));
    println!("{}", eval(&e)); // -3
    let mut v = MaxNum(i64::MIN);
    v.visit(&e);
    println!("{}", v.0); // 5
}

// expect-stdout:
// -3
// 5
