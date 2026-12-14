// expect-error: E0308
// Lesson section 6: Built-in macros worth knowing

macro_rules! bits {
    (8) => { u8 };
    (16) => { u16 };
    ($other:literal) => { compile_error!(concat!("unsupported width: ", stringify!($other))) };
}
fn main() {
    let _a: bits!(8) = 1;
    let _b: bits!(12) = 1;
}
