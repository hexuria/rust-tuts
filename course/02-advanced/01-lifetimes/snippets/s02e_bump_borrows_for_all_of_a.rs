// Lesson section 2: Lifetimes in structs and impls
// expect-error: E0499
// Pitfall: `&'a mut self` inside `impl<'a> Parser<'a>` borrows the parser for all of 'a.

struct Parser<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn bump(&'a mut self) {
        self.pos += 1;
    }
}

fn main() {
    let text = String::from("ab");
    let mut p = Parser { input: &text, pos: 0 };
    p.bump();
    p.bump();
}
