// Lesson section 1: Result is #[must_use], so ignoring one warns
// expect-warning: unused `Result` that must be used

fn main() {
    "42".parse::<i32>();
}
