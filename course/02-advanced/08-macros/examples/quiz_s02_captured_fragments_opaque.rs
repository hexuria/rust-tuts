// Lesson section 2: Fragment specifiers and follow sets
// Quiz: an `expr` capture is forwarded as an opaque node, a `tt` capture as the raw token.

macro_rules! inner { (1) => { "literal one" }; ($e:expr) => { "some expr" }; }
macro_rules! via_expr { ($e:expr) => { inner!($e) }; }
macro_rules! via_tt { ($t:tt) => { inner!($t) }; }
// Not in the quiz: a `literal` capture is opaque too.
macro_rules! via_literal { ($l:literal) => { inner!($l) }; }

fn main() {
    println!("via_expr: {}", via_expr!(1));
    println!("via_tt: {}", via_tt!(1));
    println!("via_literal: {}", via_literal!(1));
}

// expect-stdout:
// via_expr: some expr
// via_tt: literal one
// via_literal: some expr
