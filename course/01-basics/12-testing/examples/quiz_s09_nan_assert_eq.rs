// Lesson section 9 quiz: NaN is not equal to itself, so this assert_eq! fails
// Panics with:
//   assertion `left == right` failed
//     left: NaN
//    right: NaN
// expect: panic

fn main() {
    let x = f64::NAN;
    assert_eq!(x, x);
}
