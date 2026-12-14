// Lesson section 8: Const generics, GATs, marker traits and PhantomData
// expect-error
// A const parameter may only be used standalone in a type, not in `N + 1`.

fn push<const N: usize>(a: [i32; N]) -> [i32; N + 1] {
    todo!("{a:?}")
}

fn main() {}
