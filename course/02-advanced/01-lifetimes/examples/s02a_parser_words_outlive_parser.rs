// Lesson section 2: Lifetimes in structs and impls

struct Parser<'a> {
    input: &'a str,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Parser { input, pos: 0 }
    }

    // Tied to the input, not to the borrow of self.
    fn next_word(&mut self) -> Option<&'a str> {
        let rest = &self.input[self.pos..];
        let rest_trim = rest.trim_start();
        if rest_trim.is_empty() {
            return None;
        }
        let start = self.pos + (rest.len() - rest_trim.len());
        let len = rest_trim.find(' ').unwrap_or(rest_trim.len());
        self.pos = start + len;
        Some(&self.input[start..start + len])
    }
}

fn main() {
    let text = String::from("alpha beta gamma");
    let (a, b);
    {
        let mut p = Parser::new(&text);
        a = p.next_word().unwrap();
        b = p.next_word().unwrap(); // a is still alive here
    } // p is dropped; a and b borrow text, not p
    println!("{a} {b}");
}

// expect-stdout:
// alpha beta
