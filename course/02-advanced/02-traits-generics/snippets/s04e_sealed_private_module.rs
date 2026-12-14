// Lesson section 4: Default methods, supertraits and sealed traits
// expect-error: E0603
// Naming the sealing trait from outside its private module.

struct Yaml;

impl sealed_lib::private::Sealed for Yaml {}

fn main() {}

// Stand-in for the library crate `sealed_lib` (see s04e_sealed_downstream_impl).
mod sealed_lib {
    mod private {
        pub trait Sealed {}
    }

    pub trait Format: private::Sealed {
        fn ext(&self) -> &'static str;
    }

    pub struct Json;
    pub struct Toml;

    impl private::Sealed for Json {}
    impl private::Sealed for Toml {}

    impl Format for Json {
        fn ext(&self) -> &'static str {
            "json"
        }
    }

    impl Format for Toml {
        fn ext(&self) -> &'static str {
            "toml"
        }
    }
}

