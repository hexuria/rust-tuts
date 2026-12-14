// expect-error: E0204
// Lesson section 3: quiz. rustc: the trait `Copy` cannot be implemented for this type

#[derive(Clone, Copy)]
struct Person { name: String }
