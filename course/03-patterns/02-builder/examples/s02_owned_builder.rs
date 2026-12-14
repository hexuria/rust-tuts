// Lesson section 2: Owned vs borrowed builders

use std::time::Duration;

#[derive(Debug)]
pub struct Request {
    url: String,
    headers: Vec<(String, String)>,
    timeout: Option<Duration>,
    retries: u32,
}

#[derive(Debug, Clone)]
pub struct RequestBuilder {
    url: String,
    headers: Vec<(String, String)>,
    timeout: Option<Duration>,
    retries: u32,
}

impl RequestBuilder {
    pub fn new(url: &str) -> Self {
        RequestBuilder { url: url.to_string(), headers: Vec::new(), timeout: None, retries: 0 }
    }
    pub fn header(mut self, k: &str, v: &str) -> Self {
        self.headers.push((k.to_string(), v.to_string()));
        self
    }
    pub fn timeout(mut self, t: Duration) -> Self {
        self.timeout = Some(t);
        self
    }
    pub fn retries(mut self, n: u32) -> Self {
        self.retries = n;
        self
    }
    pub fn build(self) -> Request {
        // fields move out: no clones
        Request { url: self.url, headers: self.headers, timeout: self.timeout, retries: self.retries }
    }
}

fn main() {
    let auth: Option<&str> = Some("Bearer abc");
    let verbose = false;

    let mut b = RequestBuilder::new("https://example.com/api")
        .header("Accept", "application/json")
        .retries(3);
    if let Some(token) = auth {
        b = b.header("Authorization", token); // reassign: the setter consumed b
    }
    if verbose {
        b = b.header("X-Debug", "1");
    }
    let req = b.timeout(Duration::from_secs(5)).build();
    println!("{} headers, retries={}, timeout={:?}", req.headers.len(), req.retries, req.timeout);

    // Loops: fold threads the builder through each iteration.
    let extra = [("X-A", "1"), ("X-B", "2")];
    let req2 = extra
        .iter()
        .fold(RequestBuilder::new("https://example.com"), |b, (k, v)| b.header(k, v))
        .build();
    println!("{:?}", req2.headers);
    println!("{}", req2.url);
}

// expect-stdout:
// 2 headers, retries=3, timeout=Some(5s)
// [("X-A", "1"), ("X-B", "2")]
// https://example.com
