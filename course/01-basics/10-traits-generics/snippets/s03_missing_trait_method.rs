// Lesson section 3: an impl must provide every method that has no default
// expect-error: E0046

pub trait Summary {
    fn summarize(&self) -> String;
}

pub struct Post {
    pub username: String,
}

impl Summary for Post {}           // error[E0046]: not all trait items implemented, missing: `summarize`

fn main() {
    let p = Post { username: String::from("ferris") };
    println!("{}", p.username);
}
