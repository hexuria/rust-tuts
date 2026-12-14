// Lesson section 3: your trait on a std type, and a std trait on your type

use std::fmt;

pub trait Summary {
    fn summarize(&self) -> String;
}

// Your trait, someone else's type: allowed.
impl Summary for Vec<String> {
    fn summarize(&self) -> String {
        format!("{} items, first: {}", self.len(), self.first().map_or("none", |s| s.as_str()))
    }
}

pub struct Post {
    pub username: String,
    pub content: String,
}

// Someone else's trait, your type: allowed.
impl fmt::Display for Post {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@{}: {}", self.username, self.content)
    }
}

fn main() {
    let todo = vec![String::from("write"), String::from("test")];
    println!("{}", todo.summarize());   // 2 items, first: write

    let post = Post { username: String::from("ferris"), content: String::from("hi") };
    println!("{post}");                 // @ferris: hi
}

// expect-stdout:
// 2 items, first: write
// @ferris: hi
