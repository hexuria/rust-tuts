// Primer: Before the exercises
// expect-error: E0631
fn main() {
    let digits = "a1".chars().filter(char::is_numeric);   // error[E0631]: type mismatch in function arguments
    let _ = digits;
}
