// Primer: Before the exercises

struct Parser<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    // Same body; the result now borrows the input, not the parser.
    fn word(&mut self) -> &'a str {
        let rest = &self.src[self.pos..];
        let len = rest.find(' ').unwrap_or(rest.len());
        let start = self.pos;
        self.pos = (self.pos + len + 1).min(self.src.len());
        &self.src[start..start + len]
    }
}

fn main() {
    let mut p = Parser { src: "all any", pos: 0 };
    let first = p.word();
    let second = p.word();
    println!("{first} {second}"); // all any
}

// expect-stdout:
// all any
