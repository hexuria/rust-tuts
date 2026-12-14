// Lesson section 2: Lifetimes in structs and impls (quiz)

struct Parser<'a> {
    input: &'a str,
}

impl<'a> Parser<'a> {
    fn first_word(&self) -> &'a str {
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

// expect-stdout:
// hello
