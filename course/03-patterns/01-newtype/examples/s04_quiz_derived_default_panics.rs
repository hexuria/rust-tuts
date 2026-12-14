// Lesson section 4: Invariants: parse, don't validate
// expect: panic

#![allow(dead_code)]
mod text {
    #[derive(Debug, Default)]
    pub struct NonEmptyString(String);

    impl NonEmptyString {
        pub fn new(s: String) -> Option<Self> {
            if s.is_empty() { None } else { Some(Self(s)) }
        }
        pub fn first_char(&self) -> char {
            self.0.chars().next().expect("non-empty by construction")
        }
    }
}

fn main() {
    let s = text::NonEmptyString::default();
    println!("{}", s.first_char());
}
