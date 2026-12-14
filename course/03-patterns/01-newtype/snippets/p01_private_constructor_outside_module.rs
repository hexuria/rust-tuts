// Primer: Mental model
// expect-error: E0603

mod slug {
    pub struct Slug(String); // the type is public, the field is not

    impl Slug {
        pub fn parse(s: &str) -> Option<Slug> {
            let ok = !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'-');
            ok.then(|| Slug(s.to_owned()))
        }

        pub fn as_str(&self) -> &str {
            &self.0
        }
    }
}

fn main() {
    let forged = slug::Slug(String::from("NOT A SLUG")); // outside the module
    println!("{}", forged.as_str());
}
