// Lesson section 2: the std crate is not linked, so std:: paths do not resolve
// expect-error: E0433
#![no_std]

use std::collections::HashMap;

pub fn count(keys: &[u8]) -> usize {
    let mut m: HashMap<u8, usize> = HashMap::new();
    for &k in keys {
        *m.entry(k).or_insert(0) += 1;
    }
    m.len()
}
