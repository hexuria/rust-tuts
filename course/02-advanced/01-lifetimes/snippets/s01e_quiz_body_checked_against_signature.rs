// Lesson section 1: Lifetimes are constraints, not durations (quiz)
// expect-error

fn first<'a, 'b>(_x: &'a str, y: &'b str) -> &'a str {
    y
}

fn main() {
    println!("{}", first("a", "b"));
}
