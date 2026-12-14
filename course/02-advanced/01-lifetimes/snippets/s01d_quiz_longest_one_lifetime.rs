// Lesson section 1: Lifetimes are constraints, not durations (quiz)
// expect-error: E0597

fn longest<'a>(x: &'a str, _y: &'a str) -> &'a str {
    x
}

fn main() {
    let s;
    {
        let t = String::from("temporary");
        s = longest("hello", &t);
    }
    println!("{s}");
}
