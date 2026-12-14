// Lesson section 8: Const generics, GATs, marker traits and PhantomData (quiz)
// expect-error: E0392

struct Id<T> {
    raw: u32,
}
