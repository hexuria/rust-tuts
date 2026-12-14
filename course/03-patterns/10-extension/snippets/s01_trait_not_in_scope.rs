// Lesson section 01: Extension traits: the trait must be in scope
// expect-error: E0599

mod text {
    pub trait StrExt {
        fn shout(&self) -> String;
    }

    impl StrExt for str {
        fn shout(&self) -> String {
            format!("{}!", self.to_uppercase())
        }
    }
}

fn main() {
    println!("{}", "hi".shout());
}
