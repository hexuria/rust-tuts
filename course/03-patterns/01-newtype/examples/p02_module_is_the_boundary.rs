// Primer: Mental model

mod slug {
    pub struct Slug(String);

    impl Slug {
        pub fn parse(s: &str) -> Option<Slug> {
            let ok = !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
            ok.then(|| Slug(s.to_owned()))
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }
    }

    // Not a method, not an impl: just another item in the same module.
    // It can still build a Slug without checking anything.
    pub fn unchecked_for_tests(s: &str) -> Slug {
        Slug(s.to_owned())
    }
}

fn main() {
    println!("{:?}", slug::Slug::parse("hello-world").map(|s| s.as_str().len())); // Some(11)
    println!("{}", slug::Slug::parse("Hello").is_none()); // true
    println!("{}", slug::unchecked_for_tests("Hello").as_str()); // Hello
}

// expect-stdout:
// Some(11)
// true
// Hello
