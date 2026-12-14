// Lesson section 1: The GoF State pattern and the Book's Post
// Quiz: a method returning Self makes the trait not dyn compatible.
// expect-error: E0038

trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
    fn duplicate(&self) -> Self;
}
struct Draft;
impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> { self }
    fn duplicate(&self) -> Self { Draft }
}
fn main() {
    let s: Box<dyn State> = Box::new(Draft);
    let _ = s.request_review();
}
