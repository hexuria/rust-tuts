// Lesson section 8: Limits, derive macros, and a typestate preview
// expect-error: E0599

struct NoUrl;
struct HasUrl(String);
struct RequestBuilder<U> { url: U, retries: u32 }

impl RequestBuilder<NoUrl> {
    fn new() -> Self { RequestBuilder { url: NoUrl, retries: 0 } }
}
impl<U> RequestBuilder<U> {
    fn retries(mut self, n: u32) -> Self { self.retries = n; self }
}
#[derive(Debug)]
struct Request { url: String, retries: u32 }
impl RequestBuilder<HasUrl> {
    fn build(self) -> Request { Request { url: self.url.0, retries: self.retries } }
}

fn main() {
    let r = RequestBuilder::new().retries(3).build();
    println!("{r:?}");
}
