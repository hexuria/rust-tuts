// Lesson section 6: Builders in std

use std::fs::OpenOptions;
use std::io::{Read, Write};

fn main() -> std::io::Result<()> {
    let path = std::env::temp_dir().join(format!("builder-demo-{}.txt", std::process::id()));

    let mut f = OpenOptions::new().write(true).create(true).truncate(true).open(&path)?;
    writeln!(f, "first")?;

    let mut appender = OpenOptions::new();
    appender.append(true);
    writeln!(appender.open(&path)?, "second")?;
    writeln!(appender.open(&path)?, "third")?; // same options, reused

    let mut s = String::new();
    OpenOptions::new().read(true).open(&path)?.read_to_string(&mut s)?;
    print!("{s}");

    let err = OpenOptions::new().write(true).create_new(true).open(&path).unwrap_err();
    println!("{:?}", err.kind());
    let err = OpenOptions::new().open(&path).unwrap_err();
    println!("{:?}: {err}", err.kind());

    std::fs::remove_file(&path)
}

// expect-stdout:
// first
// second
// third
// AlreadyExists
// InvalidInput: must specify at least one of read, write, or append access
