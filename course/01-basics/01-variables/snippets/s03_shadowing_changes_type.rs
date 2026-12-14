// Lesson section 3: Shadowing vs `mut`
// expect-error: E0308

fn main() {
    let spaces = "   ";               // &str
    let spaces = spaces.len();        // usize: fine, it's a new binding

    let mut s = "hello";
    s = s.len();                     // error[E0308]: mismatched types
                                     // expected `&str`, found `usize`
}
