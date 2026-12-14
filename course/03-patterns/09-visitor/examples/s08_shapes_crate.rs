// Lesson section 08: Choosing, non_exhaustive, and deep trees (the `shapes` library side)

// crate `shapes` (src/lib.rs)
#[non_exhaustive]
pub enum Expr {
    Num(f64),
    Neg(Box<Expr>),
}

fn main() {}
