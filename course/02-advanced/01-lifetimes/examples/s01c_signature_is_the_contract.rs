// Lesson section 1: Lifetimes are constraints, not durations

fn first<'a, 'b>(x: &'a str, _y: &'b str) -> &'a str {
    x
}

fn main() {
    let s;
    {
        let t = String::from("temporary");
        s = first("hello", &t); // the result is tied to 'a only
    }
    println!("{s}");
}

// expect-stdout:
// hello
