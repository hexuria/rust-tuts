// Lesson section 5: Hygiene, scoping and export

#[macro_use]
mod macros {
    macro_rules! hello { () => { "hello" }; }
}
mod later {
    pub fn f() -> &'static str { hello!() }
}
mod util {
    macro_rules! twice { ($e:expr) => { $e * 2 }; }
    pub(crate) use twice;
}
mod other {
    pub fn f() -> i32 { crate::util::twice!(21) }
}
fn main() {
    assert_eq!(later::f(), "hello");
    assert_eq!(other::f(), 42);
}
