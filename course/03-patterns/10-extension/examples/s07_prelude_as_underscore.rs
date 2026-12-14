// Lesson section 07: Preludes: putting extension traits in scope

mod mylib {
    pub mod ext {
        pub trait StrExt {
            fn shout(&self) -> String;
        }
        impl StrExt for str {
            fn shout(&self) -> String {
                format!("{}!", self.to_uppercase())
            }
        }

        pub trait SliceExt<T> {
            fn second(&self) -> Option<&T>;
        }
        impl<T> SliceExt<T> for [T] {
            fn second(&self) -> Option<&T> {
                self.get(1)
            }
        }
    }

    pub mod prelude {
        // `as _`: methods come into scope, names do not.
        pub use super::ext::SliceExt as _;
        pub use super::ext::StrExt as _;
    }
}

use mylib::prelude::*;

fn main() {
    println!("{}", "hey".shout()); // HEY!
    println!("{:?}", [1, 2, 3].second()); // Some(2)
}

// expect-stdout:
// HEY!
// Some(2)
