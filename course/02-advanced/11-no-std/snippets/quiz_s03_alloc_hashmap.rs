// Lesson section 3 quiz: alloc has BTreeMap but no HashMap
// expect-error: E0432
#![no_std]
extern crate alloc;

use alloc::collections::HashMap;

pub fn empty() -> usize {
    let m: HashMap<u8, u8> = HashMap::new();
    m.len()
}
