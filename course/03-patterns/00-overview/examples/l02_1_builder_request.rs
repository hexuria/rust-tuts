// Overview lesson 2: Builder

#[derive(Debug)]
struct Request { url: String, method: String, timeout_secs: u64 }
struct RequestBuilder { url: String, method: Option<String>, timeout_secs: Option<u64> }

impl Request {
    fn builder(url: impl Into<String>) -> RequestBuilder {
        RequestBuilder { url: url.into(), method: None, timeout_secs: None }
    }
}

impl RequestBuilder {
    fn method(mut self, m: &str) -> Self { self.method = Some(m.into()); self }
    fn timeout(mut self, secs: u64) -> Self { self.timeout_secs = Some(secs); self }
    fn build(self) -> Request {
        Request {
            url: self.url,
            method: self.method.unwrap_or_else(|| "GET".into()),
            timeout_secs: self.timeout_secs.unwrap_or(30),
        }
    }
}

fn main() {
    let a = Request::builder("https://example.com").build();
    let b = Request::builder("https://example.com/api").method("POST").timeout(5).build();
    println!("{} {} {}s", a.method, a.url, a.timeout_secs); // GET https://example.com 30s
    println!("{} {} {}s", b.method, b.url, b.timeout_secs); // POST https://example.com/api 5s
}

// expect-stdout:
// GET https://example.com 30s
// POST https://example.com/api 5s
