// Lesson section 6: Disambiguation and method resolution
// expect-error: E0599

fn main() {
    let mut buf: Vec<u8> = Vec::new();
    buf.write_all(b"hi").unwrap();
}
