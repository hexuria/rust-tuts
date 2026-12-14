// Lesson section 4: Ergonomic setters

use std::path::{Path, PathBuf};

#[derive(Debug, Default)]
pub struct Loader {
    roots: Vec<PathBuf>,
}

impl Loader {
    // Generic: instantiated per caller type, but only one line long.
    pub fn root(self, dir: impl Into<PathBuf>) -> Self {
        self.root_inner(dir.into())
    }

    // Non-generic: compiled once, however many types callers use.
    fn root_inner(mut self, dir: PathBuf) -> Self {
        // imagine normalisation, deduplication, logging...
        if !self.roots.iter().any(|r| r == &dir) {
            self.roots.push(dir);
        }
        self
    }
}

// The same trick for a function that only reads its path.
pub fn describe(p: impl AsRef<Path>) -> String {
    fn inner(p: &Path) -> String {
        format!("{} ({} components)", p.display(), p.components().count())
    }
    inner(p.as_ref())
}

fn main() {
    let l = Loader::default().root("/etc").root(String::from("/usr")).root(PathBuf::from("/etc"));
    println!("{:?}", l.roots);
    println!("{}", describe("/usr/local/bin"));
}

// expect-stdout:
// ["/etc", "/usr"]
// /usr/local/bin (4 components)
