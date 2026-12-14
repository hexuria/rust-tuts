// Primer: Before the exercises
use std::fmt::Display;

// An extension trait: a provided method plus a blanket impl
trait Joined: Iterator + Sized {
    fn joined(self, sep: &str) -> String
    where
        Self::Item: Display,
    {
        assert!(!sep.is_empty(), "sep must not be empty"); // runs at the call
        let parts: Vec<String> = self.map(|x| x.to_string()).collect();
        parts.join(sep)
    }
}

impl<I: Iterator> Joined for I {}

fn main() {
    println!("{}", (1..4).joined(", ")); // 1, 2, 3
    println!("{}", "abc".chars().joined("-")); // a-b-c
}

// expect-stdout:
// 1, 2, 3
// a-b-c
