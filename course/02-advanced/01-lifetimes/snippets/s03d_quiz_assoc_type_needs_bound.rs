// Lesson section 3: Outlives bounds and implied bounds (quiz)
// expect-error: E0309

trait Borrowed<'a> {
    type Out;
}

impl<'a, T> Borrowed<'a> for T {
    type Out = &'a T;
}
