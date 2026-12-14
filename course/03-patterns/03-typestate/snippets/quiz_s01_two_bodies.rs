// Lesson section 1: The idea: the state is the type
// expect-error: E0382

struct Headers { out: String }
struct Body { out: String }

impl Headers {
    fn body(mut self, b: &str) -> Body {
        self.out.push_str(b);
        Body { out: self.out }
    }
}

fn main() {
    let h = Headers { out: String::new() };
    let first = h.body("one");
    let second = h.body("two");
    println!("{} {}", first.out, second.out);
}
