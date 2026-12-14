// Lesson section 5: `-> impl Trait` is still one concrete type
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

fn make(switch: bool) -> impl Summary {
    if switch {
        Post
    } else {
        NewsArticle                // error[E0308]: `if` and `else` have incompatible types
    }
}

fn main() {
    println!("{}", make(true).summarize());
}
