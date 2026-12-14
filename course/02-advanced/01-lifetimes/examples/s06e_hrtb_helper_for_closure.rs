// Lesson section 6: Higher-ranked trait bounds

fn hrtb<F: for<'a> Fn(&'a str) -> &'a str>(f: F) -> F {
    f
}

fn main() {
    let first_word = hrtb(|s| s.split(' ').next().unwrap_or(""));
    let owned = String::from("hello world");
    assert_eq!(first_word(&owned), "hello");
    println!("{}", first_word("a b"));
}

// expect-stdout:
// a
