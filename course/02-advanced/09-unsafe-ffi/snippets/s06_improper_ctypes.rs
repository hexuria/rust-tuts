// Lesson section 6: Calling C from Rust (`str` and `String` are not FFI-safe)
// expect-warning: which is not FFI-safe
// rustc warns twice: `improper_ctypes` for the extern block and
// `improper_ctypes_definitions` for the exported function.

unsafe extern "C" {
    fn takes_str(s: &str);
}

pub extern "C" fn gives_string() -> String {
    String::from("not for C")
}

fn main() {
    let _ = gives_string;
    let _ = takes_str;
}
