// Lesson section 4: default methods, and defaults that call required methods

pub trait Summary {
    fn summarize_author(&self) -> String;          // required

    fn summarize(&self) -> String {                 // default, may call other trait methods
        format!("(Read more from {}...)", self.summarize_author())
    }
}

pub struct Post {
    pub username: String,
    pub content: String,
}

impl Summary for Post {
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
    // summarize: uses the default
}

pub struct NewsArticle {
    pub headline: String,
    pub author: String,
}

impl Summary for NewsArticle {
    fn summarize_author(&self) -> String {
        self.author.clone()
    }

    fn summarize(&self) -> String {                 // overrides the default
        format!("{}, by {}", self.headline, self.summarize_author())
    }
}

fn main() {
    let post = Post { username: String::from("ferris"), content: String::from("hi") };
    let article = NewsArticle { headline: String::from("Crab wins race"), author: String::from("Ada") };
    println!("{}", post.summarize());      // (Read more from @ferris...)
    println!("{}", article.summarize());   // Crab wins race, by Ada
    println!("{}", post.content);          // hi
}

// expect-stdout:
// (Read more from @ferris...)
// Crab wins race, by Ada
// hi
