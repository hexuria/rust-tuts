// Lesson section 2: Owned vs borrowed builders

#![allow(dead_code)]
#[derive(Debug)]
struct Request { headers: Vec<String>, retries: u32 }
struct RequestBuilder { headers: Vec<String>, retries: u32 }

impl RequestBuilder {
    fn new() -> Self { RequestBuilder { headers: Vec::new(), retries: 0 } }
    fn header(&mut self, h: &str) -> &mut Self { self.headers.push(h.to_string()); self }
    fn retries(&mut self, n: u32) -> &mut Self { self.retries = n; self }
    fn build(&self) -> Request { Request { headers: self.headers.clone(), retries: self.retries } }
}

fn main() {
    let r = RequestBuilder::new().header("Accept: */*").retries(3).build();
    println!("{r:?}");
}

// expect-stdout:
// Request { headers: ["Accept: */*"], retries: 3 }
