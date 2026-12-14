// Lesson section 02: In Rust: usually just an enum and a match (quiz)

#![allow(dead_code)]
enum Expr { Num(f64), Neg(Box<Expr>), Add(Box<Expr>, Box<Expr>) }

fn main() {
    use std::mem::size_of;
    println!("{}", size_of::<Option<Box<Expr>>>() == size_of::<Box<Expr>>());
}

// expect-stdout:
// true
