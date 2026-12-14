// Lesson section 02: Designing error enums
// expect-error: E0004

use std::io::ErrorKind;

fn describe(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::NotFound => "missing",
        ErrorKind::PermissionDenied => "forbidden",
    }
}

fn main() {
    println!("{}", describe(ErrorKind::NotFound));
}
