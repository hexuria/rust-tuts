// Lesson section 5: returning impl Trait

pub trait Summary {
    fn summarize(&self) -> String;
}

pub struct Post {
    pub username: String,
    pub content: String,
}

impl Summary for Post {
    fn summarize(&self) -> String {
        format!("@{}: {}", self.username, self.content)
    }
}

// The caller only knows "some type that implements Summary".
fn make_post() -> impl Summary {
    Post { username: String::from("ferris"), content: String::from("hello") }
}

// Most useful for iterators, whose real type names are long.
fn evens(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).filter(|n| n % 2 == 0)
}

fn main() {
    println!("{}", make_post().summarize());         // @ferris: hello
    let v: Vec<u32> = evens(10).collect();
    println!("{v:?}");                               // [0, 2, 4, 6, 8]
}

// expect-stdout:
// @ferris: hello
// [0, 2, 4, 6, 8]
