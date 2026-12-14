// Lesson section 8: Costs and limits

struct Request<const AUTHED: bool> {
    path: String,
    token: Option<String>,
}

impl Request<false> {
    fn new(path: &str) -> Self { Request { path: path.into(), token: None } }
    fn auth(self, token: &str) -> Request<true> {
        Request { path: self.path, token: Some(token.into()) }
    }
}

impl Request<true> {
    fn send_private(&self) -> String {
        format!("GET {} (token {})", self.path, self.token.as_deref().unwrap_or("?"))
    }
}

impl<const AUTHED: bool> Request<AUTHED> {
    fn send_public(&self) -> String {
        format!("GET {} (authed: {AUTHED})", self.path)
    }
}

fn main() {
    let r = Request::new("/status");
    println!("{}", r.send_public());   // GET /status (authed: false)
    let r = r.auth("s3cret");
    println!("{}", r.send_public());   // GET /status (authed: true)
    println!("{}", r.send_private());  // GET /status (token s3cret)
}

// expect-stdout:
// GET /status (authed: false)
// GET /status (authed: true)
// GET /status (token s3cret)
