// Lesson section 5 quiz: a plain identifier in a pattern is a new binding

fn main() {
    let expected = 3;
    let n = 7;
    match n {
        expected => println!("matched {expected}"),
        _ => println!("other"),
    }
}

// expect-stdout:
// matched 7
