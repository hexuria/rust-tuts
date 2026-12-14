// Lesson section 07: Box<dyn Error + Send + Sync> and downcasting (quiz)

use std::error::Error;
use std::fmt;
use std::io;

#[derive(Debug)]
struct Context {
    msg: &'static str,
    source: io::Error,
}

impl fmt::Display for Context {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.msg)
    }
}

impl Error for Context {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

fn main() {
    let e: Box<dyn Error + Send + Sync> = Box::new(Context {
        msg: "reading app.toml",
        source: io::ErrorKind::NotFound.into(),
    });
    let kind = e.downcast_ref::<io::Error>().map(|io| io.kind());
    println!("{kind:?}");
}

// expect-stdout:
// None
