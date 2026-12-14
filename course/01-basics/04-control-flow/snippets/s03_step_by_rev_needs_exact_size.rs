// expect-error: E0277
// Lesson section 3: pitfall. `RangeInclusive<i32>: ExactSizeIterator` is not satisfied,
// so `StepBy<RangeInclusive<i32>>` is not a DoubleEndedIterator.
// `(1..11).step_by(3).rev()` works because `Range<i32>` is ExactSizeIterator.

fn main() {
    for i in (1..=10).step_by(3).rev() { print!("{i} "); }
}
