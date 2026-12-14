// Lesson section 1: Box: an owning pointer with one special power
// expect-error: E0072

enum List {
    Cons(i32, List),
    Nil,
}
fn main() {}
