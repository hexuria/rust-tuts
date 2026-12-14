// Lesson section 2: Fragment specifiers and follow sets

macro_rules! new_expr { ($e:expr) => { "expr" }; (_) => { "underscore" }; }
macro_rules! old_expr { ($e:expr_2021) => { "expr" }; (_) => { "underscore" }; }
fn main() {
    println!("{} {}", new_expr!(_), old_expr!(_));
}

// expect-stdout:
// expr underscore
