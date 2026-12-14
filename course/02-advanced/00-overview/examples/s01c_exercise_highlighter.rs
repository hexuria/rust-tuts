// Overview section 1: Lifetimes in depth (exercise solution)

struct Highlighter<'a> { text: &'a str }
impl<'a> Highlighter<'a> {
    fn first_line(&self) -> &'a str {
        self.text.lines().next().unwrap_or("")
    }
}
fn main() {
    let doc = String::from("title\nbody");
    let line = Highlighter { text: &doc }.first_line(); // the Highlighter is a temporary
    assert_eq!(line, "title");
    println!("ok");
}

// expect-stdout:
// ok
