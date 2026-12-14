// Lesson section 1: Why Rust needs builders

#![allow(dead_code)]
use std::time::Duration;

struct Request {
    url: String,
    timeout: Option<Duration>,
    retries: u32,
    follow_redirects: bool,
}

impl Request {
    fn new(url: &str) -> Self {
        Self::with_all(url, None, 0, true)
    }
    fn with_timeout(url: &str, t: Duration) -> Self {
        Self::with_all(url, Some(t), 0, true)
    }
    fn with_timeout_and_retries(url: &str, t: Duration, retries: u32) -> Self {
        Self::with_all(url, Some(t), retries, true)
    }
    // with_retries, with_redirects, with_retries_and_redirects, ...
    // three optional knobs already means 2^3 = 8 combinations.
    fn with_all(url: &str, timeout: Option<Duration>, retries: u32, follow_redirects: bool) -> Self {
        Request { url: url.to_string(), timeout, retries, follow_redirects }
    }
}

fn main() {
    // What do None, 3 and false mean? You have to go and read with_all.
    let r = Request::with_all("https://example.com", None, 3, false);
    println!("{} {:?} {} {}", r.url, r.timeout, r.retries, r.follow_redirects);
}

// expect-stdout:
// https://example.com None 3 false
