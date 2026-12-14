// Lesson section 4: pub(in path) must name an ancestor of the item's module
// expect-error: E0742

mod a {
    pub mod b {
        pub(in crate::x) fn f() {}
    }
}

mod x {}

fn main() {}
