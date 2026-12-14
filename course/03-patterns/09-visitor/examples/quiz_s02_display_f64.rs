// Lesson section 02: In Rust: usually just an enum and a match (quiz)

#![allow(dead_code)]
#[derive(Clone, Copy)]
enum Op { Add, Sub, Mul, Div }
enum Expr { Num(f64), Var(String), Neg(Box<Expr>), Bin(Box<Expr>, Op, Box<Expr>) }

// show as in the section; eval condensed to a single variable x
fn sym(op: Op) -> &'static str { match op { Op::Add => "+", Op::Sub => "-", Op::Mul => "*", Op::Div => "/" } }
fn show(e: &Expr) -> String {
    match e {
        Expr::Num(n) => n.to_string(),
        Expr::Var(name) => name.clone(),
        Expr::Neg(inner) => format!("-{}", show(inner)),
        Expr::Bin(l, op, r) => format!("({} {} {})", show(l), sym(*op), show(r)),
    }
}
fn eval(e: &Expr, x: f64) -> f64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Var(_) => x,
        Expr::Neg(inner) => -eval(inner, x),
        Expr::Bin(l, op, r) => {
            let (a, b) = (eval(l, x), eval(r, x));
            match op { Op::Add => a + b, Op::Sub => a - b, Op::Mul => a * b, Op::Div => a / b }
        }
    }
}

fn main() {
    let b = Box::new;
    // 1 - -(x * 2.5)
    let e = Expr::Bin(b(Expr::Num(1.0)), Op::Sub,
        b(Expr::Neg(b(Expr::Bin(b(Expr::Var("x".into())), Op::Mul, b(Expr::Num(2.5)))))));
    println!("{} = {}", show(&e), eval(&e, 2.0));
}

// expect-stdout:
// (1 - -(x * 2.5)) = 6
