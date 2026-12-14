// Lesson section 8: The limits of Drop

use std::io::{self, BufWriter, Write};

struct Broken;
impl Write for Broken {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("disk full"))
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn main() {
    {
        let mut w = BufWriter::new(Broken);
        w.write_all(b"hello").unwrap(); // only buffered, so it succeeds
        println!("buffered fine");
    } // drop tries to flush, fails, says nothing
    println!("dropped silently");

    let mut w = BufWriter::new(Broken);
    w.write_all(b"hello").unwrap();
    match w.flush() {
        Ok(()) => println!("flushed"),
        Err(e) => println!("flush error: {e}"),
    }
}

// expect-stdout:
// buffered fine
// dropped silently
// flush error: disk full
