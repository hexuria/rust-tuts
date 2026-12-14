// Lesson section 7: Real-world uses, must_use and Drop
// expect-warning: unused return value of `Post::<Draft>::submit` that must be used

use std::marker::PhantomData;

struct Draft;
struct Review;
struct Post<S> { body: String, _s: PhantomData<S> }

impl Post<Draft> {
    #[must_use = "submitting returns the post in its new state"]
    fn submit(self) -> Post<Review> { Post { body: self.body, _s: PhantomData } }
}

fn main() {
    let p: Post<Draft> = Post { body: "a".into(), _s: PhantomData };
    p.submit(); // the reviewed post is dropped on the spot
}
