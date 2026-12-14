// Lesson section 5: Typestate builders: required fields at compile time
// expect-error: E0599

struct NoUrl;
struct Url(String);
struct ClientBuilder<U> { url: U }

impl ClientBuilder<NoUrl> {
    fn new() -> Self { ClientBuilder { url: NoUrl } }
    fn url(self, url: &str) -> ClientBuilder<Url> { ClientBuilder { url: Url(url.into()) } }
}
impl ClientBuilder<Url> {
    fn build(self) -> String { self.url.0 }
}

fn main() {
    let u = ClientBuilder::new().url("http://a").url("http://b").build();
    println!("{u}");
}
