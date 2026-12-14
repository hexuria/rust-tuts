// expect-error: E0277
// Lesson section 3: quiz option C. rustc: the trait bound `String: Copy` is not satisfied
// (note: required for `[String; 2]` to implement `Copy`)

fn assert_copy<T: Copy>(_: &T) {}

fn main() {
    let x: [String; 2] = Default::default();
    assert_copy(&x);
}
