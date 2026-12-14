// Lesson section 3: Required vs optional fields, and validation

use std::fmt;
use std::time::Duration;

#[derive(Debug)]
pub struct Request {
    url: String,
    timeout: Duration,
    retries: u32,
}

#[derive(Debug, PartialEq)]
pub enum BuildError {
    MissingScheme(String),
    RetriesWithoutTimeout,
    ZeroTimeout,
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuildError::MissingScheme(u) => write!(f, "url {u:?} must start with http:// or https://"),
            BuildError::RetriesWithoutTimeout => write!(f, "retries need an explicit timeout"),
            BuildError::ZeroTimeout => write!(f, "timeout must be non-zero"),
        }
    }
}

impl std::error::Error for BuildError {}

#[derive(Debug, Default)]
pub struct RequestBuilder {
    url: String,
    timeout: Option<Duration>, // None = "not set", not "zero"
    retries: Option<u32>,
}

impl RequestBuilder {
    pub fn new(url: impl Into<String>) -> Self {
        RequestBuilder { url: url.into(), ..Default::default() }
    }
    pub fn timeout(mut self, t: Duration) -> Self {
        self.timeout = Some(t);
        self
    }
    pub fn retries(mut self, n: u32) -> Self {
        self.retries = Some(n);
        self
    }
    pub fn build(self) -> Result<Request, BuildError> {
        if !(self.url.starts_with("http://") || self.url.starts_with("https://")) {
            return Err(BuildError::MissingScheme(self.url));
        }
        if self.timeout == Some(Duration::ZERO) {
            return Err(BuildError::ZeroTimeout);
        }
        if self.retries.is_some_and(|n| n > 0) && self.timeout.is_none() {
            return Err(BuildError::RetriesWithoutTimeout);
        }
        Ok(Request {
            url: self.url,
            timeout: self.timeout.unwrap_or(Duration::from_secs(30)),
            retries: self.retries.unwrap_or(0),
        })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ok = RequestBuilder::new("https://example.com").retries(2).timeout(Duration::from_secs(1)).build()?;
    println!("{} {:?} {}", ok.url, ok.timeout, ok.retries);

    let defaults = RequestBuilder::new("http://localhost").build()?;
    println!("{:?} {}", defaults.timeout, defaults.retries);

    for bad in [
        RequestBuilder::new("example.com"),
        RequestBuilder::new("https://x").retries(3),
        RequestBuilder::new("https://x").timeout(Duration::ZERO),
    ] {
        match bad.build() {
            Ok(r) => println!("unexpected: {r:?}"),
            Err(e) => println!("error: {e}"),
        }
    }
    Ok(())
}

// expect-stdout:
// https://example.com 1s 2
// 30s 0
// error: url "example.com" must start with http:// or https://
// error: retries need an explicit timeout
// error: timeout must be non-zero
