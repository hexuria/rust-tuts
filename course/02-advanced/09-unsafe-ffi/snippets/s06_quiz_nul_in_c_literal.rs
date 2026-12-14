// Lesson section 6: Calling C from Rust (quiz: NUL inside a C string literal)
// expect-error

fn main() {
    let s = c"a\0b";
    let _ = s;
}
