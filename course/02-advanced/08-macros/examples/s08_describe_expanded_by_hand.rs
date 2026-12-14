// Lesson section 8: Derive macros, and choosing the right tool
// Roughly what #[derive(Describe)] generates for Wrapper<T>, written by hand.

struct Wrapper<T> {
    inner: T,
}

impl<T> Wrapper<T> where T: ::std::fmt::Debug {
    pub fn describe(&self) -> ::std::string::String {
        let parts: ::std::vec::Vec<::std::string::String> =
            ::std::vec![format!("{}: {:?}", "inner", self.inner)];
        format!("{} {{ {} }}", "Wrapper", parts.join(", "))
    }
}

fn main() {
    let w = Wrapper { inner: "s" };
    assert_eq!(w.describe(), "Wrapper { inner: \"s\" }");
    println!("{}", w.describe());
}

// expect-stdout:
// Wrapper { inner: "s" }
