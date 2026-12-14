// Lesson section 5 quiz: deref coercion never goes from &str to &String
// expect-error: E0308

fn f(s: &String) -> usize { s.len() }

fn main() {
    f("lit");
}
