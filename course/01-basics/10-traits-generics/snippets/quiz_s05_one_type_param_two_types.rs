// Lesson section 5 quiz: one type parameter T means one type for both arguments
// expect-error: E0308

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

fn both<T: Summary>(a: &T, b: &T) -> String {
    format!("{} + {}", a.summarize(), b.summarize())
}

fn main() {
    println!("{}", both(&Post, &NewsArticle));   // error[E0308]: mismatched types
}
