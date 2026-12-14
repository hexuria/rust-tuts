// Lesson section 06: Mutable visitors: VisitMut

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

// expect-stdout:
// (alpha + ----beta) (2 renamed)
// (alpha + beta)
