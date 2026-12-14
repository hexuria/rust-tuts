// Lesson section 1: Generics and monomorphization

use std::path::Path;

pub fn file_len<P: AsRef<Path>>(path: P) -> usize {
    fn inner(path: &Path) -> usize {
        // imagine a large body here; it is compiled exactly once
        path.as_os_str().len()
    }
    inner(path.as_ref())
}

fn main() {
    println!("{}", file_len("a/b.txt") + file_len(String::from("c")));
}

// expect-stdout:
// 8
