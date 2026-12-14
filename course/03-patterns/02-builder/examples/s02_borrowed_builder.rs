// Lesson section 2: Owned vs borrowed builders

use std::time::Duration;

#[derive(Debug)]
pub struct Request {
    url: String,
    headers: Vec<(String, String)>,
    timeout: Option<Duration>,
}

pub struct RequestBuilder {
    url: String,
    headers: Vec<(String, String)>,
    timeout: Option<Duration>,
}

impl RequestBuilder {
    pub fn new(url: &str) -> Self {
        RequestBuilder { url: url.to_string(), headers: Vec::new(), timeout: None }
    }
    pub fn header(&mut self, k: &str, v: &str) -> &mut Self {
        self.headers.push((k.to_string(), v.to_string()));
        self
    }
    pub fn timeout(&mut self, t: Duration) -> &mut Self {
        self.timeout = Some(t);
        self
    }
    // Only &self is available, so every field is cloned.
    pub fn build(&self) -> Request {
        Request { url: self.url.clone(), headers: self.headers.clone(), timeout: self.timeout }
    }
}

fn main() {
    // One expression: fine, the temporary lives until the end of the statement.
    let quick = RequestBuilder::new("https://a.example").header("Accept", "*/*").build();
    println!("{:?}", quick.headers);

    // Conditional and loop configuration: no reassignment needed.
    let auth = Some("Bearer abc");
    let mut b = RequestBuilder::new("https://b.example");
    if let Some(t) = auth {
        b.header("Authorization", t);
    }
    for (k, v) in [("X-A", "1"), ("X-B", "2")] {
        b.header(k, v);
    }
    let first = b.build();
    let second = b.timeout(Duration::from_millis(250)).build(); // reuse the builder
    println!("{} {:?}", first.headers.len(), first.timeout);
    println!("{} {:?} {}", second.headers.len(), second.timeout, second.url);
}

// expect-stdout:
// [("Accept", "*/*")]
// 3 None
// 3 Some(250ms) https://b.example
