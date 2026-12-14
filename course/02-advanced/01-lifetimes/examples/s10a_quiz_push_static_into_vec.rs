// Lesson section 10: Recap cheat sheet (quiz)

fn add_default<'a>(v: &mut Vec<&'a str>, fallback: &'static str) {
    v.push(fallback);
}

fn main() {
    let local = String::from("local");
    let mut v = vec![local.as_str()];
    add_default(&mut v, "default");
    println!("{v:?}");
}

// expect-stdout:
// ["local", "default"]
