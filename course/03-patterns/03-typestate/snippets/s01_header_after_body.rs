// Lesson section 1: The idea: the state is the type
// expect-error: E0599

struct Headers { out: String }
struct Body { out: String }

impl Headers {
    fn header(mut self, k: &str, v: &str) -> Headers {
        self.out.push_str(&format!("{k}: {v}\r\n"));
        self
    }
    fn body(mut self, b: &str) -> Body {
        self.out.push_str(b);
        Body { out: self.out }
    }
}

fn main() {
    let h = Headers { out: String::new() };
    let b = h.body("hi").header("X-Late", "1");
    println!("{}", b.out);
}
