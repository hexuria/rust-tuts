// Lesson section 8: Limits, derive macros, and a typestate preview

#![allow(dead_code)]
struct NoUrl;
struct HasUrl(String);

struct RequestBuilder<U> {
    url: U,
    retries: u32,
}

impl RequestBuilder<NoUrl> {
    fn new() -> Self {
        RequestBuilder { url: NoUrl, retries: 0 }
    }
    // Setting the URL changes the builder's type.
    fn url(self, u: impl Into<String>) -> RequestBuilder<HasUrl> {
        RequestBuilder { url: HasUrl(u.into()), retries: self.retries }
    }
}

// Optional setters work in every state.
impl<U> RequestBuilder<U> {
    fn retries(mut self, n: u32) -> Self {
        self.retries = n;
        self
    }
}

#[derive(Debug)]
struct Request { url: String, retries: u32 }

// build exists only once the URL is known: no Result needed.
impl RequestBuilder<HasUrl> {
    fn build(self) -> Request {
        Request { url: self.url.0, retries: self.retries }
    }
}

fn main() {
    let r = RequestBuilder::new().retries(3).url("https://example.com").build();
    println!("{r:?}");
}

// expect-stdout:
// Request { url: "https://example.com", retries: 3 }
