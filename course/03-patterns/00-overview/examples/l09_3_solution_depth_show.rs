// Overview lesson 9: Visitor and enum dispatch (exercise solution)

enum Expr { Num(i64), Neg(Box<Expr>), Add(Box<Expr>, Box<Expr>) }
use Expr::*;

fn depth(e: &Expr) -> usize {
    match e {
        Num(_) => 1,
        Neg(x) => 1 + depth(x),
        Add(a, b) => 1 + depth(a).max(depth(b)),
    }
}

fn show(e: &Expr) -> String {
    match e {
        Num(n) => n.to_string(),
        Neg(x) => format!("-{}", show(x)),
        Add(a, b) => format!("({} + {})", show(a), show(b)),
    }
}

fn main() {
    let e = Add(Box::new(Num(1)), Box::new(Neg(Box::new(Add(Box::new(Num(2)), Box::new(Num(3)))))));
    assert_eq!((depth(&Num(7)), depth(&e)), (1, 4));
    assert_eq!(show(&e), "(1 + -(2 + 3))");
    println!("ok");
}

// expect-stdout:
// ok
