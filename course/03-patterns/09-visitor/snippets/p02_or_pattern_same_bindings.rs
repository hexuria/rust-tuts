// Primer: Before the exercises
// expect-error: E0408
enum Expr {
    Num(f64),
    Neg(Box<Expr>),
    Bin(Box<Expr>, char, Box<Expr>),
}

fn left_depth(e: &Expr) -> usize {
    match e {
        Expr::Num(_) => 1,
        Expr::Neg(inner) | Expr::Bin(inner, _, _rest) => 1 + left_depth(inner),
    }
}

fn main() {
    println!("{}", left_depth(&Expr::Num(1.0)));
}
