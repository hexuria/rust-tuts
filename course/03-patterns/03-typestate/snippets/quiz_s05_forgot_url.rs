// Lesson section 5: Typestate builders: required fields at compile time
// expect-error: E0599

struct NoUrl;
struct Url(String);
struct ClientBuilder<U> { url: U, timeout_secs: u64 }
struct Client { url: String, timeout_secs: u64 }

impl ClientBuilder<NoUrl> {
    fn new() -> Self { ClientBuilder { url: NoUrl, timeout_secs: 30 } }
}
impl<U> ClientBuilder<U> {
    fn timeout_secs(mut self, s: u64) -> Self { self.timeout_secs = s; self }
}
impl ClientBuilder<Url> {
    fn build(self) -> Client { Client { url: self.url.0, timeout_secs: self.timeout_secs } }
}

fn main() {
    let c = ClientBuilder::new().timeout_secs(5).build();
    println!("{} {}", c.url, c.timeout_secs);
}
