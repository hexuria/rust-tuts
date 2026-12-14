// Lesson section 4: move closures

fn main() {
    let s = String::from("hello");
    let r = &s;
    let len = move || r.len();
    println!("{s}");
    assert_eq!(len(), 5);
}

// expect-stdout:
// hello
