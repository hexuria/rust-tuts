// Lesson section 1: The GoF State pattern and the Book's Post
// A by-value `self` receiver cannot be called through `dyn State`.
// expect-error: E0161

trait State {
    fn next(self) -> Box<dyn State>;
}
struct Draft;
impl State for Draft {
    fn next(self) -> Box<dyn State> { Box::new(Draft) }
}
fn main() {
    let s: Box<dyn State> = Box::new(Draft);
    let _s = s.next();
}
