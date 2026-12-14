// Lesson section 4: Default methods, supertraits and sealed traits

use sealed_lib::{Format, Json};

fn ext_of<F: Format>(f: &F) -> &'static str {
    f.ext()
}

fn main() {
    println!("{}", ext_of(&Json)); // json
}

// Stand-in for the library crate `sealed_lib` (the code of s04c_sealed_trait_lib):
// outside this module, `sealed_lib::private` is not accessible, just as it is
// not from another crate.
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


// expect-stdout:
// json
