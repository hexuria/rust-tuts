// Lesson section 07: Preludes: putting extension traits in scope (quiz)
// expect-error: E0599

mod a {
    pub mod prelude {
        pub use super::Ext;
    }
    pub trait Ext {
        fn alpha(&self) -> &'static str {
            "alpha"
        }
    }
    impl Ext for str {}
}

mod b {
    pub mod prelude {
        pub use super::Ext;
    }
    pub trait Ext {
        fn beta(&self) -> &'static str {
            "beta"
        }
    }
    impl Ext for str {}
}

use a::prelude::*;
use b::prelude::*;

fn main() {
    println!("{} {}", "x".alpha(), "x".beta());
}
