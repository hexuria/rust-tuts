// Lesson section 6: Higher-ranked trait bounds (quiz)
// expect-error: E0597

fn apply<'a, F: Fn(&'a str) -> &'a str>(f: F) -> String {
    let local = String::from("  padded  ");
    f(&local).to_string()
}

fn main() {
    println!("{}", apply(str::trim));
}
