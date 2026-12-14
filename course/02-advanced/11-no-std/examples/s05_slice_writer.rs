// Lesson section 5: formatting without allocation
// core::fmt::Write into a borrowed byte buffer: write! works, no heap involved.
use core::fmt::{self, Write};

struct SliceWriter<'a> {
    buf: &'a mut [u8],
    len: usize,
}

impl<'a> SliceWriter<'a> {
    fn new(buf: &'a mut [u8]) -> Self {
        SliceWriter { buf, len: 0 }
    }

    fn as_str(&self) -> &str {
        // Only whole &str chunks are copied in, so the bytes are valid UTF-8.
        core::str::from_utf8(&self.buf[..self.len]).unwrap()
    }
}

impl Write for SliceWriter<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.len + s.len();
        if end > self.buf.len() {
            return Err(fmt::Error); // all or nothing for each chunk
        }
        self.buf[self.len..end].copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

fn main() {
    let mut storage = [0u8; 32];
    let mut w = SliceWriter::new(&mut storage);
    let (sensor, celsius) = ("t1", 21.5);
    write!(w, "{sensor}: {celsius:.1}C").unwrap();
    println!("{} ({} bytes)", w.as_str(), w.len);

    let mut tiny = [0u8; 4];
    let mut w = SliceWriter::new(&mut tiny);
    println!("{:?}", write!(w, "{sensor}: {celsius:.1}C"));
}

// expect-stdout:
// t1: 21.5C (9 bytes)
// Err(Error)
