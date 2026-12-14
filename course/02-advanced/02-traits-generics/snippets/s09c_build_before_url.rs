// Lesson section 9: Exercises
// expect-error: E0599
// Exercise 3's requirement: `build()` before `url(..)` must not compile.
// (A minimal builder of the shape the hint describes.)

use std::marker::PhantomData;

struct NoUrl;
struct HasUrl;

struct RequestBuilder<State> {
    url: Option<String>,
    _state: PhantomData<State>,
}

impl RequestBuilder<NoUrl> {
    fn new() -> Self {
        RequestBuilder { url: None, _state: PhantomData }
    }
}

impl RequestBuilder<HasUrl> {
    fn build(self) -> String {
        self.url.unwrap()
    }
}

fn main() {
    let _ = RequestBuilder::new().build();
}
