// Lesson section 5: Variance

fn shorten<'a>(x: &'static str) -> &'a str {
    x // covariant in 'a: &'static str <: &'a str
}

fn shorten_inner<'a, 'b>(x: &'a &'static str) -> &'a &'b str {
    x // covariant in T as well
}

fn main() {
    let local = String::from("x");
    let s: &str = shorten("lit");
    let v: Vec<&str> = vec![s, &local]; // Vec<T> is covariant too
    println!("{v:?} {}", shorten_inner(&"y"));
}

// expect-stdout:
// ["lit", "x"] y
