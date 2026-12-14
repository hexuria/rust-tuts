// Lesson section 5 quiz: two `impl Trait` arguments may be two different types

pub trait Summary {
    fn summarize(&self) -> String;
}

struct Post;
struct NewsArticle;

impl Summary for Post {
    fn summarize(&self) -> String { String::from("post") }
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String { String::from("article") }
}

fn both(a: &impl Summary, b: &impl Summary) -> String {
    format!("{} + {}", a.summarize(), b.summarize())
}

fn main() {
    println!("{}", both(&Post, &NewsArticle));   // post + article
}

// expect-stdout:
// post + article
