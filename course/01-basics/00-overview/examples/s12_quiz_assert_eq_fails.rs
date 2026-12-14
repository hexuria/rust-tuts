// Overview section 12: Testing and documentation (quiz: what does a failing assert_eq! print?)
// Panics with:
//   assertion `left == right` failed: max of 3 and 7
//     left: 3
//    right: 7
// expect: panic

fn max2(a: i32, b: i32) -> i32 {
    if a < b { a } else { b } // bug: this is min
}

fn main() {
    assert_eq!(max2(3, 7), 7, "max of 3 and 7");
}
