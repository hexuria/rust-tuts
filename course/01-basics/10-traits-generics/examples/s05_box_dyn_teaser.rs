// Lesson section 5: a first look at Box<dyn Trait> for mixed collections

pub trait Summary {
    fn summarize(&self) -> String;
}

struct Post {
    username: String,
}

struct NewsArticle {
    headline: String,
}

impl Summary for Post {
    fn summarize(&self) -> String {
        format!("@{}", self.username)
    }
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        self.headline.clone()
    }
}

fn make(switch: bool) -> Box<dyn Summary> {
    if switch {
        Box::new(Post { username: String::from("ferris") })
    } else {
        Box::new(NewsArticle { headline: String::from("Crab wins race") })
    }
}

fn main() {
    let feed: Vec<Box<dyn Summary>> = vec![
        Box::new(Post { username: String::from("rustlang") }),
        Box::new(NewsArticle { headline: String::from("1.97 released") }),
        make(true),
        make(false),
    ];
    for item in &feed {
        println!("{}", item.summarize());
    }
}

// expect-stdout:
// @rustlang
// 1.97 released
// @ferris
// Crab wins race
