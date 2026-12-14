// Lesson section 01: Extension traits: the trait must be in scope (quiz)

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

use text::StrExt as _;

fn main() {
    println!("{}", "quiet".shout());
}

// expect-stdout:
// QUIET!
