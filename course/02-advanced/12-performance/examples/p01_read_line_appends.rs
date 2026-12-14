// Primer: Before the exercises

use std::io::BufRead;

fn main() -> std::io::Result<()> {
    let mut reader = "one\ntwo\n".as_bytes(); // &[u8] implements BufRead
    let mut buf = String::new();

    let n = reader.read_line(&mut buf)?;
    println!("{n} {buf:?}"); // 4 "one\n"
    let n = reader.read_line(&mut buf)?; // appends: it does not clear buf
    println!("{n} {buf:?}"); // 4 "one\ntwo\n"
    let n = reader.read_line(&mut buf)?; // 0 bytes read means end of input
    println!("{n} {buf:?}"); // 0 "one\ntwo\n"
    Ok(())
}

// expect-stdout:
// 4 "one\n"
// 4 "one\ntwo\n"
// 0 "one\ntwo\n"
