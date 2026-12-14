// Lesson section 1: The idea: the state is the type

struct Start { out: String }
struct Headers { out: String }
struct Body { out: String }

impl Start {
    fn new() -> Self { Start { out: String::new() } }

    // Consumes the Start value, returns a Headers value.
    fn status(mut self, code: u16) -> Headers {
        self.out.push_str(&format!("HTTP/1.1 {code}\r\n"));
        Headers { out: self.out }
    }
}

impl Headers {
    fn header(mut self, k: &str, v: &str) -> Headers {
        self.out.push_str(&format!("{k}: {v}\r\n"));
        self
    }

    fn body(mut self, b: &str) -> Body {
        self.out.push_str("\r\n");
        self.out.push_str(b);
        Body { out: self.out }
    }
}

impl Body {
    fn finish(self) -> String { self.out }
}

fn main() {
    let raw = Start::new()
        .status(200)
        .header("Content-Type", "text/plain")
        .body("hi")
        .finish();
    println!("{raw:?}"); // "HTTP/1.1 200\r\nContent-Type: text/plain\r\n\r\nhi"
}

// expect-stdout:
// "HTTP/1.1 200\r\nContent-Type: text/plain\r\n\r\nhi"
