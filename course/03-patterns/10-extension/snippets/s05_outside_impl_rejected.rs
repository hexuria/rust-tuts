// Lesson section 05: Sealed traits: usable, not implementable
// expect-error: E0277

mod formats {
    mod private {
        pub trait Sealed {}
    }
    pub trait Format: private::Sealed {
        fn extension(&self) -> &'static str;
    }
    pub struct Json;
    impl private::Sealed for Json {}
    impl Format for Json {
        fn extension(&self) -> &'static str {
            "json"
        }
    }
}

struct Yaml;

impl formats::Format for Yaml {
    fn extension(&self) -> &'static str {
        "yaml"
    }
}

fn main() {}
