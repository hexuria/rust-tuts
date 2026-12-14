// expect-error: E0277
// Lesson section 3: quiz option A. `&mut i32` is not Copy.

fn assert_copy<T: Copy>(_: &T) {}

fn main() {
    let mut n = 5;
    let r: &mut i32 = &mut n;
    assert_copy(&r);
}
