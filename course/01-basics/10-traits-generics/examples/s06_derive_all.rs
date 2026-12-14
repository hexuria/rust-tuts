// Lesson section 6: deriving the common std traits

use std::collections::HashSet;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

// Display can't be derived: you decide what users see.
impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

fn main() {
    let a = Version { major: 1, minor: 2, patch: 3 };
    let b = a;                                         // Copy: `a` is still usable
    let c = Version { major: 1, minor: 10, patch: 0 };

    println!("{a:?}");                                 // Version { major: 1, minor: 2, patch: 3 }
    println!("{a}");                                   // 1.2.3
    println!("{} {}", a == b, a < c);                  // true true (minor 2 < 10)
    println!("{}", Version::default());                // 0.0.0

    let mut all = vec![c, a, Version::default()];
    all.sort();                                        // Ord
    let names: Vec<String> = all.iter().map(|v| v.to_string()).collect();
    println!("{}", names.join(" < "));                 // 0.0.0 < 1.2.3 < 1.10.0

    let unique: HashSet<Version> = [a, b, c].into_iter().collect();   // Hash + Eq
    println!("{}", unique.len());                      // 2
}

// expect-stdout:
// Version { major: 1, minor: 2, patch: 3 }
// 1.2.3
// true true
// 0.0.0
// 0.0.0 < 1.2.3 < 1.10.0
// 2
