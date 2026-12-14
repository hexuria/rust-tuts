// Lesson section 08: Choosing, non_exhaustive, and deep trees (quiz)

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

// expect-stdout:
// -4
