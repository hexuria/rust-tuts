// Lesson section 2: Lifetimes in structs and impls (quiz)
// expect-error: E0515
// The quiz program with the elided `fn first_word(&self) -> &str`: now the
// result borrows the local parser `p`.

struct Parser<'a> {
    input: &'a str,
}

impl<'a> Parser<'a> {
    fn first_word(&self) -> &str {
        self.input.split(' ').next().unwrap_or("")
    }
}

fn first_of(text: &str) -> &str {
    let p = Parser { input: text };
    p.first_word()
}

fn main() {
    let s = String::from("hello world");
    println!("{}", first_of(&s));
}
