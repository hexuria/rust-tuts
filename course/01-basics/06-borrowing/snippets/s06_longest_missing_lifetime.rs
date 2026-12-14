// Lesson section 6: two input lifetimes, no self, so elision can't pick one
// expect-error: E0106

fn longest(x: &str, y: &str) -> &str {   // error[E0106]: missing lifetime specifier
    if x.len() > y.len() { x } else { y }
}

fn main() {}
