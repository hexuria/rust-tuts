// Lesson section 3: defining a trait and implementing it for your own types

pub trait Summary {
    fn summarize(&self) -> String;
}

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

pub struct Post {
    pub username: String,
    pub content: String,
    pub reply: bool,
}

impl Summary for Post {
    fn summarize(&self) -> String {
        let kind = if self.reply { "replied" } else { "posted" };
        format!("@{} {kind}: {}", self.username, self.content)
    }
}

fn main() {
    let article = NewsArticle {
        headline: String::from("Crab wins race"),
        location: String::from("Olympia"),
        author: String::from("Ferris"),
    };
    let post = Post {
        username: String::from("rustlang"),
        content: String::from("1.97 is out"),
        reply: false,
    };
    println!("{}", article.summarize());   // Crab wins race, by Ferris (Olympia)
    println!("{}", post.summarize());      // @rustlang posted: 1.97 is out
}

// expect-stdout:
// Crab wins race, by Ferris (Olympia)
// @rustlang posted: 1.97 is out
