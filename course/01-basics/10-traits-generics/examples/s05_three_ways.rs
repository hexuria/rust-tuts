// Lesson section 5: trait bounds three ways, and several bounds with +

use std::fmt::{Debug, Display};

pub trait Summary {
    fn summarize(&self) -> String;
}

pub struct Post {
    pub username: String,
}

impl Summary for Post {
    fn summarize(&self) -> String {
        format!("@{}", self.username)
    }
}

// 1. impl Trait in argument position: short, reads like "anything that is a Summary"
pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

// 2. A named type parameter with an inline bound: same meaning as 1
pub fn notify_generic<T: Summary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}

// 3. A where clause: same meaning again, easier to read when bounds pile up
pub fn notify_where<T>(item: &T)
where
    T: Summary,
{
    println!("Breaking news! {}", item.summarize());
}

// Several bounds with +, inline and in a where clause
fn show_twice<T: Display + Clone>(value: &T) -> String {
    let copy = value.clone();
    format!("{value} {copy}")
}

fn describe<T, U>(t: &T, u: &U) -> String
where
    T: Display + Clone,
    U: Clone + Debug,
{
    format!("{t} and {u:?}")
}

fn main() {
    let post = Post { username: String::from("ferris") };
    notify(&post);                               // Breaking news! @ferris
    notify_generic(&post);                       // Breaking news! @ferris
    notify_where(&post);                         // Breaking news! @ferris
    println!("{}", show_twice(&7));              // 7 7
    println!("{}", describe(&"hi", &vec![1, 2])); // hi and [1, 2]
}

// expect-stdout:
// Breaking news! @ferris
// Breaking news! @ferris
// Breaking news! @ferris
// 7 7
// hi and [1, 2]
