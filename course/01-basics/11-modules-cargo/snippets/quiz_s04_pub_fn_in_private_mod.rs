// Lesson section 4 quiz: a pub item inside a private module is not reachable from outside it
// expect-error: E0603

mod outer {
    mod inner {
        pub fn f() -> u32 {
            1
        }
    }

    pub fn g() -> u32 {
        inner::f()
    }
}

fn main() {
    println!("{}", outer::g());
    println!("{}", outer::inner::f());
}
