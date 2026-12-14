// Lesson section 8: Const generics, GATs, marker traits and PhantomData
// expect-error: E0277
// `[None; N]` copies `None`, which needs `Option<String>: Copy`;
// rustc suggests `[const { None }; N]`.

fn empty<const N: usize>() -> [Option<String>; N] {
    [None; N]
}

fn main() {
    let a: [Option<String>; 2] = empty();
    println!("{}", a.len());
}
