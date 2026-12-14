// Lesson section 3: Required vs optional fields, and validation

use std::time::Duration;

#[derive(Default)]
struct RequestBuilder { url: String, timeout: Option<Duration>, retries: Option<u32> }

impl RequestBuilder {
    fn new(url: &str) -> Self { RequestBuilder { url: url.into(), ..Default::default() } }
    fn timeout(mut self, t: Duration) -> Self { self.timeout = Some(t); self }
    fn retries(mut self, n: u32) -> Self { self.retries = Some(n); self }
    fn build(self) -> Result<(String, Duration, u32), &'static str> {
        if self.retries.is_some_and(|n| n > 0) && self.timeout.is_none() {
            return Err("retries need an explicit timeout");
        }
        Ok((self.url, self.timeout.unwrap_or(Duration::from_secs(30)), self.retries.unwrap_or(0)))
    }
}

fn main() {
    let a = RequestBuilder::new("https://a").retries(0).build();
    let b = RequestBuilder::new("https://b").retries(1).timeout(Duration::from_secs(2)).retries(0).build();
    println!("{a:?}");
    println!("{b:?}");
}

// expect-stdout:
// Ok(("https://a", 30s, 0))
// Ok(("https://b", 2s, 0))
