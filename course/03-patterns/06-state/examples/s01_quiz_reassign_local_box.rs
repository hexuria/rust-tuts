// Lesson section 1: The GoF State pattern and the Book's Post
// Quiz: moving out of a local and reassigning it is fine.

trait State {
    fn approve(self: Box<Self>) -> Box<dyn State>;
    fn name(&self) -> &'static str;
}
struct Draft;
struct Pending;
struct Published;
impl State for Draft {
    fn approve(self: Box<Self>) -> Box<dyn State> { self }
    fn name(&self) -> &'static str { "draft" }
}
impl State for Pending {
    fn approve(self: Box<Self>) -> Box<dyn State> { Box::new(Published) }
    fn name(&self) -> &'static str { "pending" }
}
impl State for Published {
    fn approve(self: Box<Self>) -> Box<dyn State> { self }
    fn name(&self) -> &'static str { "published" }
}
fn main() {
    let mut s: Box<dyn State> = Box::new(Draft);
    for _ in 0..3 {
        s = s.approve();
    }
    print!("{} ", s.name());
    s = Box::new(Pending);
    s = s.approve();
    s = s.approve();
    println!("{}", s.name());
}

// expect-stdout:
// draft published
