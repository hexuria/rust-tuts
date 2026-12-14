// expect-error: E0571
// Lesson section 2: rustc: `break` with value from a `while` loop

fn main() {
    let mut i = 0;
    let x = while i < 5 { if i == 3 { break i; } i += 1; };
}
