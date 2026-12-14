// Primer: Before the exercises
#[derive(Debug)]
enum Expr {
    Leaf,
    Neg(Box<Expr>),
}

fn depth(e: &Expr) -> usize {
    match e {
        Expr::Leaf => 1,
        // `inner` is a &Box<Expr>; passing it where a &Expr is expected derefs it for you
        Expr::Neg(inner) => 1 + depth(inner),
    }
}

fn strip_neg(e: Expr) -> Expr {
    match e {
        // `b` is a Box<Expr>; `*b` moves the Expr out and frees the box
        Expr::Neg(b) => *b,
        other => other,
    }
}

fn main() {
    let e = Expr::Neg(Box::new(Expr::Neg(Box::new(Expr::Leaf))));
    println!("{}", depth(&e)); // 3
    let Expr::Neg(inner) = &e else { unreachable!() };
    let explicit: &Expr = &**inner; // the same deref written out: &Box<Expr> to Box<Expr> to Expr
    println!("{}", depth(explicit)); // 2
    println!("{:?}", strip_neg(e)); // Neg(Leaf)
}

// expect-stdout:
// 3
// 2
// Neg(Leaf)
