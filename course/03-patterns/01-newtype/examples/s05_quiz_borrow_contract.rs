// Lesson section 5: Boilerplate and delegation

use std::borrow::Borrow;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};

struct Caseless(String);

impl PartialEq for Caseless {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}
impl Eq for Caseless {}
impl Hash for Caseless {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.0.to_ascii_lowercase().hash(h)
    }
}
impl Borrow<str> for Caseless {
    fn borrow(&self) -> &str {
        &self.0
    }
}

fn main() {
    let mut set = HashSet::new();
    set.insert(Caseless("Alice".to_string()));
    let a = set.contains(&Caseless("ALICE".to_string()));
    let b = set.contains("alice");
    println!("{a} {b}");
}

// expect-stdout:
// true false
