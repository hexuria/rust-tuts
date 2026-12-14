// Lesson section 1: The GoF State pattern and the Book's Post
// Moving the boxed state out from behind &mut self is E0507.
// expect-error: E0507

trait State {
    fn request_review(self: Box<Self>) -> Box<dyn State>;
}
struct Draft;
impl State for Draft {
    fn request_review(self: Box<Self>) -> Box<dyn State> { self }
}
struct Post { state: Box<dyn State> }
impl Post {
    fn request_review(&mut self) {
        self.state = self.state.request_review();
    }
}
fn main() {
    let mut p = Post { state: Box::new(Draft) };
    p.request_review();
}
