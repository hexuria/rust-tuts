// Lesson section 2: Lifetimes in structs and impls (quiz)
// expect-error: E0499

struct Parser<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn next_word(&mut self) -> Option<&str> {
        let rest = &self.input[self.pos..];
        let len = rest.find(' ').unwrap_or(rest.len());
        let word = &rest[..len];
        self.pos = (self.pos + len + 1).min(self.input.len());
        Some(word)
    }
}

fn main() {
    let text = String::from("alpha beta");
    let mut p = Parser { input: &text, pos: 0 };
    let a = p.next_word().unwrap();
    let b = p.next_word().unwrap();
    println!("{a} {b}");
}
