// Lesson section 2: Lifetimes in structs and impls

struct Parser<'a> {
    input: &'a str,
}

impl Parser<'_> {
    fn len(&self) -> usize {
        self.input.len()
    }
}

fn make(input: &str) -> Parser<'_> {
    Parser { input }
}

fn main() {
    let p = make("abc");
    assert_eq!(p.len(), 3);
}
