// Lesson section 05: Sealed traits: usable, not implementable (quiz)
// expect-error: E0603

mod formats {
    mod private {
        pub trait Sealed {}
    }
    pub trait Format: private::Sealed {}
}

struct Yaml;

impl formats::private::Sealed for Yaml {}
impl formats::Format for Yaml {}

fn main() {}
