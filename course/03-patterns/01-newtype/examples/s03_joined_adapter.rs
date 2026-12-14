// Lesson section 3: Getting around the orphan rule

use std::fmt;

struct Joined<'a, T>(&'a [T], &'a str);

impl<T: fmt::Display> fmt::Display for Joined<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut first = true;
        for item in self.0 {
            if !first {
                f.write_str(self.1)?;
            }
            first = false;
            write!(f, "{item}")?;
        }
        Ok(())
    }
}

// An extension trait (see the Extension traits deep dive) makes it read naturally.
trait JoinExt<T> {
    fn joined<'a>(&'a self, sep: &'a str) -> Joined<'a, T>;
}

impl<T> JoinExt<T> for [T] {
    fn joined<'a>(&'a self, sep: &'a str) -> Joined<'a, T> {
        Joined(self, sep)
    }
}

fn main() {
    let ports = [80u16, 443, 8080];
    println!("{}", ports.joined(" | ")); // 80 | 443 | 8080
    let s = format!("[{}]", ports.joined(","));
    assert_eq!(s, "[80,443,8080]"); // no intermediate String was built
}

// expect-stdout:
// 80 | 443 | 8080
