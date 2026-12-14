// Lesson section 05: Visitors that return values, and Fold (quiz)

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

// expect-stdout:
// (3 * 3)
