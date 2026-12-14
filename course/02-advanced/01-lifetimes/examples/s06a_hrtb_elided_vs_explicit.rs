// Lesson section 6: Higher-ranked trait bounds

fn apply_elided<F: Fn(&str) -> &str>(f: F) -> String {
    let local = String::from("  padded  ");
    f(&local).to_string() // f is called with a borrow of a local
}

fn apply_explicit<F>(f: F) -> String
where
    F: for<'a> Fn(&'a str) -> &'a str,
{
    let local = String::from("  padded  ");
    f(&local).to_string()
}

fn main() {
    assert_eq!(apply_elided(str::trim), "padded");
    assert_eq!(apply_explicit(|s| s), "  padded  ");
    println!("ok");
}

// expect-stdout:
// ok
