// Lesson section 1: a failing assert_eq! panics with both values and your message
// Panics with:
//   assertion `left == right` failed: 2 + 2 should be 5
//     left: 4
//    right: 5
// expect: panic

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    assert_eq!(add(2, 2), 5, "2 + 2 should be {}", 5);
}
