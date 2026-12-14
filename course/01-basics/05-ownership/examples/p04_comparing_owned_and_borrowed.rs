// Primer: Before the exercises
fn main() {
    let taken: Vec<String> = vec!["a".into(), "b".into()];   // .into(): &str -> String
    println!("{}", taken == vec!["a", "b"]);                 // true: String == &str per element

    let latest: Option<&String> = taken.last();
    // latest == Some("b")                                    // error[E0308]: expected `&String`, found `&str`
    println!("{:?}", latest.map(String::as_str));            // Some("b")
    println!("{}", latest.map(String::as_str) == Some("b")); // true
}

// expect-stdout:
// true
// Some("b")
// true
