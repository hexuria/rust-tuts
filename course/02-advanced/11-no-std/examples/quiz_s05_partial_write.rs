// Lesson section 5 quiz: what is left in the buffer after a failed write!?
use core::fmt::{self, Write};

struct SliceWriter<'a> {
    buf: &'a mut [u8],
    len: usize,
}

impl Write for SliceWriter<'_> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let end = self.len + s.len();
        if end > self.buf.len() {
            return Err(fmt::Error);
        }
        self.buf[self.len..end].copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

fn main() {
    let mut storage = [0u8; 8];
    let mut w = SliceWriter { buf: &mut storage, len: 0 };
    let n = 1234;
    let result = write!(w, "temp={n}C");
    let text = core::str::from_utf8(&w.buf[..w.len]).unwrap();
    println!("{result:?} {text:?}");
}

// expect-stdout:
// Err(Error) "temp="
