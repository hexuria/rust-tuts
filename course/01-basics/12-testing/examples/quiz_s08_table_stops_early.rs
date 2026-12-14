// Lesson section 8 quiz: a table loop stops at the first failing case
// Panics with: assertion `left == right` failed: case "b"
// expect: panic

fn main() {
    let cases = [("a", 1), ("b", 2), ("c", 3), ("d", 4)];
    for (name, n) in cases {
        println!("checking {name}");
        assert_eq!(n % 2, 1, "case {name:?}");
    }
}

// expect-stdout:
// checking a
// checking b
