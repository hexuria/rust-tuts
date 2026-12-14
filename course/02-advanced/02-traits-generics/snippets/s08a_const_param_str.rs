// Lesson section 8: Const generics, GATs, marker traits and PhantomData
// expect-error
// On stable Rust a const parameter must be an integer, `bool` or `char`.

struct Tag<const NAME: &'static str>;

fn main() {}
