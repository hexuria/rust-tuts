// Lesson section 06: Mutable visitors: VisitMut (quiz)
// expect-error: E0507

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
