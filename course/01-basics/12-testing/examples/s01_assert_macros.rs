// Lesson section 1: #[test] and the assert macros (they work in any code, not only tests)

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let (a, b) = (3, 5);
    assert!(add(a, b) == add(b, a), "add({a}, {b}) should equal add({b}, {a})");
    assert_eq!(add(2, 2), 4);
    assert_ne!(add(2, 2), 5, "2 + 2 is never 5");
    debug_assert!(add(0, 0) == 0); // checked in debug builds only
    println!("all assertions passed");
}

// expect-stdout:
// all assertions passed
