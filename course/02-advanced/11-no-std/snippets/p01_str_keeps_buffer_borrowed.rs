// Primer: Before the exercises
// expect-error: E0502

// The &str is carved out of `buf`, so it keeps `buf` (mutably) borrowed.
fn fill(buf: &mut [u8]) -> &str {
    buf[0] = b'7';
    core::str::from_utf8(&buf[..1]).unwrap()
}

fn main() {
    let mut buf = [0u8; 4];
    let s = fill(&mut buf);
    println!("{}", buf[1]); // reading buf while `s` is alive
    println!("{s}");
}
