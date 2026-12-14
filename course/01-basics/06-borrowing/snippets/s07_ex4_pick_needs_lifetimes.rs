// Lesson section 7, exercise 4: why `pick` does not compile as written
// expect-error: E0106

fn pick(a: &str, b: &str) -> (&str, &str) {
    (a, b)
}

fn main() {}
