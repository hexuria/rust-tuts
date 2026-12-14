// Lesson section 3: Getting around the orphan rule

use std::fmt;

struct CommaList(Vec<String>);

impl fmt::Display for CommaList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, item) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            f.write_str(item)?;
        }
        Ok(())
    }
}

fn main() {
    let tags = CommaList(vec!["rust".into(), "wasm".into(), "patterns".into()]);
    println!("tags: {tags}"); // tags: rust, wasm, patterns
}

// expect-stdout:
// tags: rust, wasm, patterns
