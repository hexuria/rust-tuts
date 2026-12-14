// Lesson section 2: Owned vs borrowed builders
// expect-error: E0716

struct RequestBuilder { headers: Vec<String>, retries: u32 }

impl RequestBuilder {
    fn new() -> Self { RequestBuilder { headers: Vec::new(), retries: 0 } }
    fn header(&mut self, h: &str) -> &mut Self { self.headers.push(h.to_string()); self }
    fn retries(&mut self, n: u32) -> &mut Self { self.retries = n; self }
}

fn main() {
    let b = RequestBuilder::new().header("Accept: */*");
    b.retries(3);
    println!("{} {}", b.headers.len(), b.retries);
}
