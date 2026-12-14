// Lesson section 6 pitfall: `..` only once per slice pattern
// (an error without a code: "`..` can only be used once per slice pattern")
// expect-error

fn main() {
    let v = [1, 2, 3, 4, 5];
    match v {
        [a, .., b, .., c] => println!("{a} {b} {c}"),
    }
}
