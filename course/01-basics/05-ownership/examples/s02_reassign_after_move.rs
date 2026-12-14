// Lesson section 2: pitfall. A moved-from `let mut` variable is usable again
// once you assign it a new value.

fn main() {
    let mut s = String::from("first");
    let t = s;                 // s is now unusable...
    s = String::new();         // ...until it gets a new value
    s.push_str("second");
    println!("{t} {s}");
}

// expect-stdout:
// first second
