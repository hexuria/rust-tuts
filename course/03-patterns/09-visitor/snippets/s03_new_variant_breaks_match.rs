// Lesson section 03: The expression problem
// expect-error: E0004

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
