// expect-error: E0308
// Lesson section 6: Built-in macros worth knowing

#[cfg(any())]
fn never_compiled() -> i32 { this_does_not_exist() }
fn main() {
    if cfg!(any()) {
        let _: i32 = "not a number";
    }
}
