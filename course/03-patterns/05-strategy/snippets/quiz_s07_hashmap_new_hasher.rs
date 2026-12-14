// Lesson section 7: Strategy in std (and template method)
// expect-error: E0308

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, DefaultHasher};
fn main() {
    let m: HashMap<&str, u32, BuildHasherDefault<DefaultHasher>> = HashMap::new();
    println!("{}", m.len());
}
