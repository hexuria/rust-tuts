// expect-error: E0408
// Lesson section 7: rustc: variable `y` is not bound in all patterns

fn main() {
    let p = (1, 0);
    match p {
        (x, 0) | (0, y) => println!("on an axis"),
        _ => println!("elsewhere"),
    }
}
