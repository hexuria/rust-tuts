// expect-error: E0571
// Lesson section 2: quiz option B. Even `while true` cannot break with a value.

fn main() {
    let r = while true { break 5; };
}
