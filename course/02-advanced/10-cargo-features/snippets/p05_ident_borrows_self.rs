// Primer: Before the exercises
// expect-error: E0499

struct Parser<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    // The elided output lifetime is the one of `&mut self`.
    fn word(&mut self) -> &str {
        let rest = &self.src[self.pos..];
        let len = rest.find(' ').unwrap_or(rest.len());
        let start = self.pos;
        self.pos += len + 1;
        &self.src[start..start + len]
    }
}

fn main() {
    let mut p = Parser { src: "all any", pos: 0 };
    let first = p.word(); // keeps `p` mutably borrowed...
    let second = p.word(); // ...so this second borrow is refused
    println!("{first} {second}");
}
