// Lesson section 7: Strategy in std (and template method)

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

// FNV-1a: fast for short keys, no protection against HashDoS.
struct Fnv1a(u64);

impl Default for Fnv1a {
    fn default() -> Self { Fnv1a(0xcbf2_9ce4_8422_2325) }
}

impl Hasher for Fnv1a {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
    }
    fn finish(&self) -> u64 { self.0 }
}

type FnvMap<K, V> = HashMap<K, V, BuildHasherDefault<Fnv1a>>;

fn main() {
    let mut hits: FnvMap<&str, u32> = FnvMap::default();
    for w in "a b a c a b".split(' ') {
        *hits.entry(w).or_default() += 1;
    }
    let mut v: Vec<(&str, u32)> = hits.into_iter().collect();
    v.sort();
    println!("{v:?}"); // [("a", 3), ("b", 2), ("c", 1)]
}

// expect-stdout:
// [("a", 3), ("b", 2), ("c", 1)]
