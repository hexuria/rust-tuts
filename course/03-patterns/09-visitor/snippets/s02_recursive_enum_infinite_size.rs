// Lesson section 02: In Rust: usually just an enum and a match (recursive enums need indirection)
// expect-error: E0072

enum Expr {
    Num(f64),
    Neg(Expr),
    Add(Expr, Expr),
}

fn main() {}
