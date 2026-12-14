// Overview section 1: Lifetimes in depth

struct Parser<'a> { input: &'a str, pos: usize }

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self { Parser { input, pos: 0 } }

    // The word borrows from the input text, not from the parser.
    fn next_word(&mut self) -> Option<&'a str> {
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
    }                       // p is dropped here
    println!("{first}");    // hello
}

// expect-stdout:
// hello
