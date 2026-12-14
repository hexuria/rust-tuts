// Lesson section 5: how write! talks to a fmt::Write implementation
// write! makes one write_str call per piece; rustc folds literal arguments into the template.
use core::fmt::{self, Write};

struct Log;

impl Write for Log {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        println!("write_str({s:?})");
        Ok(())
    }
}

fn main() {
    let n = 1234;
    write!(Log, "temp={n}C").unwrap();
    println!("--");
    write!(Log, "temp={}C", 1234).unwrap(); // a literal argument
}

// expect-stdout:
// write_str("temp=")
// write_str("1234")
// write_str("C")
// --
// write_str("temp=1234C")
