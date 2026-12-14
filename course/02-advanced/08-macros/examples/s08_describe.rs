// Lesson section 8: Derive macros, and choosing the right tool
// #[derive(Describe)] from derive/src/lib.rs.

use advanced_08_macros_derive::Describe;

#[derive(Describe)]
struct Point {
    x: i32,
    #[describe(rename = "why")]
    y: i32,
    #[describe(skip)]
    #[allow(dead_code)]
    cache: Vec<u8>,
}

#[derive(Describe)]
struct Wrapper<T> {
    inner: T,
}

fn main() {
    let p = Point { x: 1, y: 2, cache: vec![9] };
    assert_eq!(p.describe(), "Point { x: 1, why: 2 }");
    let w = Wrapper { inner: "s" };
    assert_eq!(w.describe(), "Wrapper { inner: \"s\" }");
    println!("{}", p.describe());
    println!("{}", w.describe());
}

// expect-stdout:
// Point { x: 1, why: 2 }
// Wrapper { inner: "s" }
