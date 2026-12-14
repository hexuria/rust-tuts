// Overview section 1: Lifetimes in depth (quiz)
// expect-error: E0597
// The Parser from the section with the return lifetime elided: the word now
// borrows from `p` (through `&mut self`), and `p` dies before `first` is used.

struct Parser<'a> { input: &'a str, pos: usize }

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self { Parser { input, pos: 0 } }

    fn next_word(&mut self) -> Option<&str> {
        let rest = self.input[self.pos..].trim_start();
        if rest.is_empty() { return None; }
        let start = self.input.len() - rest.len();
        let end = rest.find(' ').map_or(self.input.len(), |i| start + i);
        self.pos = end;
        Some(&self.input[start..end])
    }
}

fn main() {
    let text = String::from("hello brave world");
    let first;
    {
        let mut p = Parser::new(&text);
        first = p.next_word().unwrap();
    }
    println!("{first}");
}
