// Lesson section 7: quiz. `into_iter()` consumes the Vec, so you own its elements.

fn main() {
    let v: Vec<String> = vec![String::from("a"), String::from("b")];
    let s: String = v.into_iter().next().unwrap();
    println!("{s}");
}

// expect-stdout:
// a
