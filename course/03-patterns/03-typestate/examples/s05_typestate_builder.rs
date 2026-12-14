// Lesson section 5: Typestate builders: required fields at compile time

#![allow(dead_code)]

struct NoUrl;
struct Url(String);

struct ClientBuilder<U> {
    url: U,
    timeout_secs: u64,
    retries: u32,
}

#[derive(Debug)]
struct Client {
    url: String,
    timeout_secs: u64,
    retries: u32,
}

impl ClientBuilder<NoUrl> {
    fn new() -> Self {
        ClientBuilder { url: NoUrl, timeout_secs: 30, retries: 3 }
    }
    // Only callable once: it is not defined on ClientBuilder<Url>.
    fn url(self, url: &str) -> ClientBuilder<Url> {
        ClientBuilder { url: Url(url.to_string()), timeout_secs: self.timeout_secs, retries: self.retries }
    }
}

// Optional settings work in any state.
impl<U> ClientBuilder<U> {
    fn timeout_secs(mut self, s: u64) -> Self { self.timeout_secs = s; self }
    fn retries(mut self, n: u32) -> Self { self.retries = n; self }
}

impl ClientBuilder<Url> {
    fn build(self) -> Client {
        Client { url: self.url.0, timeout_secs: self.timeout_secs, retries: self.retries }
    }
}

fn main() {
    let c = ClientBuilder::new()
        .timeout_secs(5)       // optional, before the URL
        .url("https://example.org")
        .retries(0)            // optional, after the URL
        .build();              // no Result, no unwrap
    println!("{c:?}");
    // Client { url: "https://example.org", timeout_secs: 5, retries: 0 }
}

// expect-stdout:
// Client { url: "https://example.org", timeout_secs: 5, retries: 0 }
