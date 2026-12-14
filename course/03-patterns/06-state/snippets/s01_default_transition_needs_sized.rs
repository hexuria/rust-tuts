// Lesson section 1: The GoF State pattern and the Book's Post
// A default transition that returns `self` needs `Self: Sized` for the
// Box<Self> -> Box<dyn State> coercion.
// expect-error: E0277

trait State {
    fn approve(self: Box<Self>) -> Box<dyn State> { self }
}
fn main() {}
